// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use accounting_skills::source_refresh as s;
use serde_json::{Value, json};
use std::{ffi::OsString, fs, path::Path};

const ATO_URL: &str = "https://www.ato.gov.au/workflow-a";
const ATO_URL_B: &str = "https://www.ato.gov.au/workflow-b";

fn cli_args(items: &[&str]) -> impl Iterator<Item = OsString> {
    items
        .iter()
        .copied()
        .map(OsString::from)
        .collect::<Vec<_>>()
        .into_iter()
}

fn write_skill(skills: &Path, name: &str, payload: &Value) {
    let dir = skills.join(name);
    fs::create_dir_all(&dir).expect("create skill dir");
    fs::write(dir.join("SKILL.md"), "# fixture\n").expect("write SKILL.md");
    fs::write(dir.join("sources.json"), payload.to_string()).expect("write sources.json");
}

fn readable_fetched(url: &str, digest: &str) -> s::Fetched {
    s::Fetched {
        status: Some(200),
        final_url: url.into(),
        digest: digest.into(),
        kind: "html".into(),
        content_type: "text/html".into(),
        ..s::Fetched::default()
    }
}

fn preflight_code(skill: &str, skills: &Path) -> u8 {
    s::preflight_with(
        skill,
        skills,
        "2026-10-23",
        0.0,
        |_| s::Fetched::default(),
        |_| Ok(()),
    )
    .1
}

fn manual_entry(url: &str, next: &str, reverify: Option<&str>, pending: bool) -> Value {
    let mut entry = json!({
        "url": url,
        "checked_at": "2026-10-01",
        "manual_review": {"cadence": "annual", "next_review": next},
    });
    if let Some(date) = reverify {
        entry["reverify_by"] = json!(date);
    }
    if pending {
        entry["pending_review"] = json!({"content_hash": "x"});
    }
    entry
}

fn auto_entry(url: &str, digest: &str, content_url: &str) -> Value {
    json!({
        "url": url,
        "checked_at": "2026-10-01",
        "content_hash": digest,
        "content_hash_covers": "html",
        "content_url": content_url,
    })
}

#[test]
fn refresh_with_covers_manual_schedules_and_filters() {
    let temp = tempfile::tempdir().expect("tempdir");
    let skills = temp.path().join(".claude/skills");
    write_skill(&skills, "no-sources", &json!({"skill": "no-sources"}));
    write_skill(
        &skills,
        "alpha",
        &json!({
            "sources": [
                {"url": ""},
                manual_entry(ATO_URL, "2026-12-01", None, false),
                manual_entry(ATO_URL_B, "2026-12-01", Some("2026-09-01"), false),
                manual_entry(ATO_URL, "bad", Some("2026-09-01"), true),
                manual_entry(ATO_URL, "2026-09-01", None, false),
            ]
        }),
    );
    let options = s::Options {
        only_skill: "alpha".into(),
        spacing: 0.0,
        today: "2026-10-23".into(),
        ..s::Options::default()
    };
    let report = s::refresh_with(&skills, &options, |_| s::Fetched::default(), |_| Ok(()))
        .expect("refresh manual");
    assert_eq!(report.outcomes.len(), 4);
    assert_eq!(report.outcomes[0].outcome, s::SCHEDULED);
    assert_eq!(report.outcomes[1].outcome, s::REVIEW_DUE);
    assert!(report.outcomes[2].detail.contains("Pending human review"));
    assert!(report.outcomes[3].detail.contains("2026-09-01"));
}

fn fake_auto_fetch(url: &str) -> s::Fetched {
    if url.ends_with("blocked-url") {
        s::Fetched {
            status: Some(403),
            error: "HTTP 403 Forbidden".into(),
            ..s::Fetched::default()
        }
    } else {
        readable_fetched(url, "h1")
    }
}

