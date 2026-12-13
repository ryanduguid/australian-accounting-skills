// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use accounting_skills::validation as v;
use serde_json::json;
use std::{collections::BTreeSet, fs};
use tempfile::tempdir;

#[test]
fn card_yaml_preserves_schema_and_refuses_ambiguity() {
    let card = |id: &str, targets: &str| {
        format!("---\nid: {id}\nsynthetic: true\ntarget_skills: {targets}\n---\n# Card\n")
    };
    let (metadata, _) =
        v::parse_front_matter(&card("test-card", "[bas-preparation]"), "test-card.md").unwrap();
    assert_eq!(metadata["synthetic"], true);
    for id in [
        "2026-01-01",
        "0b101",
        "on",
        "&id test-card",
        "!!str test-card",
    ] {
        assert!(v::parse_front_matter(&card(id, "[bas-preparation]"), "test-card.md").is_err());
    }
    let duplicate = card("test-card\nid: other", "[bas-preparation]");
    assert!(
        v::parse_front_matter(&duplicate, "test-card.md")
            .unwrap_err()
            .to_string()
            .contains("duplicate YAML field")
    );
    assert!(v::parse_front_matter(&card("test-card", "[on]"), "test-card.md").is_err());
}

#[test]
fn rendered_private_patterns_remain_visible_and_waivers_are_specific() {
    let oversized = format!("&#{};", "1".repeat(4301));
    assert!(v::normalise_for_sensitive_scan(&oversized).is_err());
    assert!(v::check_sensitive_content(&oversized, &[]).is_err());
    for text in [
        "worker&#64;example.test",
        "B<!-- -->SB 123-456",
        "A**B**N 12 345 678 901",
        "effective 12%.",
        "x\u{301}Bearer abcdefghijklmnop",
    ] {
        assert!(v::check_sensitive_content(text, &[]).is_err(), "{text}");
    }
    // An unbroken run of 12 or more digits, such as a card number, including
    // one that ends a sentence or clause; money amounts still pass.
    for text in [
        "123456789012",
        "4111111111111111",
        "Card 4111111111111111.",
        "4111111111111111, expiring",
        "no.4111111111111111",
        // Dot or comma grouping that is not thousands grouping.
        "4111.1111.1111.1111",
        "12345678,2",
        "4750.00,4111111111111111",
        "-4750.00,12345678,Transfer",
        "4750.00,51824753556",
        "062.000,12345678",
    ] {
        let error = v::check_sensitive_content(text, &[])
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("unlabelled long numeric identifier"),
            "{text}: {error}"
        );
    }
    for text in [
        "$12345678.90",
        "0.123456789012",
        "12,345,678.90",
        "1,234,567",
        "18450.00,4450.00,14000.00,10000.00",
    ] {
        assert!(v::check_sensitive_content(text, &[]).is_ok(), "{text}");
    }
    assert!(
        v::check_sensitive_content("123456789", &["unlabelled long numeric identifier".into()])
            .is_ok()
    );
    assert!(
        v::check_sensitive_content(
            "Bearer abcdefghijklmnop",
            &["unlabelled long numeric identifier".into()]
        )
        .unwrap_err()
        .to_string()
        .contains("bearer credential")
    );
}

