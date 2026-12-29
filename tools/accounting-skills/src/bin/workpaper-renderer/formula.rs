// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Spreadsheet cell coordinates, tokenizer and recursive-descent parser for
//! deterministic `.xlsx` formula verification.

use crate::formula_funcs::{
    ArgValue, CellRange, DISALLOWED_FUNCTIONS, EvalError, SUPPORTED_FUNCTIONS, Value,
    clear_residue, compare_values, error_as_value, eval_function, has_known_order,
};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

/// The most cells a range may cover: 1 full column of a worksheet.
const MAX_RANGE_CELLS: usize = 1_048_576;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct CellCoord {
    pub sheet: String,
    pub row: usize,
    pub col: usize,
}

#[derive(Debug, Clone)]
pub enum GridCell {
    Number(f64),
    Text(String),
    Bool(bool),
    Formula(String),
    Error(String),
}

pub use crate::formula_funcs::{cell_ref, parse_cell_ref};

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    String(String),
    Ident(String),
    QuotedSheet(String),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
    Comma,
    Colon,
    Bang,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

fn read_quoted(
    chars: &[char],
    start: usize,
    quote: char,
    err: &str,
) -> Result<(String, usize), EvalError> {
    let mut i = start + 1;
    let mut s = String::new();
    while i < chars.len() {
        if chars[i] == quote {
            if i + 1 < chars.len() && chars[i + 1] == quote {
                s.push(quote);
                i += 2;
            } else {
                return Ok((s, i + 1));
            }
        } else {
            s.push(chars[i]);
            i += 1;
        }
    }
    Err(EvalError::Syntax(err.to_owned()))
}

fn read_punctuation(chars: &[char], i: usize) -> Option<(Token, usize)> {
    let tok = match chars[i] {
        '+' => (Token::Plus, 1),
        '-' => (Token::Minus, 1),
        '*' => (Token::Star, 1),
        '/' => (Token::Slash, 1),
        '(' => (Token::LParen, 1),
        ')' => (Token::RParen, 1),
        ',' => (Token::Comma, 1),
        ':' => (Token::Colon, 1),
        '!' => (Token::Bang, 1),
        '=' => (Token::Eq, 1),
        '<' if chars.get(i + 1) == Some(&'=') => (Token::Le, 2),
        '<' if chars.get(i + 1) == Some(&'>') => (Token::Ne, 2),
        '<' => (Token::Lt, 1),
        '>' if chars.get(i + 1) == Some(&'=') => (Token::Ge, 2),
        '>' => (Token::Gt, 1),
        _ => return None,
    };
    Some((tok.0, i + tok.1))
}

fn read_atom(chars: &[char], start: usize) -> Result<(Token, usize), EvalError> {
    let mut i = start;
    if chars[i] == '"' {
        let (s, next) = read_quoted(chars, i, '"', "#VALUE!: unterminated string literal")?;
        return Ok((Token::String(s), next));
    }
    if chars[i] == '\'' {
        let (s, next) = read_quoted(chars, i, '\'', "#NAME?: unterminated sheet name")?;
        return Ok((Token::QuotedSheet(s), next));
    }
    if chars[i].is_ascii_digit() || chars[i] == '.' {
        while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
            i += 1;
        }
        let text: String = chars[start..i].iter().collect();
        let val = text
            .parse::<f64>()
            .map_err(|_| EvalError::Syntax(format!("#VALUE!: invalid number '{text}'")))?;
        if !val.is_finite() {
            return Err(EvalError::Policy("#NUM!: non-finite result".to_owned()));
        }
        return Ok((Token::Number(val), i));
    }
    if chars[i].is_ascii_alphabetic() || matches!(chars[i], '_' | '$') {
        while i < chars.len()
            && (chars[i].is_ascii_alphanumeric() || matches!(chars[i], '_' | '$' | '.'))
        {
            i += 1;
        }
        return Ok((Token::Ident(chars[start..i].iter().collect()), i));
    }
    Err(EvalError::Syntax(format!(
        "#VALUE!: unexpected character '{}'",
        chars[i]
    )))
}

fn validate_policy_tokens(tokens: &[Token]) -> Result<(), EvalError> {
    for pair in tokens.windows(2) {
        if let [Token::Ident(name), Token::LParen] = pair {
            let upper = name.to_ascii_uppercase();
            if DISALLOWED_FUNCTIONS.contains(&upper.as_str()) {
                return Err(EvalError::Policy(format!(
                    "#NAME?: disallowed external or volatile function '{upper}'"
                )));
            }
        }
    }
    Ok(())
}

