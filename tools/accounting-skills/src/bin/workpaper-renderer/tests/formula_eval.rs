// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use crate::formula::{CellCoord, GridCell, WorkbookEvaluator};
use std::collections::BTreeMap;

fn coord(sheet: &str, row: usize, col: usize) -> CellCoord {
    CellCoord {
        sheet: sheet.to_owned(),
        row,
        col,
    }
}

fn eval_one(formula: &str) -> Result<f64, String> {
    let mut grid = BTreeMap::new();
    let target = coord("S", 0, 0);
    grid.insert(target.clone(), GridCell::Formula(formula.to_owned()));
    let mut ev = WorkbookEvaluator::new(&grid);
    ev.eval_numeric(&target)
}

#[test]
fn iferror_cannot_mask_a_forbidden_function_or_evaluate_its_arguments() {
    for formula in ["=WEBSERVICE(1/0)", "=IFERROR(webservice(1/0),0)"] {
        let error = eval_one(formula).unwrap_err();
        assert!(error.contains("disallowed external or volatile function 'WEBSERVICE'"));
    }
}

#[test]
fn iferror_handles_range_errors_without_hiding_policy_or_syntax_errors() {
    let mut grid = BTreeMap::new();
    grid.insert(coord("S", 0, 0), GridCell::Number(10.0));
    grid.insert(coord("S", 1, 0), GridCell::Formula("=1/0".to_owned()));
    grid.insert(coord("S", 2, 0), GridCell::Number(30.0));
    grid.insert(
        coord("S", 0, 1),
        GridCell::Formula("=WEBSERVICE(\"https://example.invalid\")".to_owned()),
    );
    grid.insert(
        coord("S", 0, 2),
        GridCell::Formula("=IFERROR(SUM(A1:A3), 99)".to_owned()),
    );
    grid.insert(
        coord("S", 1, 2),
        GridCell::Formula("=IFERROR(SUM(A1:A3, B1), 99)".to_owned()),
    );
    grid.insert(
        coord("S", 2, 2),
        GridCell::Formula("=IFERROR(SUM(A1:A2, 99)".to_owned()),
    );
    grid.insert(
        coord("S", 3, 2),
        GridCell::Formula("=IFERROR(NOPE(1), 99)".to_owned()),
    );
    grid.insert(
        coord("S", 4, 2),
        GridCell::Formula("=IFERROR(NOPE(1/0), 99)".to_owned()),
    );
    let mut ev = WorkbookEvaluator::new(&grid);
    assert!((ev.eval_numeric(&coord("S", 0, 2)).expect("range err") - 99.0).abs() < 1e-9);
    assert!(
        ev.eval_numeric(&coord("S", 1, 2))
            .expect_err("later arg policy")
            .contains("disallowed external or volatile function 'WEBSERVICE'")
    );
    assert!(
        ev.eval_numeric(&coord("S", 2, 2))
            .expect_err("missing paren")
            .contains("IFERROR requires 2 arguments")
    );
    for row in [3, 4] {
        assert!(
            ev.eval_numeric(&coord("S", row, 2))
                .expect_err("unsupported fn")
                .contains("unsupported function 'NOPE'")
        );
    }

    // Policy error later in the same range must not be hidden by an earlier formula error.
    let mut range_grid = BTreeMap::new();
    range_grid.insert(coord("S", 0, 0), GridCell::Formula("=1/0".to_owned()));
    range_grid.insert(
        coord("S", 1, 0),
        GridCell::Formula("=WEBSERVICE(\"https://example.invalid\")".to_owned()),
    );
    range_grid.insert(
        coord("S", 0, 1),
        GridCell::Formula("=IFERROR(SUM(A1:A2), 99)".to_owned()),
    );
    let mut range_ev = WorkbookEvaluator::new(&range_grid);
    assert!(
        range_ev
            .eval_numeric(&coord("S", 0, 1))
            .expect_err("later cell policy")
            .contains("disallowed external or volatile function 'WEBSERVICE'")
    );

    // First formula error must win over later formula errors in ranges and arg lists,
    // and indirect/fallback unsupported functions must still refuse as policy errors.
    let mut order_grid = BTreeMap::new();
    order_grid.insert(coord("S", 0, 0), GridCell::Formula("=1/0".to_owned()));
    order_grid.insert(coord("S", 1, 0), GridCell::Error("#REF!".to_owned()));
    order_grid.insert(coord("S", 0, 1), GridCell::Error("#REF!".to_owned()));
    order_grid.insert(coord("S", 1, 1), GridCell::Formula("=1+NOPE(1)".to_owned()));
    order_grid.insert(
        coord("S", 0, 2),
        GridCell::Formula("=SUM(A1:A2)".to_owned()),
    );
    order_grid.insert(
        coord("S", 1, 2),
        GridCell::Formula("=SUM(A1, B1)".to_owned()),
    );
    order_grid.insert(
        coord("S", 2, 2),
        GridCell::Formula("=IFERROR(SUM(A1:A2, B2), 99)".to_owned()),
    );
    order_grid.insert(
        coord("S", 3, 2),
        GridCell::Formula("=IFERROR(1/0, NOPE(1))".to_owned()),
    );
    let mut order_ev = WorkbookEvaluator::new(&order_grid);
    assert!(
        order_ev
            .eval_numeric(&coord("S", 0, 2))
            .expect_err("first range error")
            .contains("#DIV/0!")
    );
    assert!(
        order_ev
            .eval_numeric(&coord("S", 1, 2))
            .expect_err("first arg error")
            .contains("#DIV/0!")
    );
    assert!(
        order_ev
            .eval_numeric(&coord("S", 2, 2))
            .expect_err("indirect unsupported fn")
            .contains("unsupported function 'NOPE'")
    );
    assert!(
        order_ev
            .eval_numeric(&coord("S", 3, 2))
            .expect_err("fallback unsupported fn")
            .contains("unsupported function 'NOPE'")
    );
}

