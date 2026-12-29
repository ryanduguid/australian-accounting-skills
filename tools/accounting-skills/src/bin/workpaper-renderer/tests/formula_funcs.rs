// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use crate::formula_funcs::{
    ArgValue, CellRange, EvalError, Value, cell_ref, col_to_letters, compare_values, eval_function,
    parse_cell_ref,
};
use std::cmp::Ordering;

fn column(values: Vec<Value>) -> ArgValue {
    ArgValue::Range(CellRange {
        shape: (values.len(), 1),
        cells: Ok(values),
    })
}

#[test]
fn value_conversions_cover_bool_empty_and_text_cases() {
    assert!((Value::Bool(true).as_number().expect("true") - 1.0).abs() < 1e-9);
    assert!((Value::Bool(false).as_number().expect("false") - 0.0).abs() < 1e-9);
    assert!((Value::Empty.as_number().expect("empty") - 0.0).abs() < 1e-9);
    assert!(
        (Value::Text(" 42.5 ".to_owned())
            .as_number()
            .expect("numeric text")
            - 42.5)
            .abs()
            < 1e-9
    );

    let nan_err = Value::Text("NaN".to_owned())
        .as_number()
        .expect_err("NaN text")
        .into_message();
    assert!(nan_err.contains("cannot convert text 'NaN'"));

    let bad_err = Value::Text("abc".to_owned())
        .as_number()
        .expect_err("non-numeric text")
        .into_message();
    assert!(bad_err.contains("cannot convert text 'abc'"));

    assert!(Value::Number(2.0).as_bool().expect("nonzero"));
    assert!(!Value::Number(0.0).as_bool().expect("zero"));
    assert!(!Value::Empty.as_bool().expect("empty bool"));
    let bool_err = Value::Text("yes".to_owned())
        .as_bool()
        .expect_err("text as bool")
        .into_message();
    assert!(bool_err.contains("cannot treat text 'yes'"));
}

fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

#[test]
fn compare_values_orders_as_excel_does() {
    use Value::{Bool, Empty, Number};
    // Each row's order was read from Excel.
    let cases = [
        (text("abc"), text("ABC"), Ordering::Equal),
        (text("apple"), text("Banana"), Ordering::Less),
        (Number(5.0), Number(5.0), Ordering::Equal),
        (Number(2.0), Number(5.0), Ordering::Less),
        (Number(9.0), Number(5.0), Ordering::Greater),
        // 3000000.3000000003 against 3000000.3, then 1E-13 against 0.
        (
            Number(1_000_000.1 + 2_000_000.2),
            Number(3_000_000.3),
            Ordering::Equal,
        ),
        (Number(1e-13), Number(0.0), Ordering::Greater),
        (text("200"), Number(200.0), Ordering::Greater),
        (Number(200.0), text("200"), Ordering::Less),
        (Bool(true), Number(1.0), Ordering::Greater),
        (Bool(true), text("zzz"), Ordering::Greater),
        (text("zzz"), Bool(true), Ordering::Less),
        (Bool(true), Bool(false), Ordering::Greater),
        (Empty, Empty, Ordering::Equal),
        (Empty, text(""), Ordering::Equal),
        (Empty, text("a"), Ordering::Less),
        (Empty, Number(0.0), Ordering::Equal),
        (Empty, Bool(false), Ordering::Equal),
    ];
    for (left, right, expected) in cases {
        assert_eq!(
            compare_values(&left, &right).expect("no error value"),
            expected,
            "{left:?} against {right:?}"
        );
    }
}

#[test]
fn round_takes_halves_away_from_zero_at_15_digits() {
    // Each result was read from Excel. In binary, 1.005 * 100 is just under 100.5.
    for (value, digits, expected) in [
        (1.005, 2.0, 1.01),
        (2.675, 2.0, 2.68),
        (-2.675, 2.0, -2.68),
        (1_234_567.885, 2.0, 1_234_567.89),
        (1250.0, -2.0, 1300.0),
        (0.499_999_999_9, 0.0, 0.0),
    ] {
        let args = [value, digits].map(|n| ArgValue::Scalar(Value::Number(n)));
        let rounded = eval_function("ROUND", &args)
            .expect("round")
            .as_number()
            .expect("round num");
        assert!(
            (rounded - expected).abs() < 1e-9,
            "ROUND({value}, {digits})"
        );
    }
}

