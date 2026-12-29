// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Value conversions, comparison helpers and spreadsheet function dispatch for
//! deterministic `.xlsx` formula verification.

use std::cmp::Ordering;

pub const DISALLOWED_FUNCTIONS: [&str; 9] = [
    "WEBSERVICE",
    "HYPERLINK",
    "CALL",
    "REGISTER.ID",
    "IMPORTXML",
    "IMPORTDATA",
    "IMPORTHTML",
    "EXEC",
    "CMD",
];

pub const SUPPORTED_FUNCTIONS: [&str; 10] = [
    "SUM", "AVERAGE", "MIN", "MAX", "COUNT", "ABS", "ROUND", "IF", "IFERROR", "SUMIF",
];

#[derive(Debug, Clone)]
pub enum EvalError {
    /// Non-catchable: disallowed or beyond this evaluator, so the result is
    /// unknown and `IFERROR` must not hide that behind its fallback.
    Policy(String),
    /// Non-catchable formula syntax or structure error.
    Syntax(String),
    /// An error Excel itself would show, which `error_as_value` makes a value.
    Formula(String),
}

impl EvalError {
    pub fn into_message(self) -> String {
        match self {
            Self::Policy(msg) | Self::Syntax(msg) | Self::Formula(msg) => msg,
        }
    }
}

/// The number Excel reads in `text`: `1,000`, `$5`, `50%` and `(5)` as well as `1000`.
fn numeric_text(text: &str) -> Option<f64> {
    let text = text.trim_ascii();
    let bracketed = text.strip_prefix('(').and_then(|t| t.strip_suffix(')'));
    let (sign, text) = match bracketed.or_else(|| text.strip_prefix('-')) {
        Some(rest) => (-1.0, rest),
        None => (1.0, text.strip_prefix('+').unwrap_or(text)),
    };
    let (text, scale, has_percent) = text
        .strip_suffix('%')
        .map_or((text, 1.0, false), |rest| (rest, 100.0, true));
    let (text, has_dollar) = text
        .strip_prefix('$')
        .map_or((text, false), |rest| (rest, true));
    if has_percent && has_dollar {
        return None;
    }
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let has_comma = whole.contains(',');
    let (first, rest) = whole.split_once(',').unwrap_or((whole, "000"));
    if !text.starts_with(|c: char| c.is_ascii_digit() || c == '.')
        || fraction.contains(',')
        || rest
            .split(',')
            .any(|group| group.len() != 3 || !group.bytes().all(|b| b.is_ascii_digit()))
        || (has_comma
            && (first.is_empty()
                || first.len() > 3
                || first.starts_with('0')
                || !first.bytes().all(|b| b.is_ascii_digit())))
    {
        return None;
    }
    let number: f64 = text.replace(',', "").parse().ok()?;
    number.is_finite().then_some(sign * number / scale)
}

/// Whether Excel may read `text` as a date or time, which this evaluator doesn't.
fn may_be_a_number(text: &str) -> bool {
    const MONTHS: [&str; 12] = [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ];
    text.contains(|c: char| c.is_ascii_digit())
        && numeric_text(text).is_none()
        && text
            .to_lowercase()
            .split(|c: char| !c.is_alphabetic())
            .filter(|word| !word.is_empty())
            .all(|word| {
                matches!(word, "am" | "pm")
                    || (word.len() >= 3 && MONTHS.iter().any(|month| month.starts_with(word)))
            })
}

/// Excel makes `SUM`, and the last `+` or `-` in a cell, exactly 0 when the result is at
/// least 50 binary places below the last amount, because only rounding residue is left.
/// The cut-off was fitted to 400 ledgers in Excel, with no difference.
pub fn clear_residue(total: f64, last: f64) -> f64 {
    let exponent = |n: f64| (n.to_bits() >> 52) & 0x7ff;
    if exponent(total) + 50 <= exponent(last) {
        0.0
    } else {
        total
    }
}

#[derive(Debug, Clone)]
pub enum Value {
    Number(f64),
    Bool(bool),
    Text(String),
    Empty,
    Error(String),
    /// A cell the formula refers to. `SUM` and the other aggregates skip text,
    /// booleans and blanks in a cell, but not ones the formula works out.
    Ref(Box<Value>),
}

/// Makes a spreadsheet error, including overflow, a value, so the parser reads
/// the rest of the formula and `IFERROR` or an untaken `IF` branch can discard it.
pub fn error_as_value(result: Result<Value, EvalError>) -> Result<Value, EvalError> {
    match result {
        Err(EvalError::Formula(msg)) => Ok(Value::Error(msg)),
        Ok(Value::Number(n)) if !n.is_finite() => {
            Ok(Value::Error("#NUM!: non-finite result".to_owned()))
        }
        other => other,
    }
}

