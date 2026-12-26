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
        ("=SUM(FOO:BAR)", "FOO:BAR is not a worksheet range"),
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
        WorkbookEvaluator::new(&grid).eval_numeric(&coord("S", 9, 9))
    };
    for (formula, needle) in [
        ("=IFERROR(J10,7)", "circular reference at S!J10"),
        ("=IFERROR(SUM(J9:J10),7)", "circular reference at S!J10"),
        ("=IFERROR(B1,7)", "circular reference at S!B1"),
        ("=IFERROR(NAMED,7)", "unknown identifier 'NAMED'"),
        ("=IFERROR(ABS(A1:A2),7)", "#DIV/0!"),
        ("=IFERROR(ROUND(1,A1:A2),7)", "#DIV/0!"),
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
        ("='GST/BAS'!A1", Err("sheet 'GST/BAS' is missing or empty")),
        ("=SUM('GST/BAS'!A1:A2)", Err("sheet 'GST/BAS' is missing")),
        ("=IFERROR(Missing!A1,0)", Err("sheet 'Missing' is missing")),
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
    let mut ev = WorkbookEvaluator::new(&grid);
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
    let mut ev = WorkbookEvaluator::new(&grid);
    for (row, (formula, expected)) in formulas.into_iter().enumerate() {
        let value = ev.eval_numeric(&coord("S", row, 3)).expect(formula);
        assert!((value - expected).abs() < 1e-9, "{formula}: {value}");
    }
}

#[test]
fn ledger_checks_and_text_numbers_match_excel() {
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
        ("=MIN(D1,5)", 0.0),
        ("=IF(D1=\"\",1,2)", 2.0),
        ("=COUNT(IFERROR(Z1,1))", 1.0),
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
    // Excel gives most of these a value this evaluator can't work out, so IFERROR must not
    // turn them into a verified 0. It doesn't accept the rest.
    let refused = [
        "=IFERROR(B5+0,0)",
        "=IFERROR(\"1,00\"+0,0)",
        "=IFERROR(COUNT(D1:D3),0)",
        "=IFERROR(COUNT(1,\"abc\"),9)",
        "=IFERROR(SUMIF(D1:D3,\">1\"),0)",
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
    let formulas = matches_excel.iter().map(|(formula, _)| *formula);
    for (row, formula) in formulas.chain(refused).enumerate() {
        grid.insert(coord("S", row, 5), GridCell::Formula(formula.to_owned()));
    }
    let mut ev = WorkbookEvaluator::new(&grid);
    for (row, (formula, expected)) in matches_excel.into_iter().enumerate() {
        let value = ev.eval_numeric(&coord("S", row, 5)).expect(formula);
        assert!(
            (value - expected).abs() < expected.abs() * 1e-12 + 1e-20,
            "{formula}: {value}"
        );
    }
    for (row, formula) in refused.into_iter().enumerate() {
        let result = ev.eval_numeric(&coord("S", matches_excel.len() + row, 5));
        assert!(result.is_err(), "{formula}: {result:?}");
    }
}