#[test]
fn refresh_with_covers_spacing_pending_and_reverify_combinations() {
    let temp = tempfile::tempdir().expect("tempdir");
    let skills = temp.path().join(".claude/skills");
    let mut pending = auto_entry(&format!("{ATO_URL}#part"), "h1", ATO_URL);
    pending["pending_review"] = json!({"content_hash": "h1"});
    let mut reverify_ok = auto_entry(ATO_URL, "h1", ATO_URL);
    reverify_ok["reverify_by"] = json!("2026-09-01");
    let mut reverify_changed = auto_entry(ATO_URL_B, "old", ATO_URL_B);
    reverify_changed["reverify_by"] = json!("2026-09-01");
    let blocked = json!({
        "url": "https://www.ato.gov.au/blocked-url",
        "checked_at": "2026-10-01",
        "reverify_by": "2026-09-01",
    });
    write_skill(
        &skills,
        "auto",
        &json!({"skill": "auto", "sources": [pending, reverify_ok, reverify_changed, blocked]}),
    );
    let mut sleeps = Vec::new();
    let options = s::Options {
        spacing: 0.25,
        today: String::new(),
        ..s::Options::default()
    };
    let report = s::refresh_with(&skills, &options, fake_auto_fetch, |delay| {
        sleeps.push(delay);
        Ok(())
    })
    .expect("refresh auto");
    assert_eq!(sleeps, vec![0.25, 0.25]);
    assert_eq!(report.outcomes[0].outcome, s::REVIEW_DUE);
    assert_eq!(report.outcomes[1].outcome, s::REVIEW_DUE);
    assert_eq!(report.outcomes[2].outcome, s::CHANGED);
    assert_eq!(report.outcomes[3].outcome, s::REVIEW_DUE);
}

#[test]
fn offline_refresh_and_preflight_wrappers_fail_closed_on_unapproved_host() {
    let temp = tempfile::tempdir().expect("tempdir");
    let skills = temp.path().join(".claude/skills");
    write_skill(
        &skills,
        "offline-skill",
        &json!({
            "skill": "offline-skill",
            "sources": [{"url": "https://example.test/unapproved"}]
        }),
    );
    let report = s::refresh(&skills, &s::Options::default()).expect("offline refresh");
    assert_eq!(report.outcomes[0].outcome, s::UNREADABLE);
    assert_eq!(
        s::preflight("offline-skill", &skills, "2026-10-23", 0.0).1,
        2
    );
}

#[test]
fn preflight_with_covers_validation_exemption_and_index_errors() {
    let temp = tempfile::tempdir().expect("tempdir");
    let skills = temp.path().join(".claude/skills");
    fs::create_dir_all(&skills).expect("create skills");
    for bad_name in ["", "Bad", "-bad"] {
        assert_eq!(preflight_code(bad_name, &skills), 1);
    }
    assert_eq!(preflight_code("missing", &skills), 1);

    let no_index = skills.join("no-index");
    fs::create_dir_all(&no_index).expect("create no-index");
    fs::write(no_index.join("SKILL.md"), "# fixture\n").expect("write SKILL.md");
    assert_eq!(preflight_code("no-index", &skills), 1);
    fs::write(no_index.join("sources.exempt.json"), "{}").expect("write exempt");
    assert_eq!(preflight_code("no-index", &skills), 2);

    write_skill(&skills, "empty", &json!({"skill": "empty", "sources": []}));
    assert_eq!(preflight_code("empty", &skills), 1);
    write_skill(
        &skills,
        "mismatch",
        &json!({"skill": "other", "sources": [{"url": ATO_URL}]}),
    );
    assert_eq!(preflight_code("mismatch", &skills), 1);

    let bad_json = skills.join("bad-json");
    fs::create_dir_all(&bad_json).expect("create bad-json");
    fs::write(bad_json.join("SKILL.md"), "# fixture\n").expect("write SKILL.md");
    fs::write(bad_json.join("sources.json"), "not valid json").expect("write bad json");
    assert_eq!(preflight_code("bad-json", &skills), 1);
}

#[test]
fn preflight_with_covers_ready_manual_and_duplicate_inventory() {
    let temp = tempfile::tempdir().expect("tempdir");
    let skills = temp.path().join(".claude/skills");
    let mut auto = auto_entry(ATO_URL, "h1", ATO_URL);
    auto["fact"] = json!("Automatic fact");
    auto["reverify_by"] = json!("2026-12-01");
    let mut manual = manual_entry(ATO_URL_B, "2026-12-01", None, false);
    manual["fact"] = json!("Manual fact");
    manual["verification_status"] = json!("unavailable-blocked");
    write_skill(
        &skills,
        "ready-skill",
        &json!({"skill": "ready-skill", "sources": [auto, manual]}),
    );
    let (report, code) = s::preflight_with(
        "ready-skill",
        &skills,
        "2026-10-23",
        0.0,
        |url| readable_fetched(url, "h1"),
        |_| Ok(()),
    );
    assert_eq!(code, 0);
    assert!(report.contains("READY:"));
    assert!(report.contains("not attempted: explicit manual review"));
    assert!(report.contains("Recorded automatic retrieval remains unavailable"));

    write_skill(
        &skills,
        "duplicate",
        &json!({"skill": "ready-skill", "sources": [{"url": ATO_URL}]}),
    );
    let (_, mismatch_code) = s::preflight_with(
        "ready-skill",
        &skills,
        "2026-10-23",
        0.0,
        |url| readable_fetched(url, "h1"),
        |_| Ok(()),
    );
    assert_eq!(mismatch_code, 1);
}

