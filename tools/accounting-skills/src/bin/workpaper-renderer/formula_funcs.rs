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

pub const SUPPORTED_FUNCTIONS: [&str; 9] = [
    "SUM", "AVERAGE", "MIN", "MAX", "COUNT", "ABS", "ROUND", "IF", "SUMIF",
];

#[derive(Debug, Clone)]
pub enum EvalError {
    /// Non-catchable security or policy violation (e.g. disallowed external function).
    Policy(String),
    /// Non-catchable formula syntax or structure error.
    Syntax(String),
    /// Ordinary spreadsheet evaluation error catchable by `IFERROR`.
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
    let text = text.trim();
    let bracketed = text.strip_prefix('(').and_then(|t| t.strip_suffix(')'));
    let (sign, text) = match bracketed.or_else(|| text.strip_prefix('-')) {
        Some(rest) => (-1.0, rest),
        None => (1.0, text.strip_prefix('+').unwrap_or(text)),
    };
    let (text, scale) = text
        .strip_suffix('%')
        .map_or((text, 1.0), |rest| (rest, 100.0));
    let text = text.strip_prefix('$').unwrap_or(text);
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let (first, rest) = whole.split_once(',').unwrap_or((whole, "000"));
    if !text.starts_with(|c: char| c.is_ascii_digit() || c == '.')
        || fraction.contains(',')
        || rest.split(',').any(|group| group.len() != 3)
        || (whole.contains(',') && first.len() > 3)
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
}

impl Value {
    /// A formula or `IFERROR` that gives a blank cell gives 0 in Excel.
    pub fn or_zero(self) -> Self {
        match self {
            Self::Empty => Self::Number(0.0),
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
        }
    }

    pub fn as_bool(&self) -> Result<bool, EvalError> {
        match self {
            Self::Bool(b) => Ok(*b),
            Self::Number(n) => Ok(*n != 0.0),
            Self::Empty => Ok(false),
            Self::Text(t) if t.eq_ignore_ascii_case("true") => Ok(true),
            Self::Text(t) if t.eq_ignore_ascii_case("false") => Ok(false),
            Self::Text(t) => Err(EvalError::Formula(format!(
                "#VALUE!: cannot treat text '{t}' as boolean"
            ))),
        }
    }
}

pub enum ArgValue {
    Scalar(Value),
    /// The cells row by row, and how many columns they span.
    Range(Vec<Value>, usize),
}

fn scalar_number(arg: &ArgValue) -> Result<f64, EvalError> {
    match arg {
        ArgValue::Scalar(v) => v.as_number(),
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

fn flatten_numeric(args: &[ArgValue]) -> Result<Vec<f64>, EvalError> {
    if args.is_empty() {
        return Err(EvalError::Syntax(
            "#VALUE!: a function needs an argument".to_owned(),
        ));
    }
    let mut out = Vec::new();
    for arg in args {
        match arg {
            ArgValue::Scalar(Value::Empty) => {}
            ArgValue::Scalar(v) => out.push(v.as_number()?),
            ArgValue::Range(values, _) => {
                for v in values {
                    if let Value::Number(n) = v {
                        out.push(*n);
                    }
                }
            }
        }
    }
    Ok(out)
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
pub fn compare_values(left: &Value, right: &Value) -> Ordering {
    use Value::{Bool, Empty, Number, Text};
    match (left, right) {
        (Empty, Empty) => Ordering::Equal,
        (Empty, _) => compare_values(right, left).reverse(),
        (Number(a), Empty) => compare_numbers(*a, 0.0),
        (Text(a), Empty) => a.as_str().cmp(""),
        (Bool(a), Empty) => a.cmp(&false),
        (Number(a), Number(b)) => compare_numbers(*a, *b),
        (Text(a), Text(b)) => a.to_lowercase().cmp(&b.to_lowercase()),
        (Bool(a), Bool(b)) => a.cmp(b),
        (Number(_), _) | (Text(_), Bool(_)) => Ordering::Less,
        (Bool(_), _) | (Text(_), Number(_)) => Ordering::Greater,
    }
}

/// Whether `<` and `>` order these as Excel does, which sorts symbols and accents its own way.
pub fn has_known_order(left: &Value, right: &Value) -> bool {
    let plain = |t: &str| t.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ');
    match (left, right) {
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
            Value::Empty => false,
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
            _ => compare_values(value, &self.target).is_eq(),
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

fn eval_sumif(args: &[ArgValue]) -> Result<Value, EvalError> {
    if !(2..=3).contains(&args.len()) {
        return Err(EvalError::Syntax(
            "#VALUE!: SUMIF expects 2 or 3 arguments".to_owned(),
        ));
    }
    let ArgValue::Range(criteria_range, criteria_cols) = &args[0] else {
        return Err(EvalError::Policy(
            "#VALUE!: SUMIF first argument must be a range".to_owned(),
        ));
    };
    let ArgValue::Scalar(criterion) = &args[1] else {
        return Err(EvalError::Policy(
            "#VALUE!: SUMIF criterion must be scalar".to_owned(),
        ));
    };
    let criterion = Criterion::parse(criterion)?;
    if let Value::Text(t) = &criterion.target
        && may_be_a_number(t)
        && criteria_range.iter().any(|v| matches!(v, Value::Number(_)))
    {
        return Err(EvalError::Policy(format!(
            "#VALUE!: SUMIF can't tell whether '{t}' is a date"
        )));
    }
    let (sum_range, sum_cols) = if args.len() == 3 {
        let ArgValue::Range(r, cols) = &args[2] else {
            return Err(EvalError::Policy(
                "#VALUE!: SUMIF third argument must be a range".to_owned(),
            ));
        };
        (r, cols)
    } else {
        (criteria_range, criteria_cols)
    };
    if (sum_range.len(), sum_cols) != (criteria_range.len(), criteria_cols) {
        return Err(EvalError::Policy(
            "#VALUE!: SUMIF ranges must be the same shape".to_owned(),
        ));
    }
    let mut total = 0.0;
    for (item, amount) in criteria_range.iter().zip(sum_range) {
        if criterion.matches(item)
            && let Value::Number(n) = amount
        {
            total += n;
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
        // Excel counts past typed text, so IFERROR must not hide that this can't.
        "COUNT" => flatten_numeric(args)
            .map(|nums| Value::Number(nums.len() as f64))
            .map_err(|err| EvalError::Policy(err.into_message())),
        "ABS" => eval_abs(args),
        "ROUND" => eval_round(args),
        "IF" => eval_if(args),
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
    Ok(Value::Number(scalar_number(&args[0])?.abs()))
}

fn eval_round(args: &[ArgValue]) -> Result<Value, EvalError> {
    if args.len() != 2 {
        return Err(EvalError::Syntax(
            "#VALUE!: ROUND expects 2 arguments".to_owned(),
        ));
    }
    let val = scalar_number(&args[0])?;
    let digits = scalar_number(&args[1])?.trunc() as i32;
    let factor = 10_f64.powi(digits);
    Ok(Value::Number(to_15_digits(val * factor).round() / factor))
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