fn tokenize(formula: &str) -> Result<Vec<Token>, EvalError> {
    let expr = formula.trim().strip_prefix('=').unwrap_or(formula.trim());
    if expr.is_empty() {
        return Err(EvalError::Syntax("#VALUE!: empty formula".to_owned()));
    }
    if expr.contains('[') || expr.contains(']') {
        return Err(EvalError::Policy(
            "#REF!: external workbook references are disallowed".to_owned(),
        ));
    }
    let chars: Vec<char> = expr.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_whitespace() {
            i += 1;
        } else if let Some((tok, next)) = read_punctuation(&chars, i) {
            tokens.push(tok);
            i = next;
        } else {
            let (tok, next) = read_atom(&chars, i)?;
            tokens.push(tok);
            i = next;
        }
    }
    validate_policy_tokens(&tokens)?;
    Ok(tokens)
}

pub struct WorkbookEvaluator<'a> {
    pub grid: &'a BTreeMap<CellCoord, GridCell>,
    /// Each sheet's name under its lower case form, because Excel ignores case.
    sheets: BTreeMap<String, &'a str>,
    cache: BTreeMap<CellCoord, Result<Value, EvalError>>,
    visiting: BTreeSet<CellCoord>,
}

impl<'a> WorkbookEvaluator<'a> {
    pub fn new(
        grid: &'a BTreeMap<CellCoord, GridCell>,
        sheets: impl IntoIterator<Item = &'a str>,
    ) -> Self {
        Self {
            grid,
            sheets: sheets.into_iter().map(|s| (s.to_lowercase(), s)).collect(),
            cache: BTreeMap::new(),
            visiting: BTreeSet::new(),
        }
    }

    pub fn eval_numeric(&mut self, coord: &CellCoord) -> Result<f64, String> {
        let num = self
            .eval_cell(coord)
            .and_then(|v| v.as_number())
            .map_err(EvalError::into_message)?;
        if !num.is_finite() {
            return Err("#NUM!: non-finite result".to_owned());
        }
        // Excel has no negative zero, which `=-A1` gives for 0.
        Ok(num + 0.0)
    }

    /// The sheet a formula names, or the error Excel shows if there is none.
    fn sheet(&self, name: &str) -> Result<String, EvalError> {
        if let Some(sheet) = self.sheets.get(&name.to_lowercase()) {
            return Ok((*sheet).to_owned());
        }
        let message = format!("#REF!: no sheet named '{name}'");
        // The renderer saves GST/BAS as GST-BAS, so `IFERROR` must not hide the old name.
        Err(if name.contains([':', '\\', '/', '?', '*']) {
            EvalError::Policy(message)
        } else {
            EvalError::Formula(message)
        })
    }

    fn eval_ref(&mut self, sheet: &str, row: usize, col: usize) -> Result<Value, EvalError> {
        match self.sheet(sheet) {
            Ok(sheet) => {
                let value = self.eval_cell(&CellCoord { sheet, row, col })?;
                Ok(Value::Ref(Box::new(value)))
            }
            Err(missing) => error_as_value(Err(missing)),
        }
    }

    fn eval_cell_inner(&mut self, coord: &CellCoord) -> Result<Value, EvalError> {
        match self.grid.get(coord) {
            None => Ok(Value::Empty),
            Some(GridCell::Number(n)) => Ok(Value::Number(*n)),
            Some(GridCell::Bool(b)) => Ok(Value::Bool(*b)),
            Some(GridCell::Text(t)) => Ok(Value::Text(t.clone())),
            Some(GridCell::Error(err)) => Ok(Value::Error(err.clone())),
            Some(GridCell::Formula(formula)) => {
                let tokens = tokenize(formula)?;
                let mut parser = Parser {
                    tokens: &tokens,
                    pos: 0,
                    current_sheet: &coord.sheet,
                    eval: self,
                };
                let value = parser.parse_comparison()?;
                if parser.pos != parser.tokens.len() {
                    Err(EvalError::Syntax(
                        "#VALUE!: unexpected trailing tokens in formula".to_owned(),
                    ))
                } else {
                    // A formula never leaves its own cell blank.
                    Ok(match value.resolved() {
                        Value::Empty => Value::Number(0.0),
                        value => value,
                    })
                }
            }
        }
    }