#[cfg(any(unix, windows))]
#[test]
fn preflight_rejects_linked_index_and_broken_sibling_inventory() {
    let temp = tempfile::tempdir().expect("tempdir");
    let skills = temp.path().join(".claude/skills");
    let linked = skills.join("linked");
    fs::create_dir_all(&linked).expect("create linked");
    fs::write(linked.join("SKILL.md"), "# fixture\n").expect("write SKILL.md");
    let target = temp.path().join("target.json");
    fs::write(&target, "{}").expect("write target");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, linked.join("sources.json")).expect("symlink");
    #[cfg(windows)]
    if std::os::windows::fs::symlink_file(&target, linked.join("sources.json")).is_ok() {
        assert_eq!(preflight_code("linked", &skills), 1);
        fs::remove_file(linked.join("sources.json")).expect("remove link");
    }
    #[cfg(not(windows))]
    {
        assert_eq!(preflight_code("linked", &skills), 1);
        fs::remove_file(linked.join("sources.json")).expect("remove link");
    }

    write_skill(
        &skills,
        "good",
        &json!({"skill": "good", "sources": [{"url": ATO_URL}]}),
    );
    write_skill(&skills, "broken", &json!([]));
    assert_eq!(preflight_code("good", &skills), 1);
}

#[test]
fn refresh_cli_covers_help_and_argument_errors() {
    let cases: &[(&[&str], u8)] = &[
        (&["--help"], 0),
        (&["-h"], 0),
        (&["--bogus"], 2),
        (&["--root"], 2),
        (&["--spacing", "bad"], 2),
        (&["--preflight"], 2),
        (&["--preflight", "--skill", "a", "--write"], 2),
        (&["--preflight", "--skill", "a", "--check"], 2),
    ];
    for &(args, expected) in cases {
        assert_eq!(
            s::cli(cli_args(args)).expect("cli result"),
            expected,
            "{args:?}"
        );
    }
}

#[test]
fn refresh_cli_covers_preflight_report_and_no_match() {
    let temp = tempfile::tempdir().expect("tempdir");
    let skills = temp.path().join(".claude/skills");
    let mut manual = manual_entry(ATO_URL, "2099-12-31", None, false);
    manual["checked_at"] = json!("2020-01-01");
    manual["fact"] = json!("Fixture fact");
    write_skill(
        &skills,
        "manual-ok",
        &json!({"skill": "manual-ok", "sources": [manual]}),
    );
    let root_s = temp.path().to_str().expect("utf8 root");
    let report_path = temp.path().join("report.md");
    let report_s = report_path.to_str().expect("utf8 report");
    let preflight_args = [
        "--preflight",
        "--root",
        root_s,
        "--skill",
        "manual-ok",
        "--spacing",
        "0",
        "--report",
        report_s,
    ];
    assert_eq!(s::cli(cli_args(&preflight_args)).expect("preflight cli"), 0);
    assert!(report_path.is_file());
    assert_eq!(
        s::cli(cli_args(&["--root", root_s, "--skill", "none"])).expect("no match cli"),
        1
    );
}

#[test]
fn refresh_cli_covers_sweep_write_check_and_malformed_index() {
    let temp = tempfile::tempdir().expect("tempdir");
    let skills = temp.path().join(".claude/skills");
    let unapproved = "https://example.test/unapproved";
    write_skill(
        &skills,
        "sweep-skill",
        &json!({"skill": "sweep-skill", "sources": [{"url": unapproved}]}),
    );
    let root_s = temp.path().to_str().expect("utf8 root");
    let write_check = [
        "--root",
        root_s,
        "--skill",
        "sweep-skill",
        "--url",
        unapproved,
        "--spacing",
        "0",
        "--write",
        "--check",
    ];
    assert_eq!(s::cli(cli_args(&write_check)).expect("sweep check cli"), 2);
    let plain = ["--root", root_s, "--skill", "sweep-skill", "--spacing", "0"];
    assert_eq!(s::cli(cli_args(&plain)).expect("sweep ok cli"), 0);

    let broken = tempfile::tempdir().expect("broken tempdir");
    write_skill(&broken.path().join(".claude/skills"), "bad", &json!([]));
    let broken_s = broken.path().to_str().expect("utf8 broken");
    assert_eq!(
        s::cli(cli_args(&["--root", broken_s])).expect("broken index cli"),
        1
    );
}