#[test]
fn unicode_17_spellings_are_refused_where_python_3_14_or_3_15_refuses_them() {
    // Each refusal is a verdict from the retired Python validator under
    // CPython 3.15.0 (Unicode 17.0) or 3.14.8 (Unicode 16.0), and each pass
    // holds under both. U+A7F1 normalises to `S` in 3.15; U+11DE0 to U+11DE9
    // are digits there.
    let digits: String = ('\u{11DE0}'..='\u{11DE9}').collect();
    let one = '\u{11DE1}';
    for (text, label) in [
        (
            "\u{A7F1}k_abcdef**ghijkl**mnop".to_owned(),
            "API credential",
        ),
        ("\u{A7F1}k_abcdefghijklmnop".to_owned(), "API credential"),
        (format!("BSB {one}"), "BSB or bank account"),
        (format!("TFN {one}"), "labelled Australian identifier"),
        (format!("phone {one}"), "phone number"),
        (
            digits.chars().cycle().take(12).collect(),
            "unlabelled long numeric identifier",
        ),
        (
            digits.chars().take(8).collect(),
            "unlabelled long numeric identifier",
        ),
        (format!("effective {one}%"), "dated/rate rule"),
        // U+10940 is a letter only in Unicode 17.0, so its `\b` exists only
        // in Python 3.15; the remaining cases hold only in Python 3.14.8,
        // where U+10940 and U+A7F1 are not letters, U+A7F1 does not normalise,
        // and Unicode 17.0 combining marks (U+1E6E3, U+1ACF, U+10EFA) are
        // unassigned combining-class-0 barriers that block reordering and
        // composition across them.
        ("sk_abcdefghijk-\u{10940}".to_owned(), "API credential"),
        ("\u{10940}sk_abcdefghijklmnop".to_owned(), "API credential"),
        ("sk_abcdefghijklmnop\u{10940}".to_owned(), "API credential"),
        ("x\u{A7F1}sk_abcdefghijklmnop".to_owned(), "API credential"),
        (
            "sk_abcdefghijka\u{1E6E3}\u{0323}".to_owned(),
            "API credential",
        ),
        (
            "sk_abcdefghijka\u{1ACF}\u{0323}".to_owned(),
            "API credential",
        ),
        (
            "sk_abcdefghijkc\u{10EFA}\u{0327}".to_owned(),
            "API credential",
        ),
        (
            "sk_abcdefghijka&#x1E6E3;&#x0323;".to_owned(),
            "API credential",
        ),
    ] {
        let error = v::check_sensitive_content(&text, &[])
            .unwrap_err()
            .to_string();
        assert!(error.contains(label), "{text:?}: {error}");
    }
    for text in [
        format!("x{one}"),
        format!("sk_abcdef{one}"),
        "sk_abcdef\u{10940}".to_owned(),
        "sk_abcdefghijka\u{0323}\u{1E6E3}".to_owned(),
    ] {
        assert!(v::check_sensitive_content(&text, &[]).is_ok(), "{text:?}");
    }
}

