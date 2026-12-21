// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Integration and unit checks for `accounting-skills pii-check`.
//! Every synthetic digit sequence is assembled at run time so no tracked file
//! holds a literal client identifier beside its label.

use accounting_skills::pii_check::{valid_abn, valid_medicare, valid_tfn};
use std::{fs, process::Command};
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
fn checksum_helpers_verify_valid_and_invalid_australian_identifiers() {
    assert!(valid_tfn(&[1, 2, 3, 4, 5, 6, 7, 8, 2]));
    assert!(!valid_tfn(&[1, 2, 3, 4, 5, 6, 7, 8, 9]));
    assert!(!valid_tfn(&[1, 2, 3, 4, 5, 6, 7, 4]));
    assert!(!valid_tfn(&[0, 0, 0, 0, 0, 0, 0, 0, 0]));
    assert!(!valid_tfn(&[1, 2, 3, 4, 5]));

    assert!(valid_abn(&[5, 1, 8, 2, 4, 7, 5, 3, 5, 5, 6]));
    assert!(!valid_abn(&[5, 1, 8, 2, 4, 7, 5, 3, 5, 5, 7]));
    assert!(!valid_abn(&[0, 1, 8, 2, 4, 7, 5, 3, 5, 5, 6]));
    assert!(!valid_abn(&[5, 1, 8, 2]));

    assert!(valid_medicare(&[2, 1, 2, 3, 4, 5, 6, 7, 0, 1]));
    assert!(valid_medicare(&[2, 1, 2, 3, 4, 5, 6, 7, 0, 1, 1]));
    assert!(!valid_medicare(&[2, 1, 2, 3, 4, 5, 6, 7, 9, 1]));
    assert!(!valid_medicare(&[1, 1, 2, 3, 4, 5, 6, 7, 0, 1]));
    assert!(!valid_medicare(&[2, 1, 2, 3]));
}

#[test]
fn clean_workpaper_and_unlabelled_numbers_pass_with_exit_0() {
    let digits_9 = ["123", "456", "782"].join(" ");
    let digits_11 = ["51", "824", "753", "556"].join(" ");
    let digits_6 = ["062", "000"].join("-");
    let digits_10 = ["2123", "45670", "1"].join(" ");
    let text = format!(
        "Invoice total: $1,100.00\nRef: {digits_9}\nCode: {digits_11}\nBatch: {digits_6}\nItem: {digits_10}\nNote: client TFN was not provided in this folder.\nShort TFN: 1234\n"
    );
    let run = run_text(&text);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert_eq!(
        run.stdout,
        ["PASS 7 lines scanned; 0 client-identifier findings"]
    );
    assert!(run.stderr.is_empty());
}

#[test]
fn labelled_identifiers_exit_2_and_never_echo_raw_digits() {
    let tfn_valid = ["123", "456", "782"].join("-");
    let tfn_bad = ["123", "456", "789"].join(" ");
    let tfn_eight = ["1234", "5678"].join("");
    let abn_valid = ["51", "824", "753", "556"].join(" ");
    let abn_bad = ["51", "824", "753", "557"].join(" ");
    let bsb = ["062", "000"].join("-");
    let acct = ["1234", "5678"].join("");
    let med_valid = ["2123", "45670", "1"].join(" ");
    let med_bad = ["2123", "45679", "1"].join(" ");

    let lines = [
        format!("client_{}: {tfn_valid}", "tfn"),
        format!("Tax File {}: {tfn_bad}", "Number"),
        format!("Legacy {}: {tfn_eight}", "TFN"),
        format!("Entity {}: {abn_valid}", "ABN"),
        format!("A.B.N. {abn_bad}"),
        format!("Pay {}: {bsb}", "BSB"),
        format!("Account {}: {acct}", "Number"),
        format!("{} card: {med_valid}", "Medicare"),
        format!("{} no.: {med_bad}", "Medicare"),
    ];
    let run = run_text(&lines.join("\n"));
    assert_eq!(run.code, Some(2), "{}", run.stderr);
    assert_eq!(
        run.stdout,
        [
            "FINDING line 1: labelled-tfn-valid (*******82)",
            "FINDING line 2: labelled-tfn-invalid (*******89)",
            "FINDING line 3: labelled-tfn-8digit (******78)",
            "FINDING line 4: labelled-abn-valid (*********56)",
            "FINDING line 5: labelled-abn-invalid (*********57)",
            "FINDING line 6: labelled-bsb (****00)",
            "FINDING line 7: labelled-bank-account (******78)",
            "FINDING line 8: labelled-medicare-valid (********01)",
            "FINDING line 9: labelled-medicare-invalid (********91)",
        ]
    );
    let joined = run.stdout.join("\n");
    for raw in [
        "123456782",
        "123-456-782",
        "51824753556",
        "062-000",
        "12345678",
        "2123456701",
    ] {
        assert!(!joined.contains(raw), "raw digits leaked: {raw}");
    }
}

#[test]
fn missing_or_extra_arguments_exit_1_with_usage() {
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
}