#[test]
fn arithmetic_unary_parentheses_and_comparisons() {
    let cases = [
        ("=3*4", 12.0),
        ("=10/2", 5.0),
        ("=+5", 5.0),
        ("=-5", -5.0),
        ("=(1+2)*3", 9.0),
        ("=IF(1=1, 1, 0)", 1.0),
        ("=IF(1<>2, 1, 0)", 1.0),
        ("=IF(1<2, 1, 0)", 1.0),
        ("=IF(1<1, 1, 0)", 0.0),
        ("=IF(1<=2, 1, 0)", 1.0),
        ("=IF(2>1, 1, 0)", 1.0),
        ("=IF(2>2, 1, 0)", 0.0),
        ("=IF(1>2, 1, 0)", 0.0),
        ("=IF(2>=2, 1, 0)", 1.0),
        ("=IF(TRUE, 1, 0)", 1.0),
        ("=IF(FALSE, 1, 0)", 0.0),
        ("=IF(\"a\"\"b\"=\"a\"\"b\", 1, 0)", 1.0),
        ("=IFERROR(42, 0)", 42.0),
        ("=SUM()", 0.0),
    ];
    for (formula, expected) in cases {
        let actual = eval_one(formula).expect(formula);
        assert!(
            (actual - expected).abs() < 1e-9,
            "{formula}: got {actual}, expected {expected}"
        );
    }
}

#[test]
fn cross_sheet_refs_ranges_bool_error_and_non_finite_overflow() {
    let mut grid = BTreeMap::new();
    grid.insert(coord("Bob's Sheet", 0, 0), GridCell::Number(7.0));
    grid.insert(coord("Sheet2", 0, 0), GridCell::Number(10.0));
    grid.insert(coord("Sheet2", 1, 0), GridCell::Number(20.0));
    grid.insert(coord("S", 0, 0), GridCell::Bool(true));
    grid.insert(coord("S", 0, 1), GridCell::Error("#REF!".to_owned()));
    grid.insert(coord("S", 0, 2), GridCell::Number(1e308));
    grid.insert(
        coord("S", 1, 0),
        GridCell::Formula("='Bob''s Sheet'!A1".to_owned()),
    );
    grid.insert(coord("S", 1, 1), GridCell::Formula("=Sheet2!A1".to_owned()));
    grid.insert(
        coord("S", 1, 2),
        GridCell::Formula("=SUM(Sheet2!A1:A2)".to_owned()),
    );
    grid.insert(
        coord("S", 1, 3),
        GridCell::Formula("=IF(A1, 5, 0)".to_owned()),
    );
    grid.insert(coord("S", 1, 4), GridCell::Formula("=B1+1".to_owned()));
    grid.insert(coord("S", 1, 5), GridCell::Formula("=C1*10".to_owned()));

    let mut ev = WorkbookEvaluator::new(&grid);
    assert!((ev.eval_numeric(&coord("S", 1, 0)).expect("quoted") - 7.0).abs() < 1e-9);
    assert!((ev.eval_numeric(&coord("S", 1, 1)).expect("unquoted") - 10.0).abs() < 1e-9);
    assert!((ev.eval_numeric(&coord("S", 1, 2)).expect("range") - 30.0).abs() < 1e-9);
    assert!((ev.eval_numeric(&coord("S", 1, 3)).expect("bool") - 5.0).abs() < 1e-9);
    assert!(
        ev.eval_numeric(&coord("S", 1, 4))
            .expect_err("error cell")
            .contains("#REF!")
    );
    assert!(
        ev.eval_numeric(&coord("S", 1, 5))
            .expect_err("overflow")
            .contains("#NUM!: non-finite result")
    );
}