#[test]
fn trial_provenance_does_not_upgrade_preparation_to_a_verdict() {
    let known = BTreeSet::from(["test-card".to_owned()]);
    let mut record = json!({"schema_version":2,"model":"fixture","run_date":"2026-01-31","skills_version":"fixture","runner":"A Person","input_mode":"task-only","status":"prepared","results":{},"provenance":{"test-card":{"input_sha256":"a".repeat(64),"context_sha256":"b".repeat(64),"rubric_sha256":"c".repeat(64)}}});
    let path = "validation/results/2026-01-31-fixture.json";
    assert_eq!(
        v::check_result_file(path, &record.to_string(), &known).unwrap(),
        "prepared"
    );
    record["results"] = json!({"test-card":"pass"});
    assert!(
        v::check_result_file(path, &record.to_string(), &known)
            .unwrap_err()
            .to_string()
            .contains("human-confirmed")
    );
    assert!(
        v::strict_json(r#"{"outer":{"x":1,"x":2}}"#, "fixture")
            .unwrap_err()
            .to_string()
            .contains("duplicate JSON key")
    );
}

#[test]
fn run_date_is_only_the_extended_calendar_form() {
    let known = BTreeSet::from(["test-card".to_owned()]);
    let path = "validation/results/2026-01-31-fixture.json";
    let mut record = json!({"model":"fixture","run_date":"2026-01-31","skills_version":"fixture","runner":"A Person","results":{"test-card":"pass"}});
    assert_eq!(
        v::check_result_file(path, &record.to_string(), &known).unwrap(),
        "legacy"
    );
    for value in ["20260131", "2026-W05-6", "2026W056", "+026-01-31"] {
        record["run_date"] = json!(value);
        assert!(
            v::check_result_file(path, &record.to_string(), &known)
                .unwrap_err()
                .to_string()
                .contains("run_date must be a real date, YYYY-MM-DD"),
            "{value}"
        );
    }
}

#[test]
fn inventory_and_reads_reject_reparse_points_and_invalid_text() {
    let root = tempdir().unwrap();
    let outside = tempdir().unwrap();
    fs::create_dir(root.path().join("validation")).unwrap();
    let raw = root.path().join("validation/raw.bin");
    fs::write(&raw, [255, 254, 0]).unwrap();
    assert!(
        v::inventory_validation_tree(root.path())
            .unwrap()
            .contains("validation/raw.bin")
    );
    assert!(v::read_utf8(&raw).is_err());
    #[cfg(unix)]
    {
        fs::create_dir(root.path().join("validation/cases")).unwrap();
        fs::write(root.path().join("validation/cases/card.md"), "card").unwrap();
        fs::write(root.path().join("validation/cases\\card.md"), [255, 254, 0]).unwrap();
        let inventory = v::inventory_validation_tree(root.path()).unwrap();
        assert!(inventory.contains("validation/cases/card.md"));
        assert!(inventory.contains("validation/cases\\card.md"));
    }
    fs::write(&raw, "hidden\u{200b}value").unwrap();
    assert!(v::read_utf8(&raw).is_err());
    let link = root.path().join("validation").join("escape");
    #[cfg(unix)]
    std::os::unix::fs::symlink(outside.path(), &link).unwrap();
    #[cfg(windows)]
    {
        let setup = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(&link)
            .arg(outside.path())
            .output()
            .unwrap();
        assert!(
            setup.status.success(),
            "junction setup: {:?}, {:?}",
            String::from_utf8_lossy(&setup.stdout),
            String::from_utf8_lossy(&setup.stderr)
        );
    }
    assert!(
        v::inventory_validation_tree(root.path())
            .unwrap_err()
            .to_string()
            .contains("symlink/reparse")
    );
}

#[test]
fn check_ignore_reports_only_the_ignored_paths() {
    let root = tempdir().unwrap();
    let init = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(root.path())
        .status()
        .unwrap();
    assert!(init.success());
    fs::write(root.path().join(".gitignore"), "/b.md\n").unwrap();
    let paths = ["a.md", "b.md", "c.md"].map(String::from);
    assert_eq!(
        v::ignored_paths(&paths, root.path()).unwrap(),
        BTreeSet::from(["b.md".to_owned()])
    );
    assert!(
        v::ignored_paths(&paths[..1], root.path())
            .unwrap()
            .is_empty()
    );
    let broken = tempdir().unwrap();
    fs::write(broken.path().join(".git"), "not a repository\n").unwrap();
    assert!(
        v::ignored_paths(&paths, broken.path())
            .unwrap_err()
            .to_string()
            .starts_with("git check-ignore failed: ")
    );
}

/// The shared figure-card cases.
fn figure_fixtures() -> serde_json::Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/figure_card_fixtures.json"
    );
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn figures_cards_agree_with_the_shared_python_cases() {
    let fixtures = figure_fixtures();
    let skills: BTreeSet<String> = fixtures["skills"]
        .as_array()
        .unwrap()
        .iter()
        .map(|skill| skill.as_str().unwrap().to_owned())
        .collect();
    for case in fixtures["cards"].as_array().unwrap() {
        let mut card = fixtures["base"].clone();
        if let Some(set) = case["set"].as_object() {
            for (key, value) in set {
                card[key] = value.clone();
            }
        }
        if let Some(drop) = case["drop"].as_str() {
            card.as_object_mut().unwrap().remove(drop);
        }
        let text = case["text"].as_str().map_or_else(
            || serde_json::to_string_pretty(&card).unwrap() + "\n",
            str::to_owned,
        );
        let rel = case["rel"]
            .as_str()
            .unwrap_or("validation/figures/fixture-card.json");
        let name = &case["name"];
        match v::check_figure_card(rel, &text, &skills) {
            Ok(fields) => assert_eq!(json!(fields), case["fields"], "{name}"),
            Err(error) => {
                let expected = case["error"]
                    .as_str()
                    .unwrap_or_else(|| panic!("{name}: {error}"));
                assert!(error.to_string().contains(expected), "{name}: {error}");
            }
        }
    }
}