#[test]
fn aggregates_handle_scalars_empty_ranges_and_errors() {
    let sum = eval_function(
        "SUM",
        &[
            ArgValue::Scalar(Value::Empty),
            ArgValue::Scalar(Value::Number(4.0)),
            column(vec![Value::Text("skip".to_owned()), Value::Number(6.0)]),
        ],
    )
    .expect("sum")
    .as_number()
    .expect("sum num");
    assert!((sum - 10.0).abs() < 1e-9);

    let avg_err = eval_function("AVERAGE", &[column(Vec::new())])
        .expect_err("empty average")
        .into_message();
    assert!(avg_err.contains("#DIV/0!"));

    let abs_arity = eval_function("ABS", &[])
        .expect_err("abs arity")
        .into_message();
    assert!(abs_arity.contains("ABS expects 1 argument"));

    let abs_range = eval_function("ABS", &[column(vec![Value::Number(1.0)])])
        .expect_err("abs range")
        .into_message();
    assert!(abs_range.contains("expected scalar argument"));

    let round_arity = eval_function("ROUND", &[ArgValue::Scalar(Value::Number(1.5))])
        .expect_err("round arity")
        .into_message();
    assert!(round_arity.contains("ROUND expects 2 arguments"));

    let unknown = eval_function("UNKNOWN", &[]).expect_err("unknown fn");
    assert!(matches!(unknown, EvalError::Policy(_)));
    assert!(
        unknown
            .into_message()
            .contains("unsupported function 'UNKNOWN'")
    );
}

#[test]
fn if_covers_arity_range_rejection_and_false_branches() {
    let arity = eval_function("IF", &[ArgValue::Scalar(Value::Bool(true))])
        .expect_err("if arity")
        .into_message();
    assert!(arity.contains("IF expects 2 or 3 arguments"));

    let range_cond = eval_function(
        "IF",
        &[
            column(vec![Value::Bool(true)]),
            ArgValue::Scalar(Value::Number(1.0)),
        ],
    )
    .expect_err("range condition")
    .into_message();
    assert!(range_cond.contains("IF condition must be scalar"));

    let three_arg_false = eval_function(
        "IF",
        &[
            ArgValue::Scalar(Value::Bool(false)),
            ArgValue::Scalar(Value::Number(1.0)),
            ArgValue::Scalar(Value::Number(7.0)),
        ],
    )
    .expect("if false 3 args")
    .as_number()
    .expect("num");
    assert!((three_arg_false - 7.0).abs() < 1e-9);

    let two_arg_false = eval_function(
        "IF",
        &[
            ArgValue::Scalar(Value::Bool(false)),
            ArgValue::Scalar(Value::Number(1.0)),
        ],
    )
    .expect("if false 2 args");
    assert!(matches!(two_arg_false, Value::Bool(false)));
}

#[test]
fn sumif_covers_validation_errors() {
    let arity = eval_function("SUMIF", &[column(Vec::new())])
        .expect_err("sumif arity")
        .into_message();
    assert!(arity.contains("SUMIF expects 2 or 3 arguments"));

    let bad_first = eval_function(
        "SUMIF",
        &[
            ArgValue::Scalar(Value::Number(1.0)),
            ArgValue::Scalar(Value::Number(1.0)),
        ],
    )
    .expect_err("scalar first")
    .into_message();
    assert!(bad_first.contains("first argument must be a range"));

    let bad_second = eval_function("SUMIF", &[column(Vec::new()), column(Vec::new())])
        .expect_err("range criterion")
        .into_message();
    assert!(bad_second.contains("criterion must be scalar"));

    let bad_third = eval_function(
        "SUMIF",
        &[
            column(Vec::new()),
            ArgValue::Scalar(Value::Number(1.0)),
            ArgValue::Scalar(Value::Number(1.0)),
        ],
    )
    .expect_err("scalar sum range")
    .into_message();
    assert!(bad_third.contains("third argument must be a range"));
}

#[test]
fn sumif_matches_criteria_as_excel_does() {
    // Each total was read from Excel.
    let cells = || {
        column(vec![
            Value::Number(5.0),
            Value::Number(10.0),
            text("10"),
            Value::Bool(true),
            text("GST"),
            Value::Empty,
        ])
    };
    let amounts = || column([1.0, 2.0, 4.0, 8.0, 16.0, 32.0].map(Value::Number).to_vec());
    let cases = [
        (Value::Number(10.0), 6.0),
        (text("10"), 6.0),
        (text("=10"), 6.0),
        (text("<>10"), 61.0),
        (text(">=10"), 2.0),
        (text("<=10"), 3.0),
        (text(">5"), 2.0),
        (text("<10"), 1.0),
        (text("> 5"), 2.0),
        (text("gst"), 16.0),
        (text("=GST"), 16.0),
        (text("<>GST"), 47.0),
        (Value::Bool(true), 8.0),
        (text("TRUE"), 8.0),
        (text("<>true"), 55.0),
        (text("false"), 0.0),
    ];
    for (criterion, expected) in cases {
        let label = format!("{criterion:?}");
        let total = eval_function("SUMIF", &[cells(), ArgValue::Scalar(criterion), amounts()])
            .expect("sumif")
            .as_number()
            .expect("sumif num");
        assert!((total - expected).abs() < 1e-9, "{label}: {total}");
    }
    // With no third argument, the matching cells themselves are added.
    let total = eval_function("SUMIF", &[cells(), ArgValue::Scalar(text(">5"))])
        .expect("two arguments")
        .as_number()
        .expect("sumif num");
    assert!((total - 10.0).abs() < 1e-9);
}

