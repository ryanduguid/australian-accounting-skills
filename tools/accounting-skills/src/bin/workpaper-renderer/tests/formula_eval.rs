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
    let mut ev = WorkbookEvaluator::new(&grid, ["S"]);
    ev.eval_numeric(&target)
}

#[test]
fn iferror_cannot_mask_a_forbidden_function_or_evaluate_its_arguments() {
    for formula in ["=WEBSERVICE(1/0)", "=IFERROR(webservice(1/0),0)"] {
        let error = eval_one(formula).unwrap_err();
        assert!(error.contains("disallowed external or volatile function 'WEBSERVICE'"));
    }
}

/// `eval_one` at J10 of a sheet that holds a cell of each kind. B2 is blank.
fn eval_among_cells(formula: &str) -> Result<f64, String> {
    let grid = BTreeMap::from([
        (coord("S", 0, 0), GridCell::Number(10.0)),
        (coord("S", 1, 0), GridCell::Formula("=1/0".to_owned())),
        (coord("S", 2, 0), GridCell::Number(20.0)),
        (coord("S", 0, 1), GridCell::Text("n/a".to_owned())),
        (coord("S", 2, 1), GridCell::Text("1,000".to_owned())),
        (coord("S", 0, 2), GridCell::Error("#N/A".to_owned())),
        (
            coord("S", 1, 2),
            GridCell::Formula("=VLOOKUP(1,A1:A3,1)".to_owned()),
        ),
        (coord("S", 0, 3), GridCell::Bool(true)),
        (coord("S", 1, 3), GridCell::Text("5".to_owned())),
        (coord("S", 2, 3), GridCell::Formula("=B2".to_owned())),
        (coord("S", 0, 4), GridCell::Number(9e307)),
        (coord("Data", 0, 0), GridCell::Number(4.0)),
        (coord("S", 9, 9), GridCell::Formula(formula.to_owned())),
    ]);
    WorkbookEvaluator::new(&grid, ["S", "Data", "Empty"]).eval_numeric(&coord("S", 9, 9))
}

fn assert_among_cells(cases: &[(&str, f64)]) {
    for (formula, expected) in cases {
        let actual = eval_among_cells(formula).expect(formula);
        assert!(
            (actual - expected).abs() < 1e-9,
            "{formula}: got {actual}, expected {expected}"
        );
    }
}

#[test]
fn spreadsheet_errors_give_the_result_excel_gives() {
    // Every expected value is what Excel 16 calculated for the same cells.
    assert_among_cells(&[
        // The error is found part-way through argument 1.
        ("=IFERROR(SUM(A1:A3),7)", 7.0),
        ("=IFERROR(SUM(C1:C1),7)", 7.0),
        ("=IFERROR(SUM(A2,A1),7)", 7.0),
        ("=IFERROR((A2),7)", 7.0),
        ("=IFERROR(A2+1,7)", 7.0),
        ("=IFERROR(1/A2*3,7)", 7.0),
        ("=IFERROR(-A2,7)", 7.0),
        ("=IFERROR(+A2,7)", 7.0),
        ("=IFERROR(ROUND(A2,2),7)", 7.0),
        ("=IFERROR(B1*2,7)", 7.0),
        ("=IFERROR(AVERAGE(B1:B2),7)", 7.0),
        ("=IFERROR(IF(A2,1,2),7)", 7.0),
        ("=IFERROR(IF(B1,1,2),7)", 7.0),
        ("=IFERROR(IF(A1=A2,1,2),7)", 7.0),
        ("=IFERROR(IF(\"a\"=A2,1,2),7)", 7.0),
        ("=IFERROR(SUMIF(A1:A3,\">5\",A2:A3),7)", 7.0),
        // Nested, and more than 1 in a formula.
        ("=IFERROR(IFERROR(1/0,3),7)", 3.0),
        ("=IFERROR(IFERROR(SUM(A1:A3),1/0),7)", 7.0),
        ("=IFERROR(IFERROR(SUM(A1:A3),A2+1),IFERROR(A2,3))", 3.0),
        ("=SUM(IFERROR(A2,1),IFERROR(SUM(A1:A3),2),4)", 7.0),
        // The fallback stays out of a formula that gives no error.
        ("=IFERROR(5,1/0)", 5.0),
        ("=IFERROR(IF(TRUE,1,1/0),7)", 1.0),
        ("=IF(FALSE,1/0,4)", 4.0),
        ("=IFERROR(IF(\"TRUE\",1,2),7)", 1.0),
        ("=IFERROR(IF(\"false\",1,2),7)", 2.0),
        ("=IFERROR(COUNT(A1:A3),7)", 2.0),
        ("=COUNT(A2,B1,B2,A1)", 1.0),
        ("=IFERROR(SUMIF(A1:A3,20,A1:A3),7)", 20.0),
        // A blank cell comes out of IFERROR as 0.
        ("=AVERAGE(6,IFERROR(B2,7))", 3.0),
        ("=AVERAGE(6,IFERROR(A2,B2))", 3.0),
        // Overflow.
        ("=IFERROR(E1*10,7)", 7.0),
        ("=IFERROR(SUM(E1,E1),7)", 7.0),
        ("=IF(TRUE,1,E1*10)", 1.0),
        ("=COUNT(E1*10,1)", 1.0),
        // A sheet the workbook does not have.
        ("=IFERROR(Missing!A1,7)", 7.0),
        ("=IFERROR(SUM('Missing'!A1:A2),7)", 7.0),
        ("=COUNT(Missing!A1:A2,1)", 1.0),
        ("=IFERROR(SUMIF(Missing!A1:A3,10),7)", 7.0),
        ("=IFERROR(SUMIF(A1:A3,10,Missing!A1:A3),7)", 7.0),
    ]);
}