impl Value {
    /// The value itself, no longer tied to the cell it came from.
    pub fn resolved(self) -> Self {
        match self {
            Self::Ref(value) => *value,
            value => value,
        }
    }

    fn as_resolved(&self) -> &Self {
        match self {
            Self::Ref(value) => value,
            value => value,
        }
    }

    pub fn as_number(&self) -> Result<f64, EvalError> {
        match self {
            Self::Number(n) => Ok(*n),
            Self::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
            Self::Empty => Ok(0.0),
            Self::Text(t) => numeric_text(t).ok_or_else(|| {
                let message = format!("#VALUE!: cannot convert text '{t}' to number");
                if may_be_a_number(t) {
                    EvalError::Policy(message)
                } else {
                    EvalError::Formula(message)
                }
            }),
            Self::Error(e) => Err(EvalError::Formula(e.clone())),
            Self::Ref(value) => value.as_number(),
        }
    }

    pub fn as_bool(&self) -> Result<bool, EvalError> {
        match self {
            Self::Bool(b) => Ok(*b),
            Self::Number(n) => Ok(*n != 0.0),
            Self::Empty => Ok(false),
            Self::Text(t) => t.to_ascii_lowercase().parse().map_err(|_| {
                EvalError::Formula(format!("#VALUE!: cannot treat text '{t}' as boolean"))
            }),
            Self::Error(e) => Err(EvalError::Formula(e.clone())),
            Self::Ref(value) => value.as_bool(),
        }
    }
}

/// A missing sheet still has a range shape. Check that shape before propagating its error.
pub struct CellRange {
    pub shape: (usize, usize),
    pub cells: Result<Vec<Value>, Value>,
}

pub enum ArgValue {
    Scalar(Value),
    Range(CellRange),
}

fn scalar_operand(arg: &ArgValue) -> Result<&Value, EvalError> {
    match arg {
        ArgValue::Scalar(v) => Ok(v),
        ArgValue::Range(..) => Err(EvalError::Policy(
            "#VALUE!: expected scalar argument, found range".to_owned(),
        )),
    }
}

fn scalar_value(arg: &ArgValue, msg: &str) -> Result<Value, EvalError> {
    match arg {
        ArgValue::Scalar(v) => Ok(v.clone()),
        ArgValue::Range(..) => Err(EvalError::Policy(msg.to_owned())),
    }
}

/// The values an aggregate uses: each one the formula works out, but only the
/// numbers and errors in the cells it refers to.
fn aggregated(args: &[ArgValue]) -> impl Iterator<Item = &Value> {
    args.iter().flat_map(|arg| {
        let (values, in_cells) = match arg {
            ArgValue::Range(range) => (
                range.cells.as_deref().unwrap_or_else(std::slice::from_ref),
                true,
            ),
            ArgValue::Scalar(Value::Ref(cell)) => (std::slice::from_ref(&**cell), true),
            ArgValue::Scalar(value) => (std::slice::from_ref(value), false),
        };
        values
            .iter()
            .filter(move |v| !in_cells || matches!(v, Value::Number(_) | Value::Error(_)))
    })
}

fn flatten_numeric(args: &[ArgValue]) -> Result<Vec<f64>, EvalError> {
    aggregated(args).map(Value::as_number).collect()
}

/// `COUNT` skips errors and text rather than raising them.
fn count_numeric(args: &[ArgValue]) -> Result<usize, EvalError> {
    let mut count = 0;
    for value in aggregated(args) {
        match value.as_number() {
            Ok(_) => count += 1,
            Err(EvalError::Formula(_)) => {}
            Err(refused) => return Err(refused),
        }
    }
    Ok(count)
}

/// `n` to the 15 significant digits Excel compares and rounds at, so that
/// 1.005 * 100 is 100.5 and not 100.49999999999999.
fn to_15_digits(n: f64) -> f64 {
    format!("{n:.14e}").parse().unwrap_or(n)
}

fn compare_numbers(a: f64, b: f64) -> Ordering {
    let (a, b) = (to_15_digits(a), to_15_digits(b));
    a.partial_cmp(&b).unwrap_or(Ordering::Greater)
}

