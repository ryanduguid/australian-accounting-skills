// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use accounting_skills::{plugin_dist, plugin_evals, source_passages, source_refresh, trial};
use serde_json::{Value, json};
use std::{ffi::OsString, fs, path::Path, process::Command, sync::OnceLock};

const SNAP_URL: &str = "https://www.ato.gov.au/fabricated-diff";

fn git(root: &Path, args: &[&str]) {
    static LOCAL_ENV: OnceLock<Vec<String>> = OnceLock::new();
    let local_env = LOCAL_ENV.get_or_init(|| {
        let output = Command::new("git")
            .args(["rev-parse", "--local-env-vars"])
            .output()
            .expect("git local env vars");
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout)
            .expect("utf-8 env list")
            .lines()
            .map(str::to_owned)
            .collect()
    });
    let mut command = Command::new("git");
    for name in local_env {
        command.env_remove(name);
    }
    let output = command
        .args(args)
        .current_dir(root)
        .output()
        .expect("run git");
    assert!(output.status.success(), "{args:?}: {output:?}");
}

fn commit_all(root: &Path, files: &[(&str, &[u8])]) {
    for (path, bytes) in files {
        let target = root.join(path);
        fs::create_dir_all(target.parent().expect("parent dir")).expect("create dirs");
        fs::write(target, bytes).expect("write fixture");
    }
    git(root, &["init", "-q"]);
    git(root, &["add", "--all"]);
    git(
        root,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "--no-verify",
            "-m",
            "Fixture",
        ],
    );
}

fn snapshot(text: &str) -> Value {
    json!({
        "url": SNAP_URL,
        "final_url": SNAP_URL,
        "available": true,
        "text_truncated": false,
        "source_digest": "a".repeat(64),
        "text": text,
        "text_sha256": source_refresh::content_digest(text),
    })
}

fn eval_fixture(root: &Path) {
    let card = "---\nid: x\nsynthetic: true\ntarget_skills: [alpha]\n---\n\
                ## Task\n\nDo it.\n\n## Required checks\n\n- Check.\n\n\
                ## Must not do\n\n- Nothing.\n\n\
                ## Source-verification and reviewer boundary\n\nNone.\n";
    let routing = "- id: payroll\n  skill: alpha\n  not: []\n  prompt: Synthetic.\n";
    commit_all(
        root,
        &[
            (".claude-plugin/plugin.json", b"{}\n"),
            (".claude/skills/alpha/SKILL.md", b"# Alpha\n"),
            (".claude/rules/rule.md", b"Rule.\n"),
            ("DISCLAIMER.md", b"Disclaimer.\n"),
            ("LICENSE", b"Apache-2.0\n"),
            ("validation/cases/x.md", card.as_bytes()),
            ("validation/routing-cases.yaml", routing.as_bytes()),
        ],
    );
}

#[test]
fn trial_cli_help_and_directory_card_rejection() {
    assert_eq!(
        trial::cli([OsString::from("--help")].into_iter()).expect("trial help"),
        0
    );
    let root = tempfile::tempdir().expect("tempdir");
    let outside = tempfile::tempdir().expect("outside tempdir");
    fs::create_dir_all(root.path().join("validation/cases/example.md")).expect("dir card");
    let err = trial::prepare(
        "example",
        &outside.path().join("out"),
        "model",
        "runtime",
        root.path(),
    )
    .expect_err("directory card must fail");
    assert!(
        err.to_string().contains("expected regular trial card"),
        "{err}"
    );
}

