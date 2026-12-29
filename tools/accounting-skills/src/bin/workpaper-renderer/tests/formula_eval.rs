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
        (coord("S", 0, 7), GridCell::Number(1.0)),
        (coord("S", 1, 7), GridCell::Number(2.0)),
        (coord("S", 2, 7), GridCell::Number(4.0)),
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
        ("=IFERROR(SUMIF(A1:A2,\">5\",A2:A3),7)", 7.0),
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
        ("=SUMIF(A1:A3,\">5\")", 30.0),
        // An error is not equal to 10, so its row counts.
        ("=SUMIF(A1:A3,\"<>10\",H1:H3)", 6.0),
        ("=SUMIF(A1:A3,\"<>x\",H1:H3)", 7.0),
        ("=COUNT(1,\"abc\")", 1.0),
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
        ("=SUM(IF(TRUE,D2),0.1,0.2,-0.3)", 0.0),
        ("=IFERROR(B3*2,7)", 2000.0),
        ("=COUNT(IFERROR(B3,1))", 1.0),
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
    for formula in ["=SUM(B2)", "=-B2", "=0*-1", "=ROUND(-0.4,0)"] {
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
        ("=IFERROR(SUM(A:A),7)", "A:A is not a worksheet range"),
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
        (
            "=IFERROR(COUNT(\"30/06/2026\"),7)",
            "cannot convert text '30/06/2026'",
        ),
        // Not wrapped, the error itself is reported.
        ("=SUM(A1:A3)", "#DIV/0!: division by zero"),
        ("=C1", "#N/A"),
        ("=SUMIF(A1:A2,\">5\",A2:A3)", "#DIV/0!"),
        // The renderer never saves a sheet under this name.
        (
            "=IFERROR('GST/BAS'!A1,7)",
            "#REF!: no sheet named 'GST/BAS'",
        ),
        (
            "=IFERROR(SUM('GST/BAS'!A1:A2),7)",
            "#REF!: no sheet named 'GST/BAS'",
        ),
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
fn sumif_rejects_calculations_in_range_positions_even_if_they_fail() {
    for (formula, position) in [
        ("=IFERROR(SUMIF(1/0,10),7)", "first"),
        ("=IFERROR(SUMIF(A1:A3,10,1/0),7)", "third"),
        ("=IFERROR(SUMIF(Missing!A1:A3,10,1/0),7)", "third"),
    ] {
        let err = eval_among_cells(formula).expect_err(formula);
        assert!(err.contains(&format!("SUMIF {position} argument must be a range")));
    }
}

#[test]
fn round_checks_both_scalar_arguments_before_converting_either() {
    for formula in [
        "=IFERROR(ROUND(1/0,A1:A2),7)",
        "=IFERROR(ROUND(A1:A2,1/0),7)",
    ] {
        let err = eval_among_cells(formula).expect_err(formula);
        assert!(err.contains("expected scalar argument"));
    }
}

#[test]
fn missing_sheets_preserve_range_validation_inside_iferror() {
    for (formula, expected) in [
        ("=IFERROR(ROUND(1,Missing!A1:A2),7)", "expected scalar"),
        ("=IFERROR(ABS(Missing!A1:A2),7)", "expected scalar"),
        ("=IFERROR(IFERROR(1,Missing!A1:A2),7)", "must be scalar"),
        ("=IFERROR(SUMIF(Missing!A1:A3,\"GST*\"),7)", "criterion"),
        ("=IFERROR(SUMIF(Missing!A1:A3,10,A1:A2),7)", "same shape"),
        ("=IFERROR(SUMIF(A1:A3,10,Missing!A1:A2),7)", "same shape"),
    ] {
        let err = eval_among_cells(formula).expect_err(formula);
        assert!(err.contains(expected), "{formula}: {err}");
    }
}

#[test]
fn sumif_refuses_date_criteria_even_when_the_range_contains_only_text() {
    for date in ["30/06/2026", "30 June 2026", "2026-06-30", "10:30", "30-06"] {
        let formula = format!("=IFERROR(SUMIF(B1:B1,\"{date}\",A1:A1),7)");
        let err = eval_among_cells(&formula).expect_err(&formula);
        assert!(err.contains("date"), "{err}");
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
    for (row, f) in [
        "=IFERROR(SUM(A1:A3), 99)",
        "=IFERROR(SUM(A1:A3, B1), 99)",
        "=IFERROR(SUM(A1:A2, 99)",
        "=IFERROR(NOPE(1), 99)",
        "=IFERROR(NOPE(1/0), 99)",
    ]
    .into_iter()
    .enumerate()
    {
        grid.insert(coord("S", row, 2), GridCell::Formula(f.to_owned()));
    }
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
}

#[test]
fn iferror_preserves_later_policy_error_in_same_range() {
    let mut grid = BTreeMap::new();
    grid.insert(coord("S", 0, 0), GridCell::Formula("=1/0".to_owned()));
    grid.insert(
        coord("S", 1, 0),
        GridCell::Formula("=WEBSERVICE(\"https://example.invalid\")".to_owned()),
    );
    grid.insert(
        coord("S", 0, 1),
        GridCell::Formula("=IFERROR(SUM(A1:A2), 99)".to_owned()),
    );
    let mut ev = WorkbookEvaluator::new(&grid, ["S"]);
    assert!(
        ev.eval_numeric(&coord("S", 0, 1))
            .expect_err("later cell policy")
            .contains("disallowed external or volatile function 'WEBSERVICE'")
    );
}

#[test]
fn first_formula_error_wins_and_indirect_unsupported_refuses() {
    let mut grid = BTreeMap::new();
    grid.insert(coord("S", 0, 0), GridCell::Formula("=1/0".to_owned()));
    grid.insert(coord("S", 1, 0), GridCell::Error("#REF!".to_owned()));
    grid.insert(coord("S", 0, 1), GridCell::Error("#REF!".to_owned()));
    grid.insert(coord("S", 1, 1), GridCell::Formula("=1+NOPE(1)".to_owned()));
    for (row, f) in [
        "=SUM(A1:A2)",
        "=SUM(A1, B1)",
        "=IFERROR(SUM(A1:A2, B2), 99)",
        "=IFERROR(1/0, NOPE(1))",
    ]
    .into_iter()
    .enumerate()
    {
        grid.insert(coord("S", row, 2), GridCell::Formula(f.to_owned()));
    }
    let mut ev = WorkbookEvaluator::new(&grid, ["S"]);
    assert!(
        ev.eval_numeric(&coord("S", 0, 2))
            .expect_err("range")
            .contains("#DIV/0!")
    );
    assert!(
        ev.eval_numeric(&coord("S", 1, 2))
            .expect_err("arg")
            .contains("#DIV/0!")
    );
    for row in [2, 3] {
        assert!(
            ev.eval_numeric(&coord("S", row, 2))
                .expect_err("unsupported fn")
                .contains("unsupported function 'NOPE'")
        );
    }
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
}

#[test]
fn non_finite_numeric_literals_refuse_even_under_iferror() {
    let mut grid = BTreeMap::new();
    grid.insert(coord("S", 0, 0), GridCell::Number(f64::INFINITY));
    let mut ev = WorkbookEvaluator::new(&grid, ["S"]);
    assert!(
        ev.eval_numeric(&coord("S", 0, 0))
            .expect_err("non-finite cell value")
            .contains("#NUM!: non-finite result")
    );
    let too_long = format!("={}", "9".repeat(400));
    for f in [
        too_long.clone(),
        format!("=COUNT({},1)", &too_long[1..]),
        format!("=IF({}={},1,2)", &too_long[1..], &too_long[1..]),
        format!("=IFERROR({},7)", &too_long[1..]),
    ] {
        assert!(
            eval_one(&f)
                .expect_err("literal beyond the range of f64")
                .contains("#NUM!: non-finite result"),
            "{f}"
        );
    }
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
        ("=SUM(FOO:BAR)", "FOO:BAR is not a worksheet range"),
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
        eval_one("=IFERROR(1/0 + SUM(A1:B1048576), 99)")
            .expect_err("oversized rhs range")
            .contains("covers more than")
    );
}

#[test]
fn iferror_catches_only_an_error_excel_gives_the_formula() {
    let grid = BTreeMap::from([
        (coord("S", 0, 0), GridCell::Number(10.0)),
        (coord("S", 1, 0), GridCell::Formula("=1/0".to_owned())),
        (coord("S", 0, 1), GridCell::Formula("=B2+1".to_owned())),
        (
            coord("S", 1, 1),
            GridCell::Formula("=IFERROR(B1,3)".to_owned()),
        ),
    ]);
    let eval_at_j10 = |formula: &str| {
        let mut grid = grid.clone();
        grid.insert(coord("S", 9, 9), GridCell::Formula(formula.to_owned()));
        WorkbookEvaluator::new(&grid, ["S"]).eval_numeric(&coord("S", 9, 9))
    };
    for (formula, needle) in [
        ("=IFERROR(J10,7)", "circular reference at S!J10"),
        ("=IFERROR(SUM(J9:J10),7)", "circular reference at S!J10"),
        ("=IFERROR(B1,7)", "circular reference at S!B1"),
        ("=IFERROR(NAMED,7)", "unknown identifier 'NAMED'"),
        ("=IFERROR(ABS(A1:A2),7)", "expected scalar argument"),
        ("=IFERROR(ROUND(1,A1:A2),7)", "expected scalar argument"),
    ] {
        let err = eval_at_j10(formula).expect_err(formula);
        assert!(err.contains(needle), "{formula}: got '{err}'");
    }
    for (formula, expected) in [
        // A blank fallback is 0, so it counts towards the average.
        ("=AVERAGE(6,IFERROR(A2,C1))", 3.0),
        ("=IFERROR(AVERAGE(A1:A2),7)", 7.0),
        ("=IFERROR(ABS(A2),7)", 7.0),
    ] {
        let actual = eval_at_j10(formula).expect(formula);
        assert!((actual - expected).abs() < 1e-9, "{formula}: got {actual}");
    }
}

#[test]
fn a_reference_that_is_not_in_the_workbook_is_an_error_not_a_blank_cell() {
    let mut grid = BTreeMap::new();
    grid.insert(coord("GST-BAS", 0, 0), GridCell::Number(100.0));
    let formulas = [
        // Excel matches a sheet name without regard to case.
        ("='gst-bas'!A1", Ok(100.0)),
        ("=SUM('Gst-Bas'!A1:A2)", Ok(100.0)),
        ("=SUM('GST-BAS'!B1:B2)", Ok(0.0)),
        // The renderer saves a sheet called GST/BAS as GST-BAS.
        ("='GST/BAS'!A1", Err("no sheet named 'GST/BAS'")),
        ("=SUM('GST/BAS'!A1:A2)", Err("no sheet named 'GST/BAS'")),
        ("=TOTAL1+1", Err("unknown identifier 'TOTAL1'")),
        (
            "=SUM(A1:A1048577)",
            Err("A1:A1048577 is not a worksheet range"),
        ),
    ];
    for (row, (formula, _)) in formulas.iter().enumerate() {
        grid.insert(
            coord("Checks", row, 0),
            GridCell::Formula((*formula).to_owned()),
        );
    }
    let mut ev = WorkbookEvaluator::new(&grid, ["Checks", "GST-BAS"]);
    for (row, (formula, expected)) in formulas.into_iter().enumerate() {
        match (ev.eval_numeric(&coord("Checks", row, 0)), expected) {
            (Ok(value), Ok(expected)) => {
                assert!((value - expected).abs() < 1e-9, "{formula}: {value}");
                assert!(value.is_sign_positive(), "{formula} gave -0.0");
            }
            (Err(error), Err(expected)) => assert!(error.contains(expected), "{formula}: {error}"),
            (found, _) => panic!("{formula}: {found:?}"),
        }
    }
}

#[test]
fn if_works_out_only_the_branch_it_takes() {
    // Each value was read from Excel, where B1 is blank.
    for (formula, expected) in [
        ("=IF(B1=0,0,1/B1)", 0.0),
        ("=IF(B1<>0,1/B1,7)", 7.0),
        ("=IF(B1=\"\",3,4)", 3.0),
        ("=IF(B1=0,5)", 5.0),
    ] {
        assert!(
            (eval_one(formula).expect(formula) - expected).abs() < 1e-9,
            "{formula}"
        );
    }
    for (formula, expected) in [
        ("=IF(B1=0,1/B1,0)", "#DIV/0!"),
        ("=IF(1/B1,1,2)", "#DIV/0!"),
        ("=IF(\"yes\",1,2)", "cannot treat text 'yes' as boolean"),
        ("=IF(B1=0,0,NOPE(1))", "unsupported function 'NOPE'"),
    ] {
        let error = eval_one(formula).expect_err(formula);
        assert!(error.contains(expected), "{formula}: {error}");
    }
}

#[test]
fn aggregates_skip_text_and_booleans_in_a_single_cell() {
    let mut grid = BTreeMap::new();
    grid.insert(coord("S", 0, 0), GridCell::Number(100.0));
    grid.insert(coord("S", 1, 0), GridCell::Text("200".to_owned()));
    grid.insert(coord("S", 2, 0), GridCell::Bool(true));
    // Each value was read from Excel.
    let formulas = [
        ("=SUM(A2)", 0.0),
        ("=SUM(A1,A2,A3)", 100.0),
        ("=SUM(S!A1,S!A2)", 100.0),
        ("=MAX(A2)", 0.0),
        ("=MIN(A3)", 0.0),
        ("=COUNT(A1,A2,A3)", 1.0),
        ("=AVERAGE(A1,A2)", 100.0),
        ("=SUM(TRUE,\"5\",A2+1)", 207.0),
    ];
    for (row, (formula, _)) in formulas.iter().enumerate() {
        grid.insert(coord("S", row, 3), GridCell::Formula((*formula).to_owned()));
    }
    let mut ev = WorkbookEvaluator::new(&grid, ["S"]);
    for (row, (formula, expected)) in formulas.into_iter().enumerate() {
        let value = ev.eval_numeric(&coord("S", row, 3)).expect(formula);
        assert!((value - expected).abs() < 1e-9, "{formula}: {value}");
    }
}

fn ledger_fixture_grid() -> BTreeMap<CellCoord, GridCell> {
    let mut grid = BTreeMap::new();
    let amounts = [4330.12, -24691.71, 16240.39, -41898.89, -37847.21, 83867.3];
    for (row, amount) in amounts.into_iter().enumerate() {
        grid.insert(coord("S", row, 0), GridCell::Number(amount));
    }
    let texts = [
        "1,000",
        "$5",
        "50%",
        "(5)",
        "30/06/2026",
        "GST ",
        "Café",
        "6-1000",
        "$1,234.50",
    ];
    for (row, text) in texts.into_iter().enumerate() {
        grid.insert(coord("S", row, 1), GridCell::Text(text.to_owned()));
        // 1, 2, 4 and so on, so that a total shows which rows matched.
        grid.insert(coord("S", row, 2), GridCell::Number(f64::from(1 << row)));
    }
    grid.insert(coord("S", 0, 3), GridCell::Formula("=Z1".to_owned()));
    grid.insert(coord("S", 1, 3), GridCell::Number(50.0));
    grid.insert(coord("S", 2, 3), GridCell::Formula("=1/0".to_owned()));
    grid
}

#[test]
fn ledger_checks_and_text_numbers_match_excel() {
    let mut grid = ledger_fixture_grid();
    // Each value was read from Excel.
    let matches_excel = [
        ("=IF(SUM(A1:A6)=0,1,2)", 1.0),
        ("=SUM(A1:A6)", 0.0),
        ("=AVERAGE(A1:A6)", 0.0),
        ("=A1+A2+A3+A4+A5+A6", 0.0),
        ("=SUM(0.1,0.2,-0.3)", 0.0),
        ("=0.1+0.2-0.3", 0.0),
        ("=(0.1+0.2-0.3)", 5.551115123125783e-17),
        ("=IF(0.1+0.2-0.3=0,1,2)", 2.0),
        ("=IF(0=0.1+0.2-0.3,1,2)", 2.0),
        ("=SUM(0.1,0.2,-0.2999)*10000", 1.0),
        ("=AVERAGE(D1,D2)", 25.0),
        ("=COUNT(D1)", 1.0),
        ("=IFERROR(COUNT(D1:D3),0)", 2.0),
        ("=IFERROR(SUMIF(D1:D3,\">1\"),0)", 50.0),
        ("=MIN(D1,5)", 0.0),
        ("=IF(D1=\"\",1,2)", 2.0),
        ("=COUNT(IFERROR(Z1,1))", 1.0),
    ];
    assert_excel_cases(&mut grid, &matches_excel);
}

#[test]
fn text_numbers_and_sumif_labels_match_excel() {
    let mut grid = ledger_fixture_grid();
    let matches_excel = [
        ("=B1+0", 1000.0),
        ("=B2+0", 5.0),
        ("=B3+0", 0.5),
        ("=B4+0", -5.0),
        ("=B9+0", 1234.5),
        ("=\"-$5\"+0", -5.0),
        ("=\"+5\"+0", 5.0),
        ("=SUMIF(B1:B9,1000,C1:C9)", 1.0),
        ("=SUMIF(B1:B9,\"$1000\",C1:C9)", 1.0),
        ("=SUMIF(B1:B9,\"<>1,000\",C1:C9)", 511.0),
        ("=SUMIF(B1:B9,\"café\",C1:C9)", 64.0),
        ("=SUMIF(B1:B9,\"6-1000\",C1:C9)", 128.0),
        ("=SUMIF(B1:B9,\"GST\",C1:C9)", 0.0),
        ("=IF(\"TRUE\",1,2)", 1.0),
        ("=IF(\"false\",1,2)", 2.0),
        ("=IF(+B8=\"6-1000\",1,2)", 1.0),
        ("=IF(\"a 1\"<\"a1\",1,2)", 1.0),
        ("=IFERROR(B6+0,7)", 7.0),
    ];
    assert_excel_cases(&mut grid, &matches_excel);
}

fn assert_excel_cases(grid: &mut BTreeMap<CellCoord, GridCell>, cases: &[(&str, f64)]) {
    for (row, (formula, _)) in cases.iter().enumerate() {
        grid.insert(coord("S", row, 5), GridCell::Formula((*formula).to_owned()));
    }
    let mut ev = WorkbookEvaluator::new(grid, ["S"]);
    for (row, (formula, expected)) in cases.iter().enumerate() {
        let value = ev.eval_numeric(&coord("S", row, 5)).expect(formula);
        assert!(
            (value - expected).abs() < expected.abs() * 1e-12 + 1e-20,
            "{formula}: {value}"
        );
    }
}

#[test]
fn ledger_checks_refuse_unsupported_and_ambiguous_formulas() {
    let mut grid = ledger_fixture_grid();
    // Excel gives most of these a value this evaluator can't work out, so IFERROR must not
    // turn them into a verified 0. It doesn't accept the rest.
    let refused = [
        "=IFERROR(B5+0,0)",
        "=IFERROR(\"1,00\"+0,0)",
        "=IFERROR(SUMIF(A1:A3,10,C1),0)",
        "=IFERROR(SUMIF(A1:A2,10,B2:C2),0)",
        "=IFERROR(ABS(),0)",
        "=IFERROR(IF(1),0)",
        "=IFERROR(ROUND(1),0)",
        "=IFERROR(SUMIF(A1:A2),0)",
        "=IFERROR(SUM(),0)",
        "=IFERROR(ABS(A1:A2),0)",
        "=IFERROR(IF(A1:A2,1,2),0)",
        "=SUMIF(C1:C9,\"30/06/2026\")",
        "=SUMIF(C1:C9,\"30 June 2026\")",
        "=IF(\"A-10\"<\"A1\",1,2)",
        "=IF(\"é\">\"f\",1,2)",
        "=S!A1$",
    ];
    for (row, formula) in refused.into_iter().enumerate() {
        grid.insert(coord("S", row, 5), GridCell::Formula(formula.to_owned()));
    }
    let mut ev = WorkbookEvaluator::new(&grid, ["S"]);
    for (row, formula) in refused.into_iter().enumerate() {
        let result = ev.eval_numeric(&coord("S", row, 5));
        assert!(result.is_err(), "{formula}: {result:?}");
    }
}
