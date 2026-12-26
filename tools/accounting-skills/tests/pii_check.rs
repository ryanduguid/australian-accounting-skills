// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Integration and unit checks for `accounting-skills pii-check`.
//! Every synthetic digit sequence is assembled at run time so no tracked file
//! holds a literal client identifier beside its label.

use accounting_skills::pii_check::Finding;
use accounting_skills::pii_check::scan_text;
use accounting_skills::pii_check::valid_abn;
use accounting_skills::pii_check::valid_medicare;
use accounting_skills::pii_check::valid_tfn;
use std::fs;
use std::process::Command;
use tempfile::tempdir;

struct Run {
    code: Option<i32>,
    stdout: Vec<String>,
    stderr: String,
}

fn command(args: &[&str]) -> Run {
    let output = Command::new(env!("CARGO_BIN_EXE_accounting-skills"))
        .arg("pii-check")
        .args(args)
        .output()
        .expect("run accounting-skills pii-check");
    Run {
        code: output.status.code(),
        stdout: String::from_utf8(output.stdout)
            .expect("utf8 stdout")
            .lines()
            .map(str::to_owned)
            .collect(),
        stderr: String::from_utf8(output.stderr).expect("utf8 stderr"),
    }
}

fn run_text(content: &str) -> Run {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("sample.txt");
    fs::write(&path, content).expect("write sample");
    command(&[path.to_str().expect("utf8 path")])
}