    fn eval_cell(&mut self, coord: &CellCoord) -> Result<Value, EvalError> {
        if let Some(cached) = self.cache.get(coord) {
            return cached.clone();
        }
        if !self.visiting.insert(coord.clone()) {
            return Err(EvalError::Policy(format!(
                "#REF!: circular reference at {}!{}",
                coord.sheet,
                cell_ref(coord.row, coord.col)
            )));
        }
        let result = self.eval_cell_inner(coord);
        self.visiting.remove(coord);
        self.cache.insert(coord.clone(), result.clone());
        result
    }
}

fn arithmetic(op: &Token, left: &Value, right: &Value) -> Result<Value, EvalError> {
    let (l, r) = (left.as_number()?, right.as_number()?);
    Ok(Value::Number(match op {
        Token::Plus => l + r,
        Token::Minus => l - r,
        Token::Star => l * r,
        _ if r == 0.0 => return Err(EvalError::Formula("#DIV/0!: division by zero".to_owned())),
        _ => l / r,
    }))
}

struct Parser<'a, 'b> {
    tokens: &'a [Token],
    pos: usize,
    current_sheet: &'a str,
    eval: &'a mut WorkbookEvaluator<'b>,
}

impl<'a, 'b> Parser<'a, 'b> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<Token> {
        let tok = self.tokens.get(self.pos)?.clone();
        self.pos += 1;
        Some(tok)
    }

    fn parse_comparison(&mut self) -> Result<Value, EvalError> {
        let mut left = self.parse_additive()?;
        while let Some(op) = self.peek().cloned() {
            let pred: fn(Ordering) -> bool = match op {
                Token::Eq => Ordering::is_eq,
                Token::Ne => Ordering::is_ne,
                Token::Lt => Ordering::is_lt,
                Token::Le => Ordering::is_le,
                Token::Gt => Ordering::is_gt,
                Token::Ge => Ordering::is_ge,
                _ => break,
            };
            self.pos += 1;
            let right = self.parse_additive()?;
            if !matches!(op, Token::Eq | Token::Ne) && !has_known_order(&left, &right) {
                return Err(EvalError::Policy(
                    "#VALUE!: can't order text with symbols or accents".to_owned(),
                ));
            }
            left = error_as_value(compare_values(&left, &right).map(|o| Value::Bool(pred(o))))?;
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Value, EvalError> {
        let start = self.pos;
        let mut left = self.parse_multiplicative()?;
        while let Some(op @ (Token::Plus | Token::Minus)) = self.peek().cloned() {
            self.pos += 1;
            let right = self.parse_multiplicative()?;
            let is_last_step = start == 0 && self.pos == self.tokens.len();
            left = match (
                error_as_value(arithmetic(&op, &left, &right))?,
                right.as_number(),
            ) {
                (Value::Number(total), Ok(last)) if is_last_step => {
                    Value::Number(clear_residue(total, last))
                }
                (value, _) => value,
            };
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Value, EvalError> {
        let mut left = self.parse_unary()?;
        while let Some(op @ (Token::Star | Token::Slash)) = self.peek().cloned() {
            self.pos += 1;
            let right = self.parse_unary()?;
            left = error_as_value(arithmetic(&op, &left, &right))?;
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Value, EvalError> {
        match self.peek() {
            Some(Token::Plus) => {
                self.pos += 1;
                self.parse_unary().map(Value::resolved)
            }
            Some(Token::Minus) => {
                self.pos += 1;
                let value = self.parse_unary()?;
                error_as_value(value.as_number().map(|n| Value::Number(-n)))
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_sheet_cell(&mut self, sheet: &str) -> Result<Value, EvalError> {
        if self.next() != Some(Token::Bang) {
            return Err(EvalError::Syntax(
                "#REF!: expected '!' after sheet name".to_owned(),
            ));
        }
        let Some(Token::Ident(cell_tok)) = self.next() else {
            return Err(EvalError::Syntax(
                "#REF!: expected cell reference after '!'".to_owned(),
            ));
        };
        let (row, col) = parse_cell_ref(&cell_tok).ok_or_else(|| {
            EvalError::Syntax(format!("#REF!: invalid cell reference '{cell_tok}'"))
        })?;
        self.eval.eval_ref(sheet, row, col)
    }

    fn parse_ident(&mut self, ident: String) -> Result<Value, EvalError> {
        if self.peek() == Some(&Token::LParen) {
            return self.parse_function(&ident);
        }
        if self.peek() == Some(&Token::Bang) {
            return self.parse_sheet_cell(&ident);
        }
        match ident.to_ascii_uppercase().as_str() {
            "TRUE" => Ok(Value::Bool(true)),
            "FALSE" => Ok(Value::Bool(false)),
            _ => {
                let (row, col) = parse_cell_ref(&ident).ok_or_else(|| {
                    EvalError::Policy(format!("#NAME?: unknown identifier '{ident}'"))
                })?;
                self.eval.eval_ref(self.current_sheet, row, col)
            }
        }
    }

    fn parse_primary(&mut self) -> Result<Value, EvalError> {
        match self.next() {
            Some(Token::Number(n)) => Ok(Value::Number(n)),
            Some(Token::String(s)) => Ok(Value::Text(s)),
            Some(Token::LParen) => {
                let value = self.parse_comparison()?;
                if self.next() != Some(Token::RParen) {
                    return Err(EvalError::Syntax(
                        "#VALUE!: missing closing parenthesis".to_owned(),
                    ));
                }
                Ok(value)
            }
            Some(Token::QuotedSheet(sheet)) => self.parse_sheet_cell(&sheet),
            Some(Token::Ident(ident)) => self.parse_ident(ident),
            _ => Err(EvalError::Syntax(
                "#VALUE!: unexpected token in formula".to_owned(),
            )),
        }
    }

    fn try_parse_range(&mut self) -> Result<Option<ArgValue>, EvalError> {
        let saved = self.pos;
        let sheet = match self.peek() {
            Some(Token::QuotedSheet(s) | Token::Ident(s))
                if self.tokens.get(self.pos + 1) == Some(&Token::Bang) =>
            {
                let s = s.clone();
                self.pos += 2;
                s
            }
            _ => self.current_sheet.to_owned(),
        };
        let (Some(Token::Ident(a)), Some(Token::Colon), Some(Token::Ident(b))) = (
            self.tokens.get(self.pos).cloned(),
            self.tokens.get(self.pos + 1),
            self.tokens.get(self.pos + 2).cloned(),
        ) else {
            self.pos = saved;
            return Ok(None);
        };
        let (Some((r1, c1)), Some((r2, c2))) = (parse_cell_ref(&a), parse_cell_ref(&b)) else {
            return Err(EvalError::Syntax(format!(
                "#REF!: {a}:{b} is not a worksheet range"
            )));
        };
        self.pos += 3;
        let rows = r1.abs_diff(r2).saturating_add(1);
        let cols = c1.abs_diff(c2).saturating_add(1);
        if rows.saturating_mul(cols) > MAX_RANGE_CELLS {
            return Err(EvalError::Policy(format!(
                "#REF!: {a}:{b} covers more than {MAX_RANGE_CELLS} cells"
            )));
        }
        let cells = self.eval_range_cells(&sheet, r1, c1, r2, c2)?;
        Ok(Some(ArgValue::Range(CellRange {
            shape: (rows, cols),
            cells,
        })))
    }

    fn eval_range_cells(
        &mut self,
        sheet: &str,
        r1: usize,
        c1: usize,
        r2: usize,
        c2: usize,
    ) -> Result<Result<Vec<Value>, Value>, EvalError> {
        let sheet = match self.eval.sheet(sheet) {
            Ok(sheet) => sheet,
            Err(missing) => return Ok(Err(error_as_value(Err(missing))?)),
        };
        let mut values = Vec::new();
        for row in r1.min(r2)..=r1.max(r2) {
            for col in c1.min(c2)..=c1.max(c2) {
                values.push(self.eval.eval_cell(&CellCoord {
                    sheet: sheet.clone(),
                    row,
                    col,
                })?);
            }
        }
        Ok(Ok(values))
    }

    fn parse_function(&mut self, name: &str) -> Result<Value, EvalError> {
        let upper = name.to_ascii_uppercase();
        self.pos += 1;
        if !SUPPORTED_FUNCTIONS.contains(&upper.as_str()) {
            return Err(EvalError::Policy(format!(
                "#NAME?: unsupported function '{upper}'"
            )));
        }
        let mut args = Vec::new();
        if self.peek() != Some(&Token::RParen) {
            loop {
                args.push(match self.try_parse_range()? {
                    Some(range) => range,
                    None => ArgValue::Scalar(self.parse_comparison()?),
                });
                match self.peek() {
                    Some(Token::Comma) => self.pos += 1,
                    Some(Token::RParen) => break,
                    _ => {
                        return Err(EvalError::Syntax(format!(
                            "#VALUE!: malformed arguments in {upper}()"
                        )));
                    }
                }
            }
        }
        self.pos += 1;
        error_as_value(eval_function(&upper, &args))
    }
}
