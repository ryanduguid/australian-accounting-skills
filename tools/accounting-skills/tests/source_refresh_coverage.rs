// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use accounting_skills::source_refresh as s;
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

const ATO_URL: &str = "https://www.ato.gov.au/refresh-unit";

fn readable_fetched(digest: &str, kind: &str, final_url: &str) -> s::Fetched {
    s::Fetched {
        status: Some(200),
        final_url: final_url.into(),
        digest: digest.into(),
        kind: kind.into(),
        content_type: "text/html".into(),
        ..s::Fetched::default()
    }
}

fn make_outcome(outcome: &str, fetched: s::Fetched, next_review: &str) -> s::Outcome {
    s::Outcome {
        skill: "example".into(),
        title: "Fixture source".into(),
        url: ATO_URL.into(),
        outcome: outcome.into(),
        detail: "Fixture detail".into(),
        checked_at: "2026-10-01".into(),
        fetched,
        next_review: next_review.into(),
    }
}

#[test]
fn report_truth_string_and_sleep_cover_all_variants() {
    let report = s::Report {
        outcomes: vec![
            make_outcome(s::CHANGED, s::Fetched::default(), ""),
            make_outcome(s::UNCHANGED, s::Fetched::default(), ""),
            make_outcome(s::BLOCKED, s::Fetched::default(), ""),
        ],
        written: Vec::new(),
    };
    assert_eq!(report.actionable().len(), 1);
    assert_eq!(report.needs_attention().len(), 2);

    assert!(!s::truth(&Value::Null));
    assert!(s::truth(&json!(true)));
    assert!(!s::truth(&json!(false)));
    assert!(!s::truth(&json!(0)));
    assert!(s::truth(&json!(2)));
    assert!(!s::truth(&json!("")));
    assert!(s::truth(&json!("x")));
    assert!(!s::truth(&json!([])));
    assert!(s::truth(&json!([1])));
    assert!(!s::truth(&json!({})));
    assert!(s::truth(&json!({"a": 1})));

    assert_eq!(s::string(&Value::Null), "None");
    assert_eq!(s::string(&json!(true)), "True");
    assert_eq!(s::string(&json!(false)), "False");
    assert_eq!(s::string(&json!("abc")), "abc");
    assert_eq!(s::string(&json!(42)), "42");

    assert!(s::sleep(0.0).is_ok());
    assert!(s::sleep(-1.0).is_err());
}

#[test]
fn reverify_passed_and_python_repr_cover_dates_quotes_and_escapes() {
    assert_eq!(s::reverify_passed(&json!({}), "2026-10-23"), "");
    assert_eq!(
        s::reverify_passed(&json!({"reverify_by": "2026-10-23"}), "2026-10-23"),
        ""
    );
    assert_eq!(
        s::reverify_passed(&json!({"reverify_by": "2026-10-01"}), "2026-10-23"),
        "2026-10-01"
    );
    assert_eq!(
        s::reverify_passed(&json!({"reverify_by": "it's"}), "2026-10-23"),
        "\"it's\", not a real date"
    );
    assert_eq!(
        s::reverify_passed(&json!({"reverify_by": "a'b\"c\\\n\r\t\x01"}), "2026-10-23"),
        "'a\\'b\"c\\\\\\n\\r\\t\\x01', not a real date"
    );
    assert!(s::reverify_note("2026-10-01").contains("2026-10-01"));
}

#[test]
fn classify_covers_unreadable_status_codes_and_digest_transitions() {
    let base = json!({
        "url": ATO_URL,
        "checked_at": "2026-10-01",
        "content_hash": "hash-a",
        "content_hash_covers": "html",
        "content_url": ATO_URL,
    });
    let empty_ok = s::Fetched {
        status: Some(200),
        ..s::Fetched::default()
    };
    assert_eq!(s::classify(&base, &empty_ok).0, s::UNREADABLE);

    let missing = s::Fetched {
        status: Some(404),
        ..s::Fetched::default()
    };
    assert_eq!(s::classify(&base, &missing).0, s::MISSING);

    let unreachable = s::Fetched {
        status: None,
        ..s::Fetched::default()
    };
    assert_eq!(s::classify(&base, &unreachable).0, s::UNREACHABLE);

    let changed = readable_fetched("hash-b", "html", ATO_URL);
    assert_eq!(s::classify(&base, &changed).0, s::CHANGED);

    let mut diff_kind = readable_fetched("hash-a", "bytes", ATO_URL);
    diff_kind.content_type = String::new();
    assert_eq!(s::classify(&base, &diff_kind).0, s::RECORDED);
    diff_kind.content_type = "application/pdf".into();
    assert!(s::classify(&base, &diff_kind).1.contains("application/pdf"));

    let unchanged = readable_fetched("hash-a", "html", ATO_URL);
    assert_eq!(s::classify(&base, &unchanged).0, s::UNCHANGED);
    assert_eq!(s::classify(&json!({}), &unchanged).0, s::BASELINE_REQUIRED);
}