#[cfg(unix)]
#[test]
fn trial_unix_refuses_socket_in_skill_and_non_utf8_model() {
    use std::os::unix::{ffi::OsStringExt, net::UnixListener};

    let err = trial::cli([OsString::from("--model"), OsString::from_vec(vec![0xff])].into_iter())
        .expect_err("non-utf8 model must fail");
    assert!(
        err.to_string().contains("metadata must be Unicode"),
        "{err}"
    );

    let root = tempfile::tempdir().expect("tempdir");
    let outside = tempfile::tempdir().expect("outside tempdir");
    let card = "---\nid: example\nsynthetic: true\ntarget_skills: [example]\n---\n\
                ## Scenario\n\nA\n\n## Task\n\nB\n\n## Synthetic inputs\n\nC\n\n\
                ## Deliberately unavailable evidence\n\nD\n";
    fs::create_dir_all(root.path().join("validation/cases")).expect("cases dir");
    fs::write(root.path().join("validation/cases/example.md"), card).expect("write card");
    let skill_dir = root.path().join(".claude/skills/example");
    fs::create_dir_all(&skill_dir).expect("skill dir");
    fs::write(skill_dir.join("SKILL.md"), "# Example\n").expect("write skill");
    let _socket = UnixListener::bind(skill_dir.join("sock")).expect("bind unix socket");
    let sock_err = trial::prepare(
        "example",
        &outside.path().join("out"),
        "m",
        "r",
        root.path(),
    )
    .expect_err("socket in skill must fail");
    assert!(
        sock_err
            .to_string()
            .contains("only regular files and directories"),
        "{sock_err}"
    );
}

#[test]
fn plugin_dist_cli_builds_valid_tree_and_resolves_dot_links() {
    let root = tempfile::tempdir().expect("tempdir");
    let manifest = br#"{"name":"fixture","version":"1.0.0","skills":"./.claude/skills","commands":"./commands"}"#;
    commit_all(
        root.path(),
        &[
            (".claude-plugin/plugin.json", manifest),
            (".claude-plugin/icon.png", b"\x89PNG\r\n\x1a\n"),
            (".claude/skills/alpha/SKILL.md", b"# Alpha\n"),
            ("commands/run.md", b"# Run\n"),
            ("DISCLAIMER.md", b"Disclaimer\n"),
            ("LICENSE", b"Apache-2.0\n"),
            ("NOTICE", b"Notice\n"),
            ("PRIVACY.md", b"Privacy\n"),
            ("SECURITY.md", b"Security\n"),
            (
                "tools/accounting-skills/src/plugin_dist/wording.json",
                b"[]",
            ),
            (
                "docs/plugin-directory-readme.md",
                b"See [disclaimer](./DISCLAIMER.md).\n",
            ),
        ],
    );
    let out = tempfile::tempdir().expect("out tempdir");
    let dest = out.path().join("dist");
    let code = plugin_dist::cli(
        [
            dest.clone().into_os_string(),
            OsString::from("--root"),
            root.path().as_os_str().to_owned(),
        ]
        .into_iter(),
    )
    .expect("plugin_dist cli");
    assert_eq!(code, 0);
    assert!(dest.join("README.md").is_file());
}

#[test]
fn plugin_evals_cli_help_max_turns_and_duplicate_case_rejection() {
    assert_eq!(
        plugin_evals::cli([OsString::from("--help")].into_iter()).expect("evals help"),
        0
    );
    let root = tempfile::tempdir().expect("tempdir");
    let out = tempfile::tempdir().expect("out tempdir");
    eval_fixture(root.path());
    let dest = out.path().join("evals-out");
    let code = plugin_evals::cli(
        [
            dest.into_os_string(),
            OsString::from("--max-turns"),
            OsString::from("5"),
            OsString::from("--root"),
            root.path().as_os_str().to_owned(),
        ]
        .into_iter(),
    )
    .expect("plugin_evals cli");
    assert_eq!(code, 0);

    let dup_routing = "- id: payroll\n  skill: alpha\n  not: []\n  prompt: One.\n\
                       - id: payroll\n  skill: alpha\n  not: []\n  prompt: Two.\n";
    fs::write(
        root.path().join("validation/routing-cases.yaml"),
        dup_routing,
    )
    .expect("write duplicate routing");
    let err = plugin_evals::build(&out.path().join("dup-out"), 1, 12, root.path(), None)
        .expect_err("duplicate eval case must fail");
    assert!(err.to_string().contains("duplicate eval case"), "{err}");
}

