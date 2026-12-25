// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use super::parse_args;
use super::read_tracked_text;
use super::read_workflow_value;
use super::replace_whole_version;
use super::skill_commits_in_text;
use super::tracked_files;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use tempfile::tempdir;

const COMMIT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const SHA: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

fn invalid_os_string() -> OsString {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        OsString::from_wide(&[0xD800])
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::ffi::OsStringExt;
        OsString::from_vec(vec![0xff])
    }
}

fn base_args() -> Vec<OsString> {
    vec![
        OsString::from("--calculators"),
        OsString::from("2.3.7"),
        OsString::from("--calculators-commit"),
        OsString::from(COMMIT),
        OsString::from("--linux-sha256"),
        OsString::from(SHA),
    ]
}

fn parse_err(args: Vec<OsString>) -> String {
    match parse_args(args.into_iter()) {
        Ok(_) => panic!("expected parse_args error"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn parse_args_defaults_root_and_refuses_bad_flags() {
    let ok = parse_args(base_args().into_iter()).expect("valid args");
    assert_eq!(ok.calculators, "2.3.7");

    let mut non_utf8_flag = vec![invalid_os_string()];
    non_utf8_flag.extend(base_args());
    assert!(!parse_err(non_utf8_flag).is_empty());

    let non_utf8_value = vec![
        OsString::from("--calculators"),
        invalid_os_string(),
        OsString::from("--calculators-commit"),
        OsString::from(COMMIT),
        OsString::from("--linux-sha256"),
        OsString::from(SHA),
    ];
    assert!(parse_err(non_utf8_value).contains("valid UTF-8"));

    let mut dup_flag = base_args();
    dup_flag.extend([OsString::from("--calculators"), OsString::from("2.3.8")]);
    assert!(parse_err(dup_flag).contains("more than once"));

    let mut dup_root = vec![
        OsString::from("--root"),
        OsString::from("a"),
        OsString::from("--root"),
        OsString::from("b"),
    ];
    dup_root.extend(base_args());
    assert!(parse_err(dup_root).contains("more than once"));

    let dash_root = vec![OsString::from("--root"), OsString::from("-bad")];
    assert!(parse_err(dash_root).contains("requires a path"));

    let missing_value = vec![OsString::from("--calculators")];
    assert!(parse_err(missing_value).contains("requires a value"));

    let mut unknown = base_args();
    unknown.push(OsString::from("--unknown"));
    assert!(!parse_err(unknown).is_empty());

    assert!(!parse_err(Vec::new()).is_empty());
    assert!(!parse_err(base_args()[..2].to_vec()).is_empty());
    assert!(!parse_err(base_args()[..4].to_vec()).is_empty());
}

#[test]
fn tracked_files_and_read_tracked_text_handle_missing_and_non_files() {
    let dir = tempdir().expect("tempdir");
    assert!(
        tracked_files(dir.path())
            .expect_err("non-git dir")
            .to_string()
            .contains("git ls-files -z failed")
    );
    assert!(
        read_tracked_text(dir.path(), "missing.md")
            .expect("missing read")
            .is_none()
    );
    fs::create_dir(dir.path().join("subdir")).expect("mkdir");
    assert!(
        read_tracked_text(dir.path(), "subdir")
            .expect("dir read")
            .is_none()
    );
}

#[test]
fn replace_whole_version_guards_four_part_versions_and_keeps_prose_period() {
    let input = "2.3.6 v2.3.6 2.3.6. 2.3.6. Next 12.3.6 2.3.60 1.2.3.6 2.3.6.1";
    assert_eq!(
        replace_whole_version(input, "2.3.6", "2.3.7"),
        "2.3.7 v2.3.7 2.3.7. 2.3.7. Next 12.3.6 2.3.60 1.2.3.6 2.3.6.1"
    );
}

#[test]
fn skill_commits_enforces_suffix_boundary_and_lower_case_hex() {
    let mut commits = BTreeSet::new();
    let text = format!(
        "https://example.invalid/australian-accounting/tree/main/packages/australian-tax-calculators \
         https://example.invalid/australian-accounting/tree/{COMMIT}/packages/australian-tax-calculators-extra \
         https://example.invalid/australian-accounting/tree/{COMMIT}/packages/australian-tax-calculators"
    );
    skill_commits_in_text(&text, &mut commits).expect("valid links");
    assert_eq!(commits.len(), 1);
    assert!(commits.contains(COMMIT));

    let upper = COMMIT.to_ascii_uppercase();
    let bad = format!(
        "https://example.invalid/australian-accounting/tree/{upper}/packages/australian-tax-calculators"
    );
    let mut bad_commits = BTreeSet::new();
    assert!(
        skill_commits_in_text(&bad, &mut bad_commits)
            .expect_err("uppercase commit")
            .to_string()
            .contains("lower-case hex")
    );
}

#[test]
fn read_workflow_value_accepts_unquoted_entry() {
    let value = read_workflow_value("CALCULATORS_VERSION: 2.3.6\n", "CALCULATORS_VERSION")
        .expect("unquoted value");
    assert_eq!(value, "2.3.6");
}