#[test]
fn figure_scores_and_schemas_agree_with_the_shared_python_cases() {
    let fixtures = figure_fixtures();
    for case in fixtures["scores"].as_array().unwrap() {
        let fields: BTreeSet<String> = case["fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(|field| field.as_str().unwrap().to_owned())
            .collect();
        let name = &case["name"];
        match v::score_figures(&fields, &case["verdicts"]) {
            Ok((fields, matched, label_right)) => assert_eq!(
                json!({"fields": fields, "match": matched, "label_right": label_right}),
                case["counts"],
                "{name}"
            ),
            Err(error) => {
                let expected = case["error"]
                    .as_str()
                    .unwrap_or_else(|| panic!("{name}: {error}"));
                assert!(error.to_string().contains(expected), "{name}: {error}");
            }
        }
    }
    for case in fixtures["schemas"].as_array().unwrap() {
        let text = case["text"]
            .as_str()
            .map_or_else(|| case["schema"].to_string(), str::to_owned);
        let result = v::check_figures_schema(&text);
        assert_eq!(result.is_ok(), case["ok"] == true, "{}", case["name"]);
        if let Some(expected) = case["error"].as_str() {
            assert!(
                result.unwrap_err().to_string().contains(expected),
                "{}",
                case["name"]
            );
        }
    }
    let published = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../validation/figures.schema.json"
    );
    v::check_figures_schema(&fs::read_to_string(published).unwrap()).unwrap();
    let (fixed, figures) = v::split_figure_cards(&BTreeSet::from([
        "validation/figures.schema.json".to_owned(),
        "validation/figures/fixture-card.json".to_owned(),
        "validation/figures/Notes.json".to_owned(),
    ]));
    assert_eq!(
        figures,
        BTreeSet::from(["validation/figures/fixture-card.json".to_owned()])
    );
    assert_eq!(fixed.len(), 2);
}

// Ports of the retired tests/test_validation_helpers.py, one test each, with
// the same inputs and refusal text where Rust has the path.

const REPOSITORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

fn refusal<T: std::fmt::Debug>(result: accounting_skills::Result<T>) -> String {
    result.unwrap_err().to_string()
}

#[test]
fn missing_paths_are_refused_without_reading() {
    let root = tempdir().unwrap();
    let missing = root.path().join("missing.md");
    assert!(refusal(v::read_utf8(&missing)).starts_with("cannot read"));
    assert!(refusal(v::is_reparse_point(&missing)).starts_with("cannot inspect"));
    assert!(
        refusal(v::check_expected_path(&missing, root.path()))
            .starts_with("unsafe or missing expected path")
    );
}

#[test]
fn an_expected_path_must_be_a_regular_file_without_links() {
    let root = tempdir().unwrap();
    let directory = root.path().join("folder");
    fs::create_dir(&directory).unwrap();
    assert!(
        refusal(v::check_expected_path(&directory, root.path())).contains("expected regular file")
    );
    let target = root.path().join("real.md");
    fs::write(&target, "x").unwrap();
    // A path through a regular file is refused, not read.
    assert!(
        refusal(v::check_expected_path(&target.join("child"), root.path()))
            .starts_with("unsafe or missing expected path")
    );
    let link = root.path().join("link.md");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, &link).unwrap();
    #[cfg(windows)]
    if std::os::windows::fs::symlink_file(&target, &link).is_err() {
        return; // File links need Developer Mode or elevation on Windows.
    }
    assert!(
        refusal(v::check_expected_path(&link, root.path()))
            .contains("symlink or reparse point is not permitted")
    );
}