#[cfg(unix)]
#[test]
fn plugin_evals_unix_refuses_socket_and_non_utf8_changed_since() {
    use std::os::unix::{ffi::OsStringExt, net::UnixListener};

    let code = plugin_evals::cli(
        [
            OsString::from("--changed-since"),
            OsString::from_vec(vec![0xff]),
        ]
        .into_iter(),
    )
    .expect("non-utf8 changed-since returns usage code");
    assert_eq!(code, 2);

    let root = tempfile::tempdir().expect("tempdir");
    let out = tempfile::tempdir().expect("out tempdir");
    eval_fixture(root.path());
    let _socket = UnixListener::bind(root.path().join(".claude/skills/alpha/sock"))
        .expect("bind unix socket");
    let err = plugin_evals::build(&out.path().join("sock-out"), 1, 12, root.path(), None)
        .expect_err("socket in plugin must fail");
    assert!(
        err.to_string().contains("regular files or directories"),
        "{err}"
    );
}

#[test]
fn passage_diff_covers_empty_insert_and_delete_cases() {
    let empty = source_passages::compare(&snapshot(""), &snapshot("")).expect("empty diff");
    assert_eq!(empty["passage_diff"], json!([]));

    let inserted = source_passages::compare(&snapshot(""), &snapshot("added")).expect("insert");
    let ins_lines = inserted["passage_diff"].as_array().expect("diff array");
    assert!(ins_lines.iter().any(|l| l == "@@ -0,0 +1 @@"));
    assert!(ins_lines.iter().any(|l| l == "+added"));

    let deleted =
        source_passages::compare(&snapshot("A\nDEL\nB"), &snapshot("A\nB")).expect("delete");
    assert!(
        deleted["passage_diff"]
            .as_array()
            .expect("diff array")
            .iter()
            .any(|l| l == "-DEL")
    );

    let mid_insert =
        source_passages::compare(&snapshot("A\nB"), &snapshot("A\nX\nB")).expect("middle insert");
    assert!(
        mid_insert["passage_diff"]
            .as_array()
            .expect("diff array")
            .iter()
            .any(|l| l == "+X")
    );
}

#[test]
fn passage_diff_covers_subproblems_and_split_groups() {
    let subproblems = source_passages::compare(
        &snapshot("X\nM1\nM2\nM3\nX\nY"),
        &snapshot("X\nZ\nM1\nM2\nM3\nX"),
    )
    .expect("subproblem diff");
    assert!(
        !subproblems["passage_diff"]
            .as_array()
            .expect("arr")
            .is_empty()
    );

    let two_hunks = source_passages::compare(
        &snapshot("old1\nc1\nc2\nc3\nc4\nc5\nold2"),
        &snapshot("new1\nc1\nc2\nc3\nc4\nc5\nnew2"),
    )
    .expect("split groups diff");
    let hunk_count = two_hunks["passage_diff"]
        .as_array()
        .expect("arr")
        .iter()
        .filter(|l| l.as_str().is_some_and(|s| s.starts_with("@@")))
        .count();
    assert_eq!(hunk_count, 2);
}

#[test]
fn passage_diff_extends_match_backward_across_popular_lines() {
    let mut a_lines = vec![
        "DIFF_A".to_owned(),
        "POP".to_owned(),
        "UNIQUE".to_owned(),
        "POP".to_owned(),
        "POP".to_owned(),
        "POP".to_owned(),
        "POP".to_owned(),
        "POP".to_owned(),
    ];
    let mut b_lines = vec![
        "DIFF_B".to_owned(),
        "POP".to_owned(),
        "UNIQUE".to_owned(),
        "POP".to_owned(),
        "POP".to_owned(),
        "POP".to_owned(),
        "POP".to_owned(),
        "POP".to_owned(),
    ];
    for idx in 8..200 {
        a_lines.push(format!("a-{idx}"));
        b_lines.push(format!("b-{idx}"));
    }
    let result = source_passages::compare(
        &snapshot(&a_lines.join("\n")),
        &snapshot(&b_lines.join("\n")),
    )
    .expect("popular diff");
    let lines = result["passage_diff"].as_array().expect("diff array");
    assert!(lines.iter().any(|l| l == " POP"), "{lines:?}");

    // Exercise j < blo in longest() on a right-side subproblem with repeated line "R".
    let sub = source_passages::compare(
        &snapshot("R\nM1\nM2\nM3\nA\nR\n"),
        &snapshot("R\nM1\nM2\nM3\nB\nR\n"),
    )
    .expect("subproblem diff");
    assert_eq!(sub["status"], "different");
}