/// Excel's order for `=`, `<` and `>`: every number is less than every text, and
/// every text less than FALSE. A blank cell takes the type it is compared with.
pub fn compare_values(left: &Value, right: &Value) -> Result<Ordering, EvalError> {
    use Value::{Bool, Empty, Error, Number, Text};
    Ok(match (left.as_resolved(), right.as_resolved()) {
        (Error(e), _) | (_, Error(e)) => return Err(EvalError::Formula(e.clone())),
        (Empty, Empty) => Ordering::Equal,
        (Empty, right) => compare_values(right, &Empty)?.reverse(),
        (Number(a), Empty) => compare_numbers(*a, 0.0),
        (Text(a), Empty) => a.as_str().cmp(""),
        (Bool(a), Empty) => a.cmp(&false),
        (Number(a), Number(b)) => compare_numbers(*a, *b),
        (Text(a), Text(b)) => a.to_lowercase().cmp(&b.to_lowercase()),
        (Bool(a), Bool(b)) => a.cmp(b),
        (Number(_), _) | (Text(_), Bool(_)) => Ordering::Less,
        _ => Ordering::Greater,
    })
}

/// Whether `<` and `>` order these as Excel does, which sorts symbols and accents its own way.
pub fn has_known_order(left: &Value, right: &Value) -> bool {
    let plain = |t: &str| t.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ');
    match (left.as_resolved(), right.as_resolved()) {
        (Value::Text(a), Value::Text(b)) => plain(a) && plain(b),
        _ => true,
    }
}

/// A `SUMIF` criterion: an operator and the value each cell is tested against.
struct Criterion {
    op: &'static str,
    target: Value,
}

impl Criterion {
    fn parse(criterion: &Value) -> Result<Self, EvalError> {
        let Value::Text(expr) = criterion else {
            return Self::new("=", criterion.clone());
        };
        let (op, rest) = ["<>", ">=", "<=", "=", ">", "<"]
            .into_iter()
            .find_map(|op| Some((op, expr.strip_prefix(op)?)))
            .unwrap_or(("=", expr));
        let target = if let Some(n) = numeric_text(rest) {
            Value::Number(n)
        } else if rest.eq_ignore_ascii_case("true") || rest.eq_ignore_ascii_case("false") {
            Value::Bool(rest.eq_ignore_ascii_case("true"))
        } else {
            Value::Text(rest.to_owned())
        };
        Self::new(op, target)
    }

    /// Refuses a criterion this evaluator can't match as Excel does, because a
    /// criterion that matches nothing would give a verified 0.
    fn new(op: &'static str, target: Value) -> Result<Self, EvalError> {
        let supported = match &target {
            Value::Number(_) => true,
            Value::Bool(_) => matches!(op, "=" | "<>"),
            Value::Text(t) => {
                matches!(op, "=" | "<>") && !t.is_empty() && !t.contains(['*', '?', '~'])
            }
            _ => false,
        };
        if supported {
            Ok(Self { op, target })
        } else {
            Err(EvalError::Policy(
                "#VALUE!: unsupported SUMIF criterion: blank, wildcard or ordered text".to_owned(),
            ))
        }
    }

    fn matches(&self, value: &Value) -> bool {
        let equal = match (value, &self.target) {
            // Excel counts the text 10 under "10" and also under "<>10".
            (Value::Text(t), Value::Number(n)) if self.op == "=" => {
                numeric_text(t).is_some_and(|v| compare_numbers(v, *n).is_eq())
            }
            (Value::Empty, _) => false,
            _ => compare_values(value, &self.target).is_ok_and(Ordering::is_eq),
        };
        match (self.op, value, &self.target) {
            ("=", ..) => equal,
            ("<>", ..) => !equal,
            (op, Value::Number(a), Value::Number(b)) => {
                let order = compare_numbers(*a, *b);
                (op.starts_with('>') && order.is_gt())
                    || (op.starts_with('<') && order.is_lt())
                    || (op.ends_with('=') && order.is_eq())
            }
            _ => false,
        }
    }
}

fn eval_if(args: &[ArgValue]) -> Result<Value, EvalError> {
    if !(2..=3).contains(&args.len()) {
        return Err(EvalError::Syntax(
            "#VALUE!: IF expects 2 or 3 arguments".to_owned(),
        ));
    }
    let cond = scalar_value(&args[0], "#VALUE!: IF condition must be scalar")?.as_bool()?;
    if cond {
        scalar_value(&args[1], "#VALUE!: IF branch must be scalar")
    } else if args.len() == 3 {
        scalar_value(&args[2], "#VALUE!: IF branch must be scalar")
    } else {
        Ok(Value::Bool(false))
    }
}

