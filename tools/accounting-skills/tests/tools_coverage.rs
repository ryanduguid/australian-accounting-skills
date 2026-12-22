// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use accounting_skills::{
    citations, grader_audit,
    review_state::{self, Check},
    serve_mcp,
};
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

fn write_skill(root: &Path, name: &str, body: &str, sources: Option<&str>) {
    let folder = root.join(".claude/skills").join(name);
    fs::create_dir_all(&folder).expect("create skill dir");
    fs::write(folder.join("SKILL.md"), body).expect("write skill");
    if let Some(sources) = sources {
        fs::write(folder.join("sources.json"), sources).expect("write sources");
    }
}

fn mcp_raw(root: &Path, payload: &[u8]) -> (Option<i32>, Vec<Value>) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_accounting-skills"))
        .args(["serve-mcp", "--root"])
        .arg(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn serve-mcp");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(payload)
        .expect("write stdin");
    let output = child.wait_with_output().expect("wait serve-mcp");
    let replies = String::from_utf8(output.stdout)
        .expect("utf-8 stdout")
        .lines()
        .map(|line| serde_json::from_str(line).expect("json reply"))
        .collect();
    (output.status.code(), replies)
}

#[test]
fn critical_rules_hook_accepts_equals_root_flag() {
    let root = tempfile::tempdir().expect("tempdir");
    fs::create_dir_all(root.path().join("hooks")).expect("hooks dir");
    fs::write(root.path().join("hooks/skill-keywords.json"), "{}").expect("keywords");
    write_skill(
        root.path(),
        "alpha",
        "- Keep records. <!-- rule: keep -->\n",
        None,
    );
    let mut child = Command::new(env!("CARGO_BIN_EXE_accounting-skills"))
        .arg("critical-rules-hook")
        .arg(format!("--root={}", root.path().display()))
        .arg("prompt")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn critical-rules-hook");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(br#"{"prompt":"alpha"}"#)
        .expect("write prompt");
    let output = child.wait_with_output().expect("wait hook");
    assert_eq!(output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&output.stdout).contains("Keep records."));
}

#[test]
fn grader_audit_formats_bool_and_other_tool_names_and_skips_dir_trace_and_non_content_events() {
    let dir = tempfile::tempdir().expect("tempdir");
    let lines = [
        r#"{"type":"system"}"#,
        r#"{"message":{"content":[{"type":"tool_use","name":true,"input":{"p":"/copy/graders"}}]}}"#,
        r#"{"message":{"content":[{"type":"tool_use","name":false,"input":{"p":"/copy/graders"}}]}}"#,
        r#"{"message":{"content":[{"type":"tool_use","name":42,"input":{"p":"/copy/graders"}}]}}"#,
    ];
    fs::write(dir.path().join("output.jsonl"), lines.join("\n") + "\n").expect("write trace");
    let code = grader_audit::cli([dir.path().as_os_str().to_owned()].into_iter())
        .expect("grader audit cli");
    assert_eq!(code, 1);

    let dir_trace = tempfile::tempdir().expect("tempdir");
    fs::create_dir(dir_trace.path().join("output.jsonl")).expect("dir named output.jsonl");
    let empty_code = grader_audit::cli([dir_trace.path().as_os_str().to_owned()].into_iter())
        .expect("dir trace skipped");
    assert_eq!(empty_code, 1);
}

#[cfg(unix)]
#[test]
fn grader_audit_unix_propagates_non_notfound_metadata_error() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().expect("tempdir");
    let locked = dir.path().join("no_exec");
    fs::create_dir(&locked).expect("create no_exec");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o400)).expect("chmod 0400");
    let meta_denied = fs::symlink_metadata(locked.join("output.jsonl"))
        .is_err_and(|err| err.kind() != std::io::ErrorKind::NotFound);
    let result = grader_audit::cli([locked.clone().into_os_string()].into_iter());
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o700)).expect("restore 0700");
    if meta_denied {
        assert!(
            result.is_err(),
            "expected EACCES error from symlink_metadata"
        );
    }
}