#[test]
fn apply_fetch_and_index_checks_cover_pending_errors_and_paths() {
    let fetched = readable_fetched("hash-a", "html", ATO_URL);
    assert!(s::apply_fetch(&mut json!([]), &fetched, "2026-10-23").is_err());

    let mut record = json!({
        "url": ATO_URL,
        "content_hash": "hash-a",
        "content_hash_covers": "html",
        "content_url": ATO_URL,
    });
    s::apply_fetch(&mut record, &fetched, "2026-10-23").expect("unchanged apply");
    assert!(record.get(s::PENDING_FIELD).is_none());

    record[s::PENDING_FIELD] = json!({"content_hash": "old"});
    s::apply_fetch(&mut record, &fetched, "2026-10-23").expect("pending refresh");
    assert_eq!(record[s::PENDING_FIELD][s::DIGEST_FIELD], "hash-a");
    assert!(record.get(s::REVIEW_REQUIRED_FIELD).is_none());

    let temp = tempfile::tempdir().expect("tempdir");
    let skills = temp.path().join("skills");
    assert!(s::index_files(&skills).expect("missing skills").is_empty());
    fs::create_dir_all(skills.join("b-skill")).expect("create b-skill");
    fs::create_dir_all(skills.join("a-skill")).expect("create a-skill");
    fs::create_dir_all(skills.join("empty-skill")).expect("create empty-skill");
    fs::write(skills.join("README.md"), "not a dir").expect("write sibling file");
    fs::write(skills.join("b-skill/sources.json"), "{}").expect("write b");
    fs::write(skills.join("a-skill/sources.json"), "{}").expect("write a");
    let files = s::index_files(&skills).expect("list index files");
    assert_eq!(files.len(), 2);

    let outside = temp.path().join("outside.json");
    fs::write(&outside, "{}").expect("write outside");
    assert!(s::checked_index(&outside, &skills).is_err());
}

#[test]
fn human_readiness_covers_all_rejection_and_acceptance_rules() {
    let today = "2026-10-23";
    let base = json!({
        "checked_at": "2026-10-01",
        "fact": "Fixture fact",
        "content_hash": "h",
        "content_hash_covers": "html",
        "content_url": ATO_URL,
    });
    let mut pending = base.clone();
    pending[s::PENDING_FIELD] = json!({});
    assert!(!s::human_readiness(&pending, today).1.is_empty());

    let mut no_fact = base.clone();
    no_fact["fact"] = json!("   ");
    assert!(!s::human_readiness(&no_fact, today).1.is_empty());

    let mut bound = base.clone();
    bound[s::REVIEW_REQUIRED_FIELD] = json!("2026-10-01");
    bound[s::REVIEWED_FIELD] = json!({
        "checked_at": "2026-10-01",
        "content_hash": "h",
        "content_hash_covers": "html",
        "content_url": ATO_URL,
        "source_last_modified": "",
    });
    assert!(s::human_readiness(&bound, today).1.is_empty());

    let mut vol_no_date = base.clone();
    vol_no_date["volatile"] = json!(true);
    assert!(!s::human_readiness(&vol_no_date, today).1.is_empty());

    let mut discovery = base.clone();
    discovery["verification_status"] = json!("indexed-source-discovery-only");
    assert!(!s::human_readiness(&discovery, today).1.is_empty());
}