fn eval_iferror(args: &[ArgValue]) -> Result<Value, EvalError> {
    let [first, fallback] = args else {
        return Err(EvalError::Syntax(
            "#VALUE!: IFERROR requires 2 arguments".to_owned(),
        ));
    };
    let scalar =
        |arg| scalar_value(arg, "#VALUE!: IFERROR argument must be scalar").map(Value::resolved);
    let (first, fallback) = (scalar(first)?, scalar(fallback)?);
    Ok(match first {
        Value::Error(_) => fallback,
        first => first,
    })
}

fn sumif_range<'a>(arg: &'a ArgValue, position: &str) -> Result<&'a CellRange, EvalError> {
    match arg {
        ArgValue::Range(range) => Ok(range),
        ArgValue::Scalar(_) => Err(EvalError::Syntax(format!(
            "#VALUE!: SUMIF {position} argument must be a range"
        ))),
    }
}

/// An account code such as 6-1000 may be compared as text in a column of labels,
/// excluding year-shaped codes such as 6-2025 that Excel parses as month-year dates.
fn is_account_code(text: &str) -> bool {
    text.split_once('-').is_some_and(|(group, code)| {
        group.len() == 1
            && code.len() == 4
            && group
                .bytes()
                .chain(code.bytes())
                .all(|b| b.is_ascii_digit())
            && code.parse::<u16>().is_ok_and(|c| c < 1900)
    })
}

/// Whether `text` looks like a date/time whose Excel serial could equal `target`.
fn may_be_date_equal(text: &str, target: f64) -> bool {
    if !may_be_a_number(text) || is_account_code(text) || target < 0.0 {
        return false;
    }
    let has_date_shape =
        text.contains(['/', '-', ':']) || text.bytes().any(|b| b.is_ascii_alphabetic());
    if !has_date_shape {
        return false;
    }
    let year = text.split(|c: char| !c.is_ascii_digit()).find_map(|part| {
        (part.len() == 4)
            .then(|| part.parse::<i32>().ok())
            .flatten()
    });
    match year {
        Some(y) if (1900..=9999).contains(&y) => {
            let lo = (y - 1900) * 365 + (y - 1900) / 4 - 40;
            let hi = lo + 450;
            target >= f64::from(lo) && target <= f64::from(hi)
        }
        _ => true,
    }
}

fn check_sumif_criterion_date(
    criterion: &Criterion,
    criteria: &CellRange,
) -> Result<(), EvalError> {
    if let Value::Text(t) = &criterion.target
        && may_be_a_number(t)
        && (!is_account_code(t)
            || match &criteria.cells {
                Ok(cells) => cells.iter().any(|v| matches!(v, Value::Number(_))),
                Err(_) => true,
            })
    {
        return Err(EvalError::Policy(format!(
            "#VALUE!: SUMIF can't tell whether '{t}' is a date"
        )));
    }
    Ok(())
}

fn check_sumif_range_dates(criterion: &Criterion, criteria: &[Value]) -> Result<(), EvalError> {
    if criterion.op == "="
        && let Value::Number(target) = criterion.target
        && criteria
            .iter()
            .any(|v| matches!(v, Value::Text(t) if may_be_date_equal(t, target)))
    {
        return Err(EvalError::Policy(
            "#VALUE!: SUMIF can't tell whether text in criteria range is a date".to_owned(),
        ));
    }
    Ok(())
}

fn eval_sumif(args: &[ArgValue]) -> Result<Value, EvalError> {
    if !(2..=3).contains(&args.len()) {
        return Err(EvalError::Syntax(
            "#VALUE!: SUMIF expects 2 or 3 arguments".to_owned(),
        ));
    }
    let criteria = sumif_range(&args[0], "first")?;
    let amounts = match args.get(2) {
        Some(arg) => sumif_range(arg, "third")?,
        None => criteria,
    };
    if amounts.shape != criteria.shape {
        return Err(EvalError::Policy(
            "#VALUE!: SUMIF ranges must be the same shape".to_owned(),
        ));
    }
    let criterion = scalar_value(&args[1], "#VALUE!: SUMIF criterion must be scalar")?.resolved();
    if let Value::Error(e) = criterion {
        // Excel sums the cells that hold the same error, which is not supported.
        return Err(EvalError::Policy(e));
    }
    let criterion = Criterion::parse(&criterion)?;
    check_sumif_criterion_date(&criterion, criteria)?;
    let (criteria, amounts) = match (&criteria.cells, &amounts.cells) {
        (Ok(criteria), Ok(amounts)) => (criteria, amounts),
        (Err(error), _) | (_, Err(error)) => return Ok(error.clone()),
    };
    check_sumif_range_dates(&criterion, criteria)?;
    let mut total = 0.0;
    for (item, amount) in criteria.iter().zip(amounts) {
        if criterion.matches(item) && matches!(amount, Value::Number(_) | Value::Error(_)) {
            total += amount.as_number()?;
        }
    }
    Ok(Value::Number(total))
}