#[test]
fn checksum_helpers_verify_valid_invalid_and_out_of_range_digits() {
    assert!(valid_tfn(&[1, 2, 3, 4, 5, 6, 7, 8, 2]));
    assert!(!valid_tfn(&[1, 2, 3, 4, 5, 6, 7, 8, 9]));
    assert!(!valid_tfn(&[1, 2, 3, 4, 5, 6, 7, 4]));
    assert!(!valid_tfn(&[0, 0, 0, 0, 0, 0, 0, 0, 0]));
    assert!(!valid_tfn(&[11, 0, 0, 0, 0, 0, 0, 0, 0]));

    assert!(valid_abn(&[5, 1, 8, 2, 4, 7, 5, 3, 5, 5, 6]));
    assert!(!valid_abn(&[5, 1, 8, 2, 4, 7, 5, 3, 5, 5, 7]));
    assert!(!valid_abn(&[0, 1, 8, 2, 4, 7, 5, 3, 5, 5, 6]));
    assert!(!valid_abn(&[90, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
    assert!(!valid_abn(&[5, 1, 8, 2]));

    assert!(valid_medicare(&[2, 1, 2, 3, 4, 5, 6, 7, 0, 1]));
    assert!(valid_medicare(&[2, 1, 2, 3, 4, 5, 6, 7, 0, 1, 1]));
    assert!(!valid_medicare(&[2, 1, 2, 3, 4, 5, 6, 7, 9, 1]));
    assert!(!valid_medicare(&[1, 1, 2, 3, 4, 5, 6, 7, 0, 1]));
    assert!(!valid_medicare(&[2, 10, 2, 3, 4, 5, 6, 7, 0, 1]));
    assert!(!valid_medicare(&[2, 1, 2, 3]));
}

#[test]
fn clean_workpaper_and_word_boundaries_pass_with_exit_0() {
    let d9 = ["123", "456", "782"].join(" ");
    let d11 = ["51", "824", "753", "556"].join(" ");
    let d6 = ["062", "000"].join("-");
    let d10 = ["2123", "45670", "1"].join(" ");
    let text = format!(
        "Invoice total: $1,100.00\nRef: {d9}\nCode: {d11}\nBatch: {d6}\nItem: {d10}\nNote: client TFN was not provided.\nShort TFN: 1234\nWord prefix tfnbundle: {d9}\nEnd label TFN\n"
    );
    let run = run_text(&text);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert_eq!(
        run.stdout,
        ["PASS 9 lines scanned; 0 client-identifier findings"]
    );
    assert!(run.stderr.is_empty());
}

fn expected_labelled_findings() -> [&'static str; 9] {
    [
        "FINDING line 1: labelled-tfn-valid (9 digits)",
        "FINDING line 2: labelled-tfn-invalid (9 digits)",
        "FINDING line 3: labelled-tfn-8digit (8 digits)",
        "FINDING line 4: labelled-abn-valid (11 digits)",
        "FINDING line 5: labelled-abn-invalid (11 digits)",
        "FINDING line 6: labelled-bsb (6 digits)",
        "FINDING line 7: labelled-bank-account (8 digits)",
        "FINDING line 8: labelled-medicare-valid (10 digits)",
        "FINDING line 9: labelled-medicare-invalid (10 digits)",
    ]
}

fn assert_no_raw_digits(run: &Run, values: &[&str]) {
    let joined = format!("{}\n{}", run.stdout.join("\n"), run.stderr);
    for value in values {
        assert!(!joined.contains(value), "raw digits leaked");
        let stripped = value.replace(['-', ' '], "");
        assert!(!joined.contains(&stripped), "stripped digits leaked");
    }
    for tail in ["782", "556", "062", "6701"] {
        assert!(!joined.contains(tail), "trailing digits leaked");
    }
}

#[test]
fn labelled_identifiers_exit_2_and_echo_zero_raw_digits() {
    let tfn_valid = ["123", "456", "782"].join("-");
    let tfn_bad = ["123", "456", "789"].join(" ");
    let abn_valid = ["51", "824", "753", "556"].join(" ");
    let abn_bad = ["51", "824", "753", "557"].join(" ");
    let bsb = ["062", "000"].join("-");
    let acct = ["1234", "5678"].join("");
    let med_valid = ["2123", "45670", "1"].join(" ");
    let med_bad = ["2123", "45679", "1"].join(" ");
    let lines = [
        format!("client_{}: {tfn_valid} (confirmed)", "tfn"),
        format!("Tax File {}: {tfn_bad}", "Number"),
        format!("Legacy {}: {acct}.", "TFN"),
        format!("Entity {}: {abn_valid}", "ABN"),
        format!("A.B.N. {abn_bad}"),
        format!("Pay {}: {bsb} (bank)", "BSB"),
        format!("Account {}: {acct}", "Number"),
        format!("{} card: {med_valid}", "Medicare"),
        format!("{}: {med_bad}", "Medicare"),
    ];
    let run = run_text(&lines.join("\n"));
    assert_eq!(run.code, Some(2), "{}", run.stderr);
    assert_eq!(run.stdout, expected_labelled_findings());
    assert_no_raw_digits(
        &run,
        &[&tfn_valid, &tfn_bad, &abn_valid, &bsb, &acct, &med_valid],
    );
}

#[test]
fn adjacent_blank_labels_and_unicode_punctuation_scan_accurately() {
    let tfn_valid = ["123", "456", "782"].join("\u{2013}");
    let abn_valid = ["51", "824", "753", "556"].join("\u{00A0}");
    let text = format!(
        "Bank {}: N/A, {}: {tfn_valid}\n{} card: N/A, {}: {abn_valid}\nTax file {} ({}): {tfn_valid}\n",
        "account", "TFN", "Medicare", "ABN", "number", "TFN"
    );
    let findings = scan_text(&text);
    let expected = vec![
        Finding {
            line: 1,
            kind: "labelled-tfn-valid",
            masked: "9 digits".to_string(),
        },
        Finding {
            line: 2,
            kind: "labelled-abn-valid",
            masked: "11 digits".to_string(),
        },
        Finding {
            line: 3,
            kind: "labelled-tfn-valid",
            masked: "9 digits".to_string(),
        },
    ];
    assert_eq!(findings, expected);
    assert!(format!("{:?}", findings[0].clone()).contains("labelled-tfn-valid"));
}

#[test]
fn missing_extra_or_nonexistent_file_exits_1() {
    let missing = command(&[]);
    assert_eq!(missing.code, Some(1));
    assert!(
        missing
            .stderr
            .contains("usage: accounting-skills pii-check FILE")
    );

    let extra = command(&["a.txt", "b.txt"]);
    assert_eq!(extra.code, Some(1));
    assert!(
        extra
            .stderr
            .contains("usage: accounting-skills pii-check FILE")
    );

    let dir = tempdir().expect("tempdir");
    let absent = dir.path().join("does-not-exist.txt");
    let io_err = command(&[absent.to_str().expect("utf8 path")]);
    assert_eq!(io_err.code, Some(1));
    assert!(io_err.stderr.starts_with("FAIL "));
}

#[test]
fn an_identifier_followed_by_another_number_is_still_found() {
    // Fabricated identifiers. Each line passed the screen before the trailing number was allowed for.
    for (line, kind, masked) in [
        (
            "TFN 123 456 782 30 June 2026",
            "labelled-tfn-valid",
            "9 digits",
        ),
        ("TFN 123456782 2026", "labelled-tfn-valid", "9 digits"),
        (
            "TFN 123 456 789 2026-27",
            "labelled-tfn-invalid",
            "9 digits",
        ),
        (
            "ABN 51 824 753 556 2026-27",
            "labelled-abn-valid",
            "11 digits",
        ),
        ("BSB 062-000 12345678", "labelled-bsb", "6 digits"),
        (
            "Account number 12345678 062000 5",
            "labelled-bank-account",
            "8 digits",
        ),
        (
            "Medicare 2123 45670 1 07/2027",
            "labelled-medicare-valid",
            "10 digits",
        ),
    ] {
        let findings = scan_text(line);
        assert_eq!(findings.len(), 1, "{line}");
        assert_eq!(
            (findings[0].kind, findings[0].masked.as_str()),
            (kind, masked),
            "{line}"
        );
    }
    // A longer unbroken number is not an identifier, and the scan goes on after a match.
    assert!(scan_text("TFN reference 1234567822026").is_empty());
    let both = scan_text("TFN 123 456 782 2026 ABN 51 824 753 556 2026");
    assert_eq!(
        both.iter().map(|finding| finding.kind).collect::<Vec<_>>(),
        ["labelled-tfn-valid", "labelled-abn-valid"]
    );
}

#[test]
fn medicare_levy_years_are_not_a_card_number() {
    for text in [
        "Medicare levy 2025-26 2026-27",
        "Medicare levy surcharge 2024-25 2025-26",
        "medicare_levy 2123 45670 1",
    ] {
        assert!(scan_text(text).is_empty(), "{text}");
    }
    assert_eq!(scan_text("Medicare 2123 45670 1 2026-27").len(), 1);
}
