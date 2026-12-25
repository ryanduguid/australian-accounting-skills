// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Spreadsheet cell coordinates, tokenizer and recursive-descent parser for
//! deterministic `.xlsx` formula verification.

use crate::formula_funcs::{
    ArgValue, DISALLOWED_FUNCTIONS, EvalError, SUPPORTED_FUNCTIONS, Value, compare_values,
    eval_function,
};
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
    cache: BTreeMap<CellCoord, Result<Value, EvalError>>,
    visiting: BTreeSet<CellCoord>,
}

impl<'a> WorkbookEvaluator<'a> {
    pub fn new(grid: &'a BTreeMap<CellCoord, GridCell>) -> Self {
        Self {
            grid,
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
        Ok(num)
    }

    fn eval_cell_inner(&mut self, coord: &CellCoord) -> Result<Value, EvalError> {
        match self.grid.get(coord) {
            None => Ok(Value::Empty),
            Some(GridCell::Number(n)) => Ok(Value::Number(*n)),
            Some(GridCell::Bool(b)) => Ok(Value::Bool(*b)),
            Some(GridCell::Text(t)) => Ok(Value::Text(t.clone())),
            Some(GridCell::Error(err)) => Err(EvalError::Formula(err.clone())),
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
                    Ok(value)
                }
            }
        }
    }

    fn eval_cell(&mut self, coord: &CellCoord) -> Result<Value, EvalError> {
        if let Some(cached) = self.cache.get(coord) {
            return cached.clone();
        }
        if !self.visiting.insert(coord.clone()) {
            return Err(EvalError::Formula(format!(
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

fn defer_formula<T>(res: Result<T, EvalError>) -> Result<Result<T, EvalError>, EvalError> {
    match res {
        Ok(value) => Ok(Ok(value)),
        Err(err @ EvalError::Formula(_)) => Ok(Err(err)),
        Err(err @ (EvalError::Policy(_) | EvalError::Syntax(_))) => Err(err),
    }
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
        let mut left = defer_formula(self.parse_additive())?;
        while let Some(op) = self.peek().cloned() {
            let pred: fn(i32) -> bool = match op {
                Token::Eq => |c| c == 0,
                Token::Ne => |c| c != 0,
                Token::Lt => |c| c < 0,
                Token::Le => |c| c <= 0,
                Token::Gt => |c| c > 0,
                Token::Ge => |c| c >= 0,
                _ => break,
            };
            self.pos += 1;
            let right = defer_formula(self.parse_additive())?;
            left = left.and_then(|l| {
                let r = right?;
                compare_values(&l, &r).map(|c| Value::Bool(pred(c)))
            });
        }
        left
    }

    fn parse_additive(&mut self) -> Result<Value, EvalError> {
        let mut left = defer_formula(self.parse_multiplicative())?;
        while let Some(op @ (Token::Plus | Token::Minus)) = self.peek().cloned() {
            self.pos += 1;
            let right = defer_formula(self.parse_multiplicative())?;
            left = left.and_then(|l| {
                let r = right?;
                let (ln, rn) = (l.as_number()?, r.as_number()?);
                Ok(Value::Number(if op == Token::Plus {
                    ln + rn
                } else {
                    ln - rn
                }))
            });
        }
        left
    }

    fn parse_multiplicative(&mut self) -> Result<Value, EvalError> {
        let mut left = defer_formula(self.parse_unary())?;
        while let Some(op @ (Token::Star | Token::Slash)) = self.peek().cloned() {
            self.pos += 1;
            let right = defer_formula(self.parse_unary())?;
            left = left.and_then(|l| {
                let r = right?;
                let (ln, rn) = (l.as_number()?, r.as_number()?);
                if op == Token::Slash {
                    if rn == 0.0 {
                        return Err(EvalError::Formula("#DIV/0!: division by zero".to_owned()));
                    }
                    Ok(Value::Number(ln / rn))
                } else {
                    Ok(Value::Number(ln * rn))
                }
            });
        }
        left
    }

    fn parse_unary(&mut self) -> Result<Value, EvalError> {
        match self.peek() {
            Some(Token::Plus) => {
                self.pos += 1;
                Ok(Value::Number(self.parse_unary()?.as_number()?))
            }
            Some(Token::Minus) => {
                self.pos += 1;
                Ok(Value::Number(-self.parse_unary()?.as_number()?))
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_sheet_cell(&mut self, sheet: String) -> Result<Value, EvalError> {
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
        self.eval.eval_cell(&CellCoord { sheet, row, col })
    }

    fn parse_ident(&mut self, ident: String) -> Result<Value, EvalError> {
        if self.peek() == Some(&Token::LParen) {
            return self.parse_function(&ident);
        }
        if self.peek() == Some(&Token::Bang) {
            return self.parse_sheet_cell(ident);
        }
        match ident.to_ascii_uppercase().as_str() {
            "TRUE" => Ok(Value::Bool(true)),
            "FALSE" => Ok(Value::Bool(false)),
            _ => {
                let (row, col) = parse_cell_ref(&ident).ok_or_else(|| {
                    EvalError::Formula(format!("#NAME?: unknown identifier '{ident}'"))
                })?;
                self.eval.eval_cell(&CellCoord {
                    sheet: self.current_sheet.to_owned(),
                    row,
                    col,
                })
            }
        }
    }

    fn parse_primary(&mut self) -> Result<Value, EvalError> {
        match self.next() {
            Some(Token::Number(n)) => Ok(Value::Number(n)),
            Some(Token::String(s)) => Ok(Value::Text(s)),
            Some(Token::LParen) => {
                let value = defer_formula(self.parse_comparison())?;
                if self.next() != Some(Token::RParen) {
                    return Err(EvalError::Syntax(
                        "#VALUE!: missing closing parenthesis".to_owned(),
                    ));
                }
                value
            }
            Some(Token::QuotedSheet(sheet)) => self.parse_sheet_cell(sheet),
            Some(Token::Ident(ident)) => self.parse_ident(ident),
            _ => Err(EvalError::Syntax(
                "#VALUE!: unexpected token in formula".to_owned(),
            )),
        }
    }

    fn try_parse_range(&mut self) -> Result<Option<Vec<Value>>, EvalError> {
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
            self.pos = saved;
            return Ok(None);
        };
        self.pos += 3;
        let rows = r1.abs_diff(r2).saturating_add(1);
        let cols = c1.abs_diff(c2).saturating_add(1);
        if rows.saturating_mul(cols) > MAX_RANGE_CELLS {
            return Err(EvalError::Policy(format!(
                "#REF!: {a}:{b} covers more than {MAX_RANGE_CELLS} cells"
            )));
        }
        let mut values = Vec::new();
        let mut first_err = None;
        for row in r1.min(r2)..=r1.max(r2) {
            for col in c1.min(c2)..=c1.max(c2) {
                match self.eval.eval_cell(&CellCoord {
                    sheet: sheet.clone(),
                    row,
                    col,
                }) {
                    Ok(v) => values.push(v),
                    Err(err @ (EvalError::Policy(_) | EvalError::Syntax(_))) => return Err(err),
                    Err(err @ EvalError::Formula(_)) => {
                        first_err.get_or_insert(err);
                    }
                }
            }
        }
        if let Some(err) = first_err {
            return Err(err);
        }
        Ok(Some(values))
    }

    fn parse_iferror(&mut self) -> Result<Value, EvalError> {
        let first = defer_formula(self.parse_comparison())?;
        if self.next() != Some(Token::Comma) {
            return Err(EvalError::Syntax(
                "#VALUE!: IFERROR requires 2 arguments".to_owned(),
            ));
        }
        let fallback = defer_formula(self.parse_comparison())?;
        if self.next() != Some(Token::RParen) {
            return Err(EvalError::Syntax(
                "#VALUE!: missing closing parenthesis for IFERROR".to_owned(),
            ));
        }
        first.or(fallback)
    }

    fn parse_function(&mut self, name: &str) -> Result<Value, EvalError> {
        let upper = name.to_ascii_uppercase();
        self.pos += 1;
        if upper == "IFERROR" {
            return self.parse_iferror();
        }
        if !SUPPORTED_FUNCTIONS.contains(&upper.as_str()) {
            return Err(EvalError::Policy(format!(
                "#NAME?: unsupported function '{upper}'"
            )));
        }
        let mut args = Vec::new();
        let mut first_err = None;
        if self.peek() != Some(&Token::RParen) {
            loop {
                let arg = self.try_parse_range().and_then(|opt| match opt {
                    Some(range) => Ok(ArgValue::Range(range)),
                    None => self.parse_comparison().map(ArgValue::Scalar),
                });
                match defer_formula(arg)? {
                    Ok(val) => args.push(val),
                    Err(err) => {
                        first_err.get_or_insert(err);
                    }
                }
                match self.peek() {
                    Some(Token::Comma) => self.pos += 1,
                    Some(Token::RParen) => break,
                    _ => {
                        return Err(EvalError::Syntax(first_err.map_or_else(
                            || format!("#VALUE!: malformed arguments in {upper}()"),
                            EvalError::into_message,
                        )));
                    }
                }
            }
        }
        self.pos += 1;
        if let Some(err) = first_err {
            return Err(err);
        }
        eval_function(&upper, &args)
    }
}