#[test]
fn source_readiness_covers_manual_unavailable_and_ready_states() {
    let today = "2026-10-23";
    let base = json!({"checked_at": "2026-10-01", "fact": "Fixture fact"});
    let ok = readable_fetched("h", "html", ATO_URL);

    let mut newer = ok.clone();
    newer.last_modified = "2026-10-10".into();
    assert!(!s::source_readiness(&base, &make_outcome(s::UNCHANGED, newer, ""), today).0);

    let mut manual = base.clone();
    manual[s::SCHEDULE_FIELD] = json!({"cadence": "annual", "next_review": "2026-12-01"});
    assert!(!s::source_readiness(&manual, &make_outcome(s::REVIEW_DUE, ok.clone(), ""), today).0);
    assert!(s::source_readiness(&manual, &make_outcome(s::SCHEDULED, ok.clone(), ""), today).0);
    let (ready_blocked, msg) =
        s::source_readiness(&manual, &make_outcome(s::BLOCKED, ok.clone(), ""), today);
    assert!(ready_blocked && msg.contains("Retrieval remains unavailable."));

    manual[s::SCHEDULE_FIELD] = json!({"cadence": " ", "next_review": "bad"});
    assert!(!s::source_readiness(&manual, &make_outcome(s::REVIEW_DUE, ok.clone(), ""), today).0);
    assert!(!s::source_readiness(&manual, &make_outcome(s::SCHEDULED, ok.clone(), ""), today).0);

    manual[s::SCHEDULE_FIELD] = json!(true);
    assert!(!s::source_readiness(&manual, &make_outcome(s::SCHEDULED, ok.clone(), ""), today).0);

    let mut unverified = base.clone();
    unverified["verification_status"] = json!("unavailable-blocked");
    assert!(
        !s::source_readiness(
            &unverified,
            &make_outcome(s::UNCHANGED, ok.clone(), ""),
            today
        )
        .0
    );
    assert!(!s::source_readiness(&base, &make_outcome(s::BLOCKED, ok.clone(), ""), today).0);
    assert!(!s::source_readiness(&base, &make_outcome(s::CHANGED, ok.clone(), ""), today).0);
    assert!(s::source_readiness(&base, &make_outcome(s::UNCHANGED, ok, ""), today).0);
}

#[cfg(unix)]
#[test]
fn unix_index_files_and_dump_index_surface_permission_errors() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().expect("tempdir");
    let skills = dir.path().join(".claude/skills");
    let locked = skills.join("locked");
    fs::create_dir_all(&locked).expect("mkdir locked");
    let idx = locked.join("sources.json");
    let payload = json!({"sources": []});
    assert!(s::dump_index(&locked, &payload, &skills).is_err());
    fs::write(&idx, payload.to_string()).expect("write index");

    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).expect("lock dir");
    let denied =
        fs::symlink_metadata(&idx).is_err_and(|e| e.kind() == std::io::ErrorKind::PermissionDenied);
    let result = s::index_files(&skills);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).expect("unlock dir");
    if denied {
        assert!(result.is_err());
    } else {
        assert_eq!(result.expect("privileged access"), [idx]);
    }
}

#[test]
fn render_covers_quiet_reports_upstream_dates_and_written_summary() {
    let quiet = s::Report {
        outcomes: vec![
            make_outcome(s::UNCHANGED, s::Fetched::default(), ""),
            make_outcome(s::SCHEDULED, s::Fetched::default(), "2026-12-01"),
        ],
        written: vec![PathBuf::from("sources.json")],
    };
    let rendered = s::render(&quiet, true);
    assert!(rendered.contains("No actionable or network findings were reported."));
    assert!(rendered.contains("next review 2026-12-01"));
    assert!(rendered.contains("Updated 1 index files."));

    let dated = s::Fetched {
        last_modified: "2026-10-15".into(),
        ..Default::default()
    };
    let noisy = s::Report {
        outcomes: vec![make_outcome(s::CHANGED, dated, "")],
        written: Vec::new(),
    };
    let noisy_text = s::render_at(&noisy, false, "2026-10-23 00:00 UTC");
    assert!(noisy_text.contains("| 2026-10-15 |"));
    assert_eq!(
        s::markdown_text("http://example.test/a_b"),
        "http://example.test/a_b"
    );
}