#[test]
fn references_and_types_give_the_result_excel_gives() {
    // Every expected value is what Excel 16 calculated for the same cells.
    assert_among_cells(&[
        // Aggregates skip text, booleans and blanks in a cell.
        ("=MAX(D2)", 0.0),
        ("=MIN((D1))", 0.0),
        ("=SUM(B1,A1)", 10.0),
        ("=SUM(IF(TRUE,D2),1)", 1.0),
        ("=AVERAGE(D1,B2,4)", 4.0),
        ("=COUNT(D1,D2,B2,A1)", 1.0),
        // They use the same values once a formula works them out.
        ("=SUM(\"5\",TRUE)", 6.0),
        ("=MAX(+D2)", 5.0),
        ("=MAX(IFERROR(D2,0))", 5.0),
        ("=COUNT(+B2)", 1.0),
        ("=AVERAGE(D3,4)", 2.0),
        // Numbers come before text, and text before booleans.
        ("=IF(D2=5,1,2)", 2.0),
        ("=IF(D2>5,1,2)", 1.0),
        ("=IF(5<D2,1,2)", 1.0),
        ("=IF(A1=\"x\",1,2)", 2.0),
        ("=IF(D1>A1,1,2)", 1.0),
        ("=IF(A1<D1,1,2)", 1.0),
        ("=IF(D1>\"z\",1,2)", 1.0),
        ("=IF(\"z\"<D1,1,2)", 1.0),
        ("=IF(D1=TRUE,1,2)", 1.0),
        // A blank takes the type it is compared with.
        ("=IF(B2=\"\",1,2)", 1.0),
        ("=IF(\"\"=B2,1,2)", 1.0),
        ("=IF(B2<\"a\",1,2)", 1.0),
        ("=IF(\"a\">B2,1,2)", 1.0),
        ("=IF(B2=0,1,2)", 1.0),
        ("=IF(B2=FALSE,1,2)", 1.0),
        ("=IF(IFERROR(B2,1)=\"\",1,2)", 1.0),
        ("=IF(D3=\"\",1,2)", 2.0),
        ("=SUMIF(A1:A3,A1)", 10.0),
        // Sheet names ignore case, and a sheet may be empty.
        ("=data!A1", 4.0),
        ("=SUM('DATA'!A1:A2)", 4.0),
        ("=Empty!A1+1", 1.0),
    ]);
}

#[test]
fn a_zero_result_is_never_negative() {
    for formula in ["=SUM()", "=-B2", "=0*-1", "=ROUND(-0.4,0)"] {
        let actual = eval_among_cells(formula).expect(formula);
        assert_eq!(actual.to_bits(), 0.0_f64.to_bits(), "{formula}");
    }
}