#[test]
fn tokenizer_and_syntax_errors() {
    let cases = [
        ("=\"unterminated", "unterminated string"),
        ("='unterminated", "unterminated sheet"),
        ("=1.2.3", "invalid number"),
        ("=@1", "unexpected character"),
        ("=", "empty formula"),
        ("=1 2", "unexpected trailing tokens"),
        ("=(1+2", "missing closing parenthesis"),
        ("=)", "unexpected token"),
    ];
    for (formula, needle) in cases {
        let err = eval_one(formula).expect_err(formula);
        assert!(err.contains(needle), "{formula}: got '{err}'");
    }
}

#[test]
fn sheet_ident_range_and_function_errors() {
    let cases = [
        ("='Sheet2'A1", "expected '!'"),
        ("='Sheet2'!123", "expected cell reference"),
        ("='Sheet2'!NOTCELL", "invalid cell reference"),
        ("=UNKNOWN_IDENT", "unknown identifier"),
        ("=SUM(FOO:BAR)", "unknown identifier"),
        ("=IFERROR(1)", "IFERROR requires 2 arguments"),
        ("=IFERROR(1, 2", "missing closing parenthesis for IFERROR"),
        ("=SUM(1 2)", "malformed arguments in SUM()"),
    ];
    for (formula, needle) in cases {
        let err = eval_one(formula).expect_err(formula);
        assert!(err.contains(needle), "{formula}: got '{err}'");
    }
}

#[test]
fn binary_and_parenthesised_formula_errors_defer_under_iferror() {
    for (formula, expected) in [
        ("=IFERROR(1/0 + 1, 99)", 99.0),
        ("=IFERROR(1 + 1/0, 99)", 99.0),
        ("=IFERROR(1/0 - 1, 99)", 99.0),
        ("=IFERROR(1/0 * 2, 99)", 99.0),
        ("=IFERROR(2 * (1/0), 99)", 99.0),
        ("=IFERROR(1/0 = 1, 99)", 99.0),
        ("=IFERROR(1 = 1/0, 99)", 99.0),
        ("=IFERROR((1/0), 99)", 99.0),
        ("=IFERROR((1/0) + 1, 99)", 99.0),
        ("=IFERROR(-(1/0) + 1, 99)", 99.0),
        ("=IFERROR(SUM(1/0, 1), 99)", 99.0),
        ("=IFERROR(42, 1/0)", 42.0),
    ] {
        let actual = eval_one(formula).expect(formula);
        assert!((actual - expected).abs() < 1e-9, "{formula}: got {actual}");
    }
    for bad in [
        "=IFERROR(42, *)",
        "=IFERROR(42, (*))",
        "=IFERROR(1/0 + *, 99)",
        "=IFERROR(1/0 + ), 99)",
        "=IFERROR(1/0 + (*), 99)",
        "=IFERROR((1/0, 99)",
    ] {
        assert!(eval_one(bad).is_err(), "malformed syntax must fail: {bad}");
    }
}

#[test]
fn binary_and_parenthesised_formula_errors_do_not_hide_policy_errors() {
    let mut grid = BTreeMap::new();
    grid.insert(coord("S", 0, 0), GridCell::Formula("=1/0".to_owned()));
    grid.insert(coord("S", 1, 0), GridCell::Number(2.0));
    grid.insert(coord("S", 0, 1), GridCell::Formula("=NOPE(1)".to_owned()));
    grid.insert(
        coord("S", 1, 1),
        GridCell::Formula("=1/0 + NOPE(1)".to_owned()),
    );
    let policy_cases = [
        "=IFERROR(1/0 + NOPE(1), 99)",
        "=IFERROR(1/0 * NOPE(1), 99)",
        "=IFERROR(1/0 = NOPE(1), 99)",
        "=IFERROR((1/0) + NOPE(1), 99)",
        "=IFERROR((1/0 + NOPE(1)), 99)",
        "=IFERROR(SUM(1/0, NOPE(1)), 99)",
        "=IFERROR(SUM(A1:A2) + B1, 99)",
        "=IFERROR(B2, 99)",
        "=IFERROR(42, NOPE(1))",
        "=1/0 + NOPE(1)",
    ];
    for (idx, formula) in policy_cases.iter().enumerate() {
        grid.insert(coord("S", idx, 2), GridCell::Formula((*formula).to_owned()));
    }
    let mut ev = WorkbookEvaluator::new(&grid);
    for (idx, formula) in policy_cases.iter().enumerate() {
        let err = ev.eval_numeric(&coord("S", idx, 2)).expect_err(formula);
        assert!(
            err.contains("unsupported function 'NOPE'"),
            "{formula}: {err}"
        );
    }
    assert!(
        eval_one("=IFERROR(1/0 + SUM(A1:A1048577), 99)")
            .expect_err("oversized rhs range")
            .contains("covers more than")
    );
}