fn sum(numbers: &[f64]) -> f64 {
    clear_residue(
        numbers.iter().sum(),
        numbers.last().copied().unwrap_or_default(),
    )
}

pub fn eval_function(upper: &str, args: &[ArgValue]) -> Result<Value, EvalError> {
    match upper {
        "SUM" | "AVERAGE" | "MIN" | "MAX" | "COUNT" if args.is_empty() => Err(EvalError::Syntax(
            "#VALUE!: a function needs an argument".to_owned(),
        )),
        "SUM" => Ok(Value::Number(sum(&flatten_numeric(args)?))),
        "AVERAGE" => {
            let nums = flatten_numeric(args)?;
            if nums.is_empty() {
                return Err(EvalError::Formula(
                    "#DIV/0!: AVERAGE of empty set".to_owned(),
                ));
            }
            Ok(Value::Number(sum(&nums) / nums.len() as f64))
        }
        "MIN" => Ok(Value::Number(
            flatten_numeric(args)?
                .into_iter()
                .reduce(f64::min)
                .unwrap_or(0.0),
        )),
        "MAX" => Ok(Value::Number(
            flatten_numeric(args)?
                .into_iter()
                .reduce(f64::max)
                .unwrap_or(0.0),
        )),
        "COUNT" => Ok(Value::Number(count_numeric(args)? as f64)),
        "ABS" => eval_abs(args),
        "ROUND" => eval_round(args),
        "IF" => eval_if(args),
        "IFERROR" => eval_iferror(args),
        "SUMIF" => eval_sumif(args),
        _ => Err(EvalError::Policy(format!(
            "#NAME?: unsupported function '{upper}'"
        ))),
    }
}

fn eval_abs(args: &[ArgValue]) -> Result<Value, EvalError> {
    if args.len() != 1 {
        return Err(EvalError::Syntax(
            "#VALUE!: ABS expects 1 argument".to_owned(),
        ));
    }
    Ok(Value::Number(scalar_operand(&args[0])?.as_number()?.abs()))
}

fn eval_round(args: &[ArgValue]) -> Result<Value, EvalError> {
    if args.len() != 2 {
        return Err(EvalError::Syntax(
            "#VALUE!: ROUND expects 2 arguments".to_owned(),
        ));
    }
    let val = scalar_operand(&args[0])?;
    let digits = scalar_operand(&args[1])?;
    let val = val.as_number()?;
    let digits = digits.as_number()?.trunc() as i32;
    let factor = 10_f64.powi(digits);
    let rounded = to_15_digits(val * factor).round() / factor;
    if !rounded.is_finite() {
        // Excel still gives a number here, so `IFERROR` must not catch this.
        return Err(EvalError::Policy("#NUM!: ROUND is out of range".to_owned()));
    }
    Ok(Value::Number(rounded))
}

pub fn col_to_letters(mut col: usize) -> String {
    let mut out = Vec::new();
    loop {
        out.push(b'A' + (col % 26) as u8);
        if col < 26 {
            break;
        }
        col = col / 26 - 1;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

pub fn cell_ref(row: usize, col: usize) -> String {
    format!("{}{}", col_to_letters(col), row + 1)
}

pub fn parse_cell_ref(token: &str) -> Option<(usize, usize)> {
    let token = token.strip_prefix('$').unwrap_or(token);
    let (letters, digits) = token.split_at(token.find(|c: char| !c.is_ascii_alphabetic())?);
    let digits = digits.strip_prefix('$').unwrap_or(digits);
    if letters.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut col: usize = 0;
    for b in letters.bytes() {
        let idx = usize::from(b.to_ascii_uppercase() - b'A') + 1;
        col = col.checked_mul(26)?.checked_add(idx)?;
    }
    let row = digits.parse::<usize>().ok()?;
    // A worksheet ends at XFD1048576, so TOTAL1 is an unknown name, not a cell.
    if !(1..=1_048_576).contains(&row) || col > 16_384 {
        return None;
    }
    Some((row - 1, col - 1))
}