#[test]
fn iferror_cannot_hide_what_the_evaluator_cannot_work_out() {
    let cases = [
        // Unsupported, wherever it sits.
        ("=IFERROR(VLOOKUP(1,A1:A3,1),7)", "function 'VLOOKUP'"),
        ("=IFERROR(1/0+VLOOKUP(1,A1:A3,1),7)", "function 'VLOOKUP'"),
        ("=IFERROR(IFERROR(VLOOKUP(1,2),3),7)", "function 'VLOOKUP'"),
        ("=IFERROR(IF(TRUE,1,VLOOKUP(1,2)),7)", "function 'VLOOKUP'"),
        ("=IFERROR(5,VLOOKUP(1,2))", "function 'VLOOKUP'"),
        ("=IFERROR(C2,7)", "function 'VLOOKUP'"),
        ("=IFERROR(SUM(C1:C2),7)", "function 'VLOOKUP'"),
        ("=IFERROR(SUM(A:A),7)", "unknown identifier 'A'"),
        ("=IFERROR(NAMED,7)", "unknown identifier 'NAMED'"),
        ("=IFERROR(A1:A3,7)", "IFERROR argument must be scalar"),
        ("=IFERROR(ABS(A1:A3),7)", "expected scalar argument"),
        ("=IFERROR(SUMIF(A1:A3,A2),7)", "#DIV/0!"),
        // Circular.
        ("=IFERROR(J10,7)", "circular reference at S!J10"),
        ("=IFERROR(SUM(J9:J10),7)", "circular reference at S!J10"),
        // Malformed.
        ("=IFERROR(SUM(A2,5)", "malformed arguments in IFERROR()"),
        ("=IFERROR(SUM(A2 5),7)", "malformed arguments in SUM()"),
        ("=IFERROR(ABS(1,2),7)", "ABS expects 1 argument"),
        // Excel gives a number.
        ("=IFERROR(ROUND(5,400),7)", "ROUND is out of range"),
        ("=IFERROR(B3*2,7)", "cannot convert text '1,000'"),
        (
            "=IFERROR(COUNT(IFERROR(B3,1)),7)",
            "cannot convert text '1,000'",
        ),
        // Not wrapped, the error itself is reported.
        ("=SUM(A1:A3)", "#DIV/0!: division by zero"),
        ("=C1", "#N/A"),
        ("=Missing!A1", "#REF!: no sheet named 'Missing'"),
        (
            "=SUMIF(Missing!A1:A3,10)",
            "#REF!: no sheet named 'Missing'",
        ),
    ];
    for (formula, needle) in cases {
        let err = eval_among_cells(formula).expect_err(formula);
        assert!(err.contains(needle), "{formula}: got '{err}'");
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
    let mut ev = WorkbookEvaluator::new(&grid, ["S"]);
    assert!((ev.eval_numeric(&coord("S", 0, 2)).expect("range err") - 99.0).abs() < 1e-9);
    assert!(
        ev.eval_numeric(&coord("S", 1, 2))
            .expect_err("later arg policy")
            .contains("disallowed external or volatile function 'WEBSERVICE'")
    );
    assert!(
        ev.eval_numeric(&coord("S", 2, 2))
            .expect_err("missing paren")
            .contains("malformed arguments in IFERROR()")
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
    let mut range_ev = WorkbookEvaluator::new(&range_grid, ["S"]);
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
    let mut order_ev = WorkbookEvaluator::new(&order_grid, ["S"]);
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
        ("=7-2", 5.0),
        ("=MAX(3, 8)", 8.0),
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

    let mut ev = WorkbookEvaluator::new(&grid, ["S", "Sheet2", "Bob's Sheet"]);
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
    let too_long = format!("={}", "9".repeat(400));
    assert!(
        eval_one(&too_long)
            .expect_err("literal beyond the range of f64")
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
        ("=A1]", "external workbook references"),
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
        ("=IFERROR(1, 2", "malformed arguments in IFERROR()"),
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
    let mut ev = WorkbookEvaluator::new(&grid, ["S"]);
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