#[test]
fn citations_edges_cover_unmatched_paren_place_mismatch_non_list_and_cli() {
    assert!(citations::cli([OsString::from("--unknown")].into_iter()).is_err());

    let dir = tempfile::tempdir().expect("tempdir");
    write_skill(
        dir.path(),
        "alpha",
        "See note) Act 2001 s 1.\n\
         Apply s 8-1 of [Income Tax Assessment Act 1997 (NSW)]\
         (https://www.legislation.gov.au/C2004A05138/latest/text).\n",
        Some(r#"{"sources": []}"#),
    );
    let report = citations::check(dir.path()).expect("citations check");
    assert!(!report.unmatched.is_empty());

    write_skill(
        dir.path(),
        "alpha",
        "No citations.\n",
        Some(r#"{"sources": "bad"}"#),
    );
    assert!(
        citations::check(dir.path())
            .expect_err("non-list sources")
            .to_string()
            .contains("sources must be a list")
    );
}

#[test]
fn citations_section_index_refuses_malformed_header_and_unknown_state_register() {
    let idx_dir = tempfile::tempdir().expect("tempdir");
    write_skill(idx_dir.path(), "alpha", "No citations.\n", None);
    let section_dir = idx_dir.path().join("tools/accounting-skills/section-index");
    fs::create_dir_all(&section_dir).expect("section index dir");
    fs::write(section_dir.join("bad.txt"), "# malformed header\n").expect("bad header");
    assert!(
        citations::check(idx_dir.path())
            .expect_err("malformed header")
            .to_string()
            .contains("expected '# key: value'")
    );
    fs::remove_file(section_dir.join("bad.txt")).expect("remove bad.txt");
    fs::write(
        section_dir.join("xx-123.txt"),
        "# title: Fake Act 2020\n# register-id: xx-123\n",
    )
    .expect("bad register id");
    assert!(
        citations::check(idx_dir.path())
            .expect_err("unknown state register id")
            .to_string()
            .contains("REGISTER-ID.txt")
    );
}

#[test]
fn review_state_refuses_non_folder_sources_dir_draft_and_bad_schema() {
    let case = tempfile::tempdir().expect("tempdir");
    let checks = vec![Check {
        check: "c1".into(),
        status: "passed".into(),
        note: String::new(),
    }];
    fs::write(case.path().join("sources"), "file not dir").expect("write sources file");
    assert!(review_state::source_digests(case.path()).is_err());
    fs::remove_file(case.path().join("sources")).expect("remove sources file");

    fs::create_dir(case.path().join("draft_dir")).expect("draft dir");
    assert!(review_state::write(case.path(), "draft_dir", checks.clone(), "2026-12-01").is_err());

    fs::create_dir(case.path().join("review-state.json")).expect("dir at state file");
    assert!(review_state::verify(case.path(), None).is_err());
    fs::remove_dir(case.path().join("review-state.json")).expect("remove dir state file");

    let bad_schema = json!({
        "schema_version": 2,
        "written_on": "2026-12-01",
        "result": "passed",
        "draft": {"path": "draft.md", "sha256": "0".repeat(64)},
        "sources": [],
        "checks": checks,
    });
    fs::write(
        case.path().join("review-state.json"),
        bad_schema.to_string(),
    )
    .expect("write state");
    let err = review_state::verify(case.path(), None).expect_err("schema v2 must fail");
    assert!(err.to_string().contains("schema version 2"), "{err}");
}

#[test]
fn review_state_cli_refuses_unknown_subcommand_flags_and_unreadable_register() {
    let case = tempfile::tempdir().expect("tempdir");
    let c = case.path().as_os_str().to_owned();
    assert!(review_state::cli([OsString::from("bogus"), c.clone()].into_iter()).is_err());
    assert!(
        review_state::cli(
            [
                OsString::from("write"),
                c.clone(),
                OsString::from("--unknown")
            ]
            .into_iter()
        )
        .is_err()
    );
    assert!(
        review_state::cli(
            [
                OsString::from("write"),
                c.clone(),
                OsString::from("--draft"),
                OsString::from("d.md"),
            ]
            .into_iter()
        )
        .is_err()
    );
    let bad_reg = case.path().join("bad.json");
    fs::write(&bad_reg, "{not json").expect("write bad register");
    let reg_err = review_state::cli(
        [
            OsString::from("write"),
            c,
            OsString::from("--draft"),
            OsString::from("d.md"),
            OsString::from("--register"),
            bad_reg.into_os_string(),
        ]
        .into_iter(),
    )
    .expect_err("unreadable register must fail");
    assert!(
        reg_err.to_string().contains("register is unreadable"),
        "{reg_err}"
    );
}

#[cfg(unix)]
#[test]
fn review_state_unix_refuses_non_utf8_and_socket_in_sources() {
    use std::os::unix::{ffi::OsStringExt, net::UnixListener};

    let case = tempfile::tempdir().expect("tempdir");
    let sources = case.path().join("sources");
    fs::create_dir(&sources).expect("sources dir");
    let _sock = UnixListener::bind(sources.join("sock")).expect("bind socket");
    let sock_err = review_state::source_digests(case.path()).expect_err("socket in sources");
    assert!(
        sock_err
            .to_string()
            .contains("not a regular file or folder"),
        "{sock_err}"
    );
    drop(_sock);
    fs::remove_file(sources.join("sock")).expect("remove socket");

    fs::write(sources.join(OsString::from_vec(vec![0xff])), "x").expect("write non-utf8");
    let utf8_err = review_state::source_digests(case.path()).expect_err("non-utf8 source");
    assert!(utf8_err.to_string().contains("not Unicode"), "{utf8_err}");
}

#[test]
fn serve_mcp_handles_blank_lines_missing_params_arguments_non_file_and_oversize_eof() {
    assert!(serve_mcp::cli([OsString::from("--unknown")].into_iter()).is_err());

    let root = tempfile::tempdir().expect("tempdir");
    write_skill(
        root.path(),
        "alpha",
        "---\nname: alpha\ndescription: Fabricated skill.\n---\nBody.\n",
        None,
    );
    fs::create_dir(root.path().join(".claude/skills/alpha/sources.json")).expect("dir sources");
    let lines = [
        "",
        r#"{"jsonrpc":"2.0","id":1,"method":"server/discover"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"initialize","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#,
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"list_skills"}}"#,
        r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"get_skill","arguments":{"name":"alpha"}}}"#,
    ];
    let payload = lines.join("\n") + "\n";
    let (code, replies) = mcp_raw(root.path(), payload.as_bytes());
    assert_eq!(code, Some(0));
    assert_eq!(replies.len(), 6);
    assert_eq!(replies[1]["error"]["code"], -32602);
    assert_eq!(replies[3]["error"]["code"], -32602);
    assert_eq!(replies[4]["result"]["isError"], false);
    assert_eq!(replies[5]["result"]["isError"], true);

    let oversize_no_newline = vec![b'a'; (1 << 20) + 32_768];
    let (over_code, over_replies) = mcp_raw(root.path(), &oversize_no_newline);
    assert_eq!(over_code, Some(0));
    assert_eq!(over_replies.len(), 1);
    assert_eq!(over_replies[0]["error"]["code"], -32600);
}

#[cfg(unix)]
#[test]
fn serve_mcp_unix_handles_enotdir_claude_and_non_utf8_reference_name() {
    use std::os::unix::ffi::OsStringExt;

    let bad_root = tempfile::tempdir().expect("tempdir");
    fs::write(bad_root.path().join(".claude"), "not a dir").expect("file at .claude");
    let (code, _) = mcp_raw(bad_root.path(), b"");
    assert_eq!(code, Some(1));

    let root = tempfile::tempdir().expect("tempdir");
    write_skill(
        root.path(),
        "alpha",
        "---\nname: alpha\ndescription: Fabricated skill.\n---\nBody.\n",
        None,
    );
    let refs = root.path().join(".claude/skills/alpha/references");
    fs::create_dir_all(&refs).expect("refs dir");
    fs::write(refs.join(OsString::from_vec(vec![0xff])), "x").expect("non-utf8 ref");
    let payload = concat!(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"get_skill","arguments":{"name":"alpha"}}}"#,
        "\n",
    );
    let (ok_code, replies) = mcp_raw(root.path(), payload.as_bytes());
    assert_eq!(ok_code, Some(0));
    assert_eq!(replies[1]["result"]["isError"], true);
}
