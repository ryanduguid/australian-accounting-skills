// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use crate::formula_funcs::{
    ArgValue, EvalError, Value, cell_ref, col_to_letters, compare_values, eval_function,
    parse_cell_ref,
};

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

#[test]
fn compare_values_handles_text_and_numeric_ordering() {
    assert_eq!(
        compare_values(
            &Value::Text("abc".to_owned()),
            &Value::Text("ABC".to_owned())
        )
        .expect("case-insensitive eq"),
        0
    );
    assert_eq!(
        compare_values(
            &Value::Text("apple".to_owned()),
            &Value::Text("Banana".to_owned())
        )
        .expect("text lt"),
        -1
    );
    assert_eq!(
        compare_values(&Value::Number(5.0), &Value::Number(5.0)).expect("num eq"),
        0
    );
    assert_eq!(
        compare_values(&Value::Number(2.0), &Value::Number(5.0)).expect("num lt"),
        -1
    );
    assert_eq!(
        compare_values(&Value::Number(9.0), &Value::Number(5.0)).expect("num gt"),
        1
    );
}

#[test]
fn aggregates_handle_scalars_empty_ranges_and_errors() {
    let sum = eval_function(
        "SUM",
        &[
            ArgValue::Scalar(Value::Empty),
            ArgValue::Scalar(Value::Number(4.0)),
            ArgValue::Range(vec![Value::Text("skip".to_owned()), Value::Number(6.0)]),
        ],
    )
    .expect("sum")
    .as_number()
    .expect("sum num");
    assert!((sum - 10.0).abs() < 1e-9);

    let avg_err = eval_function("AVERAGE", &[ArgValue::Range(Vec::new())])
        .expect_err("empty average")
        .into_message();
    assert!(avg_err.contains("#DIV/0!"));

    let abs_arity = eval_function("ABS", &[])
        .expect_err("abs arity")
        .into_message();
    assert!(abs_arity.contains("ABS expects 1 argument"));

    let abs_range = eval_function("ABS", &[ArgValue::Range(vec![Value::Number(1.0)])])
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
            ArgValue::Range(vec![Value::Bool(true)]),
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
    let arity = eval_function("SUMIF", &[ArgValue::Range(Vec::new())])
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

    let bad_second = eval_function(
        "SUMIF",
        &[ArgValue::Range(Vec::new()), ArgValue::Range(Vec::new())],
    )
    .expect_err("range criterion")
    .into_message();
    assert!(bad_second.contains("criterion must be scalar"));

    let bad_third = eval_function(
        "SUMIF",
        &[
            ArgValue::Range(Vec::new()),
            ArgValue::Scalar(Value::Number(1.0)),
            ArgValue::Scalar(Value::Number(1.0)),
        ],
    )
    .expect_err("scalar sum range")
    .into_message();
    assert!(bad_third.contains("third argument must be a range"));
}

#[test]
fn sumif_covers_numeric_and_comparison_criteria() {
    let vals = || {
        ArgValue::Range(vec![
            Value::Number(5.0),
            Value::Number(10.0),
            Value::Number(15.0),
            Value::Bool(true),
        ])
    };
    let cases = [
        (Value::Number(10.0), 10.0),
        (Value::Text(">=10".to_owned()), 25.0),
        (Value::Text("<=10".to_owned()), 15.0),
        (Value::Text(">10".to_owned()), 15.0),
        (Value::Text("<10".to_owned()), 5.0),
        (Value::Text("10".to_owned()), 10.0),
        (Value::Text(">bad".to_owned()), 0.0),
    ];
    for (crit, expected) in cases {
        let res = eval_function("SUMIF", &[vals(), ArgValue::Scalar(crit)])
            .expect("sumif")
            .as_number()
            .expect("sumif num");
        assert!((res - expected).abs() < 1e-9);
    }
}

#[test]
fn cell_ref_and_col_letters_cover_multi_letter_and_invalid_inputs() {
    assert_eq!(col_to_letters(26), "AA");
    assert_eq!(col_to_letters(702), "AAA");
    assert_eq!(cell_ref(0, 26), "AA1");
    assert!(parse_cell_ref("123").is_none());
    assert!(parse_cell_ref("A1B").is_none());
    assert!(parse_cell_ref("A_1").is_none());
    assert!(parse_cell_ref("A0").is_none());
}