#[test]
fn the_validation_tree_must_be_an_inspectable_directory_of_files() {
    let root = tempdir().unwrap();
    let validation = root.path().join("validation");
    fs::write(&validation, "a file, not a directory").unwrap();
    assert_eq!(
        refusal(v::inventory_validation_tree(root.path())),
        "validation must be a real directory"
    );
    fs::remove_file(&validation).unwrap();
    fs::create_dir(&validation).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let closed = validation.join("closed");
        fs::create_dir(&closed).unwrap();
        fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).unwrap();
        // A superuser reads the closed directory anyway.
        if fs::read_dir(&closed).is_err() {
            assert!(
                refusal(v::inventory_validation_tree(root.path())).starts_with("cannot inspect")
            );
        }
        fs::set_permissions(&closed, fs::Permissions::from_mode(0o755)).unwrap();
        fs::remove_dir(&closed).unwrap();
        let _socket = std::os::unix::net::UnixListener::bind(validation.join("odd")).unwrap();
        assert_eq!(
            refusal(v::inventory_validation_tree(root.path())),
            "validation contains a non-regular entry: validation/odd"
        );
    }
}

#[test]
fn front_matter_shape_refusals() {
    // The YAML scanner stops at 256 levels; the reader stops sooner, at 128.
    let deep = |levels| {
        format!(
            "---\nid: {}{}\n---\n",
            "[".repeat(levels),
            "]".repeat(levels)
        )
    };
    let (deep, deeper) = (deep(200), deep(3000));
    for (text, message) in [
        (
            "no front matter\n",
            "front matter must be the first document block",
        ),
        (
            "---\nid: [unclosed\n---\n",
            "front matter must be valid YAML",
        ),
        ("---\nid: @card\n---\n", "front matter must be valid YAML"),
        ("---\n- id\n---\n", "front matter must be a YAML mapping"),
        ("---\n\n---\n", "front matter must be a YAML mapping"),
        (
            "---\nid: card\n...\nid: other\n---\n",
            "front matter must be valid YAML: expected one document",
        ),
        (deep.as_str(), "front matter is nested too deeply to read"),
        (deeper.as_str(), "front matter must be valid YAML"),
        (
            "---\nid: card\nsynthetic: true\ntarget_skills:\n  - Not_A_Slug\n---\n",
            "every target skill must be a lowercase hyphenated slug",
        ),
    ] {
        let error = refusal(v::parse_front_matter(text, "card.md"));
        assert!(error.starts_with(message), "{message}: {error}");
    }
}