#[test]
fn sumif_refuses_what_it_cannot_match_instead_of_giving_zero() {
    let range = |len: usize| column(vec![Value::Number(1.0); len]);
    for criterion in [
        text("GST*"),
        text("GS?"),
        text("~*"),
        text(">bad"),
        text(">TRUE"),
        text(""),
        text("<>"),
        Value::Empty,
    ] {
        let label = format!("{criterion:?}");
        let error = eval_function("SUMIF", &[range(2), ArgValue::Scalar(criterion)])
            .expect_err("unsupported criterion");
        assert!(matches!(error, EvalError::Policy(_)), "{label}");
        assert!(error.into_message().contains("unsupported SUMIF criterion"));
    }

    let error = eval_function(
        "SUMIF",
        &[range(3), ArgValue::Scalar(Value::Number(1.0)), range(2)],
    )
    .expect_err("shorter sum range");
    assert!(error.into_message().contains("must be the same shape"));
}

#[test]
fn sumif_refuses_ambiguous_dates_and_non_excel_numeric_text() {
    // Year-shaped account codes, account codes beside numbers and missing criteria ranges refuse.
    let err_year = eval_function(
        "SUMIF",
        &[
            column(vec![text("6-2025")]),
            ArgValue::Scalar(text("6-2025")),
            column(vec![Value::Number(10.0)]),
        ],
    )
    .expect_err("6-2025 looks like a month-year date");
    assert!(matches!(err_year, EvalError::Policy(_)), "{err_year:?}");

    let err_mixed = eval_function(
        "SUMIF",
        &[
            column(vec![text("6-1000"), Value::Number(1.0)]),
            ArgValue::Scalar(text("6-1000")),
            column(vec![Value::Number(10.0), Value::Number(20.0)]),
        ],
    )
    .expect_err("account code with numeric criteria cell must refuse");
    assert!(matches!(err_mixed, EvalError::Policy(_)), "{err_mixed:?}");

    let missing_range = ArgValue::Range(CellRange {
        shape: (1, 1),
        cells: Err(Value::Error("#REF!".to_owned())),
    });
    let err_missing = eval_function("SUMIF", &[missing_range, ArgValue::Scalar(text("6-1000"))])
        .expect_err("missing criteria sheet with account-code-like text must refuse");
    assert!(
        matches!(err_missing, EvalError::Policy(_)),
        "{err_missing:?}"
    );

    // Date-like text inside criteria.cells against a numeric equality criterion must refuse.
    let err_date_cell = eval_function(
        "SUMIF",
        &[
            column(vec![text("30/06/2026")]),
            ArgValue::Scalar(Value::Number(46_203.0)),
            column(vec![Value::Number(10.0)]),
        ],
    )
    .expect_err("date-like text cell vs numeric criterion must refuse");
    assert!(
        matches!(err_date_cell, EvalError::Policy(_)),
        "{err_date_cell:?}"
    );
}

#[test]
fn sumif_refuses_date_text_without_four_digit_year() {
    let err_short_date = eval_function(
        "SUMIF",
        &[
            column(vec![text("30/06/26")]),
            ArgValue::Scalar(Value::Number(46_203.0)),
            column(vec![Value::Number(10.0)]),
        ],
    )
    .expect_err("date-like text without a 4-digit year must refuse");
    assert!(
        matches!(err_short_date, EvalError::Policy(_)),
        "{err_short_date:?}"
    );
}

#[test]
fn sumif_does_not_coerce_non_excel_numeric_text() {
    for (bad, target) in [
        ("1,2e3", 12_000.0),
        ("$100%", 1.0),
        ("0,000", 0.0),
        ("\u{a0}5", 5.0),
    ] {
        let total = eval_function(
            "SUMIF",
            &[
                column(vec![text(bad)]),
                ArgValue::Scalar(Value::Number(target)),
                column(vec![Value::Number(99.0)]),
            ],
        )
        .expect("non-numeric text does not error")
        .as_number()
        .expect("number");
        assert!(total.abs() < 1e-9, "bad text {bad:?} matched as {total}");
    }
}

#[test]
fn cell_ref_and_col_letters_cover_multi_letter_and_invalid_inputs() {
    assert_eq!(col_to_letters(26), "AA");
    assert_eq!(col_to_letters(702), "AAA");
    assert_eq!(cell_ref(0, 26), "AA1");
    assert!(parse_cell_ref("123").is_none());
    assert_eq!(parse_cell_ref("XFD1048576"), Some((1_048_575, 16_383)));
    assert!(parse_cell_ref("XFE1").is_none());
    assert!(parse_cell_ref("A1048577").is_none());
    assert!(parse_cell_ref("TOTAL1").is_none());
    assert!(parse_cell_ref("A1B").is_none());
    assert!(parse_cell_ref("A_1").is_none());
    assert!(parse_cell_ref("A0").is_none());
}