#[test]
fn git_inventory_fails_closed() {
    assert_eq!(
        v::parse_git_inventory(b"100644 abc 0\ta.md\0").unwrap(),
        std::collections::BTreeMap::from([("a.md".to_owned(), "100644".to_owned())])
    );
    for (stdout, message) in [
        (
            &b"no tab here\0"[..],
            "Git returned an undecodable inventory entry",
        ),
        (
            b"100644 abc 0\tbad\xff\0",
            "Git returned an undecodable inventory entry",
        ),
        (
            b"100644\ta.md\0",
            "Git returned an undecodable inventory entry",
        ),
        (
            "10064\u{e9} abc 0\ta.md\0".as_bytes(),
            "Git returned an undecodable inventory entry",
        ),
        (
            b"100644 abc 0\ta.md\x00100644 abc 0\ta.md\x00",
            "duplicate Git inventory entry: a.md",
        ),
    ] {
        assert_eq!(refusal(v::parse_git_inventory(stdout)), message);
    }
    // Without Git on PATH, both Git calls are refused.
    #[cfg(unix)]
    {
        let output = validate_with_git(None);
        assert!(
            output.contains("ERROR: cannot run Git inventory: "),
            "{output}"
        );
        assert!(
            output.contains("ERROR: cannot run git check-ignore: "),
            "{output}"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_failing_git_inventory_is_reported_with_its_status() {
    let output = validate_with_git(Some("exit 3"));
    assert!(
        output.contains("ERROR: Git inventory failed: 3\n"),
        "{output}"
    );
    assert!(
        output.contains("ERROR: git check-ignore failed: \n"),
        "{output}"
    );
    let output = validate_with_git(Some("kill -KILL $$"));
    assert!(
        output.contains("ERROR: Git inventory failed: signal: 9"),
        "{output}"
    );
}

#[test]
fn check_ignore_asks_git_once_and_fails_closed() {
    // Unix: a stub Git records each check-ignore call and the paths it was given.
    #[cfg(unix)]
    {
        let log = tempdir().unwrap();
        let script = format!(
            "case $1 in check-ignore) echo call >> '{0}/calls'; /bin/cat > '{0}/stdin'; printf 'validation/README.md\\0';; esac",
            log.path().display()
        );
        let output = validate_with_git(Some(&script));
        assert_eq!(
            fs::read_to_string(log.path().join("calls")).unwrap(),
            "call\n"
        );
        let stdin = fs::read(log.path().join("stdin")).unwrap();
        assert_eq!(stdin.last(), Some(&0));
        let paths: Vec<&[u8]> = stdin[..stdin.len() - 1].split(|&b| b == 0).collect();
        assert!(paths.is_sorted() && paths.contains(&&b"validation/README.md"[..]));
        assert!(
            output.contains("tracked source is ignored by .gitignore: validation/README.md"),
            "{output}"
        );
    }
    let broken = tempdir().unwrap();
    fs::write(broken.path().join(".git"), "not a repository\n").unwrap();
    assert!(
        refusal(v::ignored_paths(&["a.md".to_owned()], broken.path()))
            .starts_with("git check-ignore failed: ")
    );
}

#[test]
fn a_failed_check_ignore_fails_the_run_once() {
    let broken = tempdir().unwrap();
    fs::write(broken.path().join(".git"), "not a repository\n").unwrap();
    let (code, output) = v::main(broken.path()).unwrap();
    assert_eq!(code, 1);
    assert_eq!(
        output.matches("git check-ignore failed").count(),
        1,
        "{output}"
    );
}

/// Linux alone lets a file name hold bytes that are not UTF-8.
#[cfg(target_os = "linux")]
#[test]
fn names_that_are_not_unicode_are_refused() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let root = tempdir().unwrap();
    fs::write(root.path().join(".git"), "not a repository\n").unwrap();
    let odd = OsStr::from_bytes(b"\xff");
    let cases = root.path().join("validation/cases");
    fs::create_dir_all(&cases).unwrap();
    fs::write(cases.join(odd), "").unwrap();
    assert_eq!(
        refusal(v::discover_case_names(root.path())),
        "non-Unicode case name"
    );
    assert_eq!(
        refusal(v::inventory_validation_tree(root.path())),
        "non-Unicode source path"
    );
    let skill = root.path().join(".claude/skills").join(odd);
    fs::create_dir_all(&skill).unwrap();
    fs::write(skill.join("SKILL.md"), "").unwrap();
    let (code, output) = v::main(root.path()).unwrap();
    assert_eq!(code, 1);
    assert!(
        output.contains("cannot inventory target skills: non-Unicode skill name"),
        "{output}"
    );
}

fn results_schema() -> serde_json::Value {
    let path = format!("{REPOSITORY}/validation/results.schema.json");
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

fn check_results_schema(schema: &serde_json::Value) -> accounting_skills::Result<()> {
    let known = results_schema()["properties"]["results"]["propertyNames"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| case.as_str().unwrap().to_owned())
        .collect();
    v::check_results_schema(&schema.to_string(), &known)
}

#[test]
fn the_recorded_schema_passes() {
    check_results_schema(&results_schema()).unwrap();
}

#[test]
fn a_schema_that_is_not_an_object_is_refused() {
    assert_eq!(
        refusal(check_results_schema(&json!([]))),
        "results schema does not declare the case and verdict enums"
    );
}

#[test]
fn every_version_2_contract_change_is_refused() {
    type Change = fn(&mut serde_json::Value);
    // One row per clause of the contract; each changes only that clause.
    let changes: [(&str, Change); 18] = [
        ("extra property", |s| s["properties"]["extra"] = json!({})),
        ("scores", |s| {
            s["properties"]["scores"]["type"] = json!("array")
        }),
        ("schema_version", |s| {
            s["properties"]["schema_version"] = json!({"const": 3, "type": "integer"})
        }),
        ("status enum", |s| {
            s["properties"]["status"]["enum"] = json!(["confirmed"])
        }),
        ("input mode enum", |s| {
            s["properties"]["input_mode"]["enum"] = json!(["other"])
        }),
        ("open root", |s| s["additionalProperties"] = json!(true)),
        ("required", |s| s["required"] = json!([])),
        ("empty provenance", |s| {
            s["properties"]["provenance"]["minProperties"] = json!(0)
        }),
        ("provenance names", |s| {
            s["properties"]["provenance"]["propertyNames"] = json!({})
        }),
        ("open evidence", |s| {
            s["properties"]["provenance"]["additionalProperties"]["additionalProperties"] =
                json!(true)
        }),
        ("evidence required", |s| {
            s["properties"]["provenance"]["additionalProperties"]["required"] = json!([])
        }),
        ("evidence properties", |s| {
            s["properties"]["provenance"]["additionalProperties"]["properties"]["extra"] = json!({})
        }),
        ("digest pattern", |s| {
            s["properties"]["provenance"]["additionalProperties"]["properties"]["input_sha256"]["minLength"] =
                json!(1)
        }),
        ("two rules", |s| {
            s["allOf"].as_array_mut().unwrap().push(json!({}))
        }),
        ("if rule", |s| s["allOf"][0]["if"] = json!({})),
        ("then required", |s| {
            s["allOf"][0]["then"]["required"] = json!([])
        }),
        ("output rule", |s| {
            s["allOf"][0]["then"]["allOf"][1]["if"] = json!({})
        }),
        ("else rule", |s| s["allOf"][0]["else"] = json!({})),
    ];
    for (name, change) in changes {
        let mut schema = results_schema();
        change(&mut schema);
        assert_eq!(
            refusal(check_results_schema(&schema)),
            "results schema version 2 provenance contract has changed",
            "{name}"
        );
    }
}

#[test]
fn a_marketplace_that_is_not_an_object_is_refused() {
    let root = tempdir().unwrap();
    let marketplace = root.path().join(".claude-plugin/marketplace.json");
    assert!(
        refusal(v::check_published_inventories(
            &BTreeSet::new(),
            root.path()
        ))
        .starts_with("cannot read")
    );
    fs::create_dir(marketplace.parent().unwrap()).unwrap();
    for (text, message) in [
        (
            "[]",
            ".claude-plugin/marketplace.json does not declare one plugin and its skill list",
        ),
        (
            "not JSON",
            ".claude-plugin/marketplace.json: not valid JSON",
        ),
    ] {
        fs::write(&marketplace, text).unwrap();
        assert!(
            refusal(v::check_published_inventories(
                &BTreeSet::new(),
                root.path()
            ))
            .starts_with(message),
            "{text}"
        );
    }
}

fn skill_inventory() -> tempfile::TempDir {
    let root = tempdir().unwrap();
    for (file, text) in [
        (".claude/skills/bas-preparation/SKILL.md", "# BAS\n"),
        ("docs/skill-catalogue.md", "| `bas-preparation` |\n"),
        (
            ".claude-plugin/marketplace.json",
            r#"{"plugins":[{"skills":["./.claude/skills/bas-preparation"]}]}"#,
        ),
    ] {
        let path = root.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    root
}

#[test]
fn the_right_skill_name_in_the_wrong_directory_is_not_installable() {
    let root = skill_inventory();
    let marketplace = root.path().join(".claude-plugin/marketplace.json");
    for path in [
        "bas-preparation",
        "./other/bas-preparation",
        "./.claude/skills/other/bas-preparation",
        "./.claude/skills/bas-preparation/",
    ] {
        let document = json!({"plugins": [{"skills": [path]}]});
        fs::write(&marketplace, document.to_string()).unwrap();
        let (_, output) = v::main(root.path()).unwrap();
        assert!(
            output.contains(&format!("expected ./.claude/skills/<name>, got {path:?}")),
            "{output}"
        );
    }
}

#[cfg(unix)]
#[test]
fn published_files_and_skill_roots_must_not_be_links() {
    for relative in [
        ".claude-plugin/marketplace.json",
        "docs/skill-catalogue.md",
        ".claude",
        ".claude/skills",
        ".claude/skills/bas-preparation/SKILL.md",
    ] {
        let root = skill_inventory();
        let path = root.path().join(relative);
        let target = root.path().join("original");
        fs::rename(&path, &target).unwrap();
        std::os::unix::fs::symlink(target, &path).unwrap();
        let (_, output) = v::main(root.path()).unwrap();
        let expected = if path.is_dir() {
            format!("{relative} must be a real directory")
        } else {
            format!(
                "symlink or reparse point is not permitted: {}",
                path.display()
            )
        };
        assert!(output.contains(&expected), "{relative}: {output}");
    }
}

/// Python's `run` caught interrupts and unexpected exceptions; `cli` returns
/// `main`'s status and refuses arguments it does not know.
#[test]
fn cli_returns_main_status_and_refuses_bad_arguments() {
    let root = tempdir().unwrap();
    let args = |list: &[&str]| {
        list.iter()
            .map(std::ffi::OsString::from)
            .collect::<Vec<_>>()
    };
    let root_arg = root.path().to_str().unwrap();
    assert_eq!(v::cli(args(&["--root", root_arg]).into_iter()).unwrap(), 1);
    for (list, message) in [
        (&["--root"][..], "--root requires a path"),
        (&["--root", "--other"], "--root requires a path"),
        (
            &["--other"],
            "usage: accounting-skills validate-validation [--root PATH]",
        ),
    ] {
        assert_eq!(refusal(v::cli(args(list).into_iter())), message);
    }
}

#[test]
fn quoted_values_follow_python_repr() {
    assert_eq!(v::repr("it's"), "\"it's\"");
    assert_eq!(v::repr("a'\"\\\n\r\t\u{1}é"), r#"'a\'"\\\n\r\t\x01é'"#);
}

#[test]
fn jwt_and_phone_numbers_are_refused_and_near_misses_pass() {
    for (text, label) in [
        (
            "token eyJhbGciOiJI.eyJzdWIiOi.c2lnbmF0dXJl here",
            "JWT-like credential",
        ),
        ("phone: 0400 000", "phone number"),
        ("Mobile no. +61", "phone number"),
    ] {
        assert!(
            refusal(v::check_sensitive_content(text, &[])).contains(label),
            "{text}"
        );
    }
    for text in [
        "eyJhbGciOiJI.eyJzdWIiOi",
        "eyJhbGc.eyJzdWIiOi.c2lnbmF0dXJl",
        "xeyJhbGciOiJI.eyJzdWIiOi.c2lnbmF0dXJl",
        "phone the client",
    ] {
        assert!(v::check_sensitive_content(text, &[]).is_ok(), "{text}");
    }
}

/// Runs the built command on a tree with no cards and an empty README, with
/// PATH holding only a stub `git` running `script` under /bin/sh, or no `git`
/// at all; returns its output.
#[cfg(unix)]
fn validate_with_git(script: Option<&str>) -> String {
    use std::os::unix::fs::PermissionsExt;
    let (bin, root) = (tempdir().unwrap(), tempdir().unwrap());
    fs::create_dir_all(root.path().join("validation/cases")).unwrap();
    fs::write(root.path().join("validation/README.md"), "").unwrap();
    if let Some(script) = script {
        let git = bin.path().join("git");
        fs::write(&git, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_accounting-skills"))
        .args(["validate-validation", "--root"])
        .arg(root.path())
        .env("PATH", bin.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn strict_json_keeps_each_number_kind() {
    let value = v::strict_json("[-1, 1, 1.5]", "fixture").unwrap();
    assert_eq!(value, json!([-1, 1, 1.5]));
    assert!(value[0].is_i64() && value[1].is_u64() && value[2].is_f64());
}
