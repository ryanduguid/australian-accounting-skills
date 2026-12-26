// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use accounting_skills::{
    discover_skills, last_changed, rendered_with_page, replace_file, skill_zips, source_evidence,
    statement_check, sweep,
};
use serde_json::json;
use std::{
    ffi::OsString,
    fs,
    path::Path,
    process::{Command, Output},
    sync::OnceLock,
};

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

fn commit_fixture(root: &Path, files: &[(&str, &[u8])]) {
    for (path, bytes) in files {
        let target = root.join(path);
        fs::create_dir_all(target.parent().expect("parent dir")).expect("create dirs");
        fs::write(target, bytes).expect("write fixture file");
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

fn run_bin(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_accounting-skills"))
        .args(args)
        .output()
        .expect("run accounting-skills binary")
}

#[test]
fn main_dispatches_remaining_subcommands_usage_and_default_coverage_print() {
    assert_eq!(
        run_bin(&["source-passages", "--help"]).status.code(),
        Some(0)
    );
    assert_eq!(
        run_bin(&["source-refresh", "--help"]).status.code(),
        Some(0)
    );
    assert_eq!(
        run_bin(&["last-changed", "--unknown"]).status.code(),
        Some(1)
    );
    assert_eq!(
        run_bin(&["check-accuracy", "--unknown"]).status.code(),
        Some(1)
    );
    let unknown_cmd = run_bin(&["unknown-subcommand"]);
    assert_eq!(unknown_cmd.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&unknown_cmd.stderr).contains("usage:"));
    let unknown_arg = run_bin(&["build-coverage", "--unknown"]);
    assert_eq!(unknown_arg.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&unknown_arg.stderr).contains("unknown argument"));

    let root = tempfile::tempdir().expect("tempdir");
    let print_only = run_bin(&[
        "build-coverage",
        "--root",
        root.path().to_str().expect("utf-8 root"),
    ]);
    assert_eq!(print_only.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&print_only.stdout).contains("schema_version"));
}

#[test]
fn last_changed_write_surfaces_replace_file_error_when_target_is_directory() {
    let root = tempfile::tempdir().expect("tempdir");
    commit_fixture(
        root.path(),
        &[(".claude/skills/alpha/SKILL.md", b"# Alpha\n")],
    );
    fs::create_dir_all(root.path().join("docs/skill-last-changed.md")).expect("dir at output");
    let error = last_changed::cli(
        [
            OsString::from("--root"),
            root.path().as_os_str().to_owned(),
            OsString::from("--write"),
        ]
        .into_iter(),
    )
    .expect_err("writing over directory must fail");
    assert!(error.to_string().contains("regular file"), "{error}");
}

#[test]
fn skill_zips_refuses_stray_skill_file_and_directory_licence() {
    let stray = tempfile::tempdir().expect("tempdir");
    commit_fixture(
        stray.path(),
        &[
            (".claude/skills/stray.txt", b"stray\n"),
            ("LICENSE", b"Apache\n"),
            ("NOTICE", b"Notice\n"),
        ],
    );
    let stray_err = skill_zips::skills(stray.path()).expect_err("stray file must fail");
    assert!(
        stray_err.to_string().contains("not inside a skill folder"),
        "{stray_err}"
    );

    let dir_lic = tempfile::tempdir().expect("tempdir");
    commit_fixture(
        dir_lic.path(),
        &[
            (".claude/skills/alpha/SKILL.md", b"# Alpha\n"),
            ("LICENSE/nested.txt", b"not a file\n"),
            ("NOTICE", b"Notice\n"),
        ],
    );
    let out = tempfile::tempdir().expect("tempdir");
    let lic_err = skill_zips::build(dir_lic.path(), &out.path().join("zips"))
        .expect_err("directory LICENSE must fail");
    assert!(
        lic_err
            .to_string()
            .contains("LICENSE and NOTICE must be files"),
        "{lic_err}"
    );
}

#[test]
fn statement_check_refuses_bad_posted_date_reversed_period_and_out_of_order_statements() {
    let dir = tempfile::tempdir().expect("tempdir");
    let run_json = |name: &str, value: serde_json::Value| {
        let path = dir.path().join(name);
        fs::write(&path, value.to_string()).expect("write json");
        statement_check::cli([path.into_os_string()].into_iter())
            .expect_err("invalid statement must fail")
            .to_string()
    };

    let bad_posted = json!({
        "direction": "deposit",
        "statements": [{
            "id": "S1", "period_start": "2026-01-01", "period_end": "2026-01-31",
            "opening": "0.00", "closing": "10.00",
            "pages": [{"page": "1", "lines": [{
                "line": "1", "date": "2026-01-02", "posted": "bad-date",
                "credit": "10.00", "sign_from": "column"
            }]}]
        }]
    });
    assert!(run_json("posted.json", bad_posted).contains("posted"));

    let reversed = json!({
        "direction": "deposit",
        "statements": [{
            "id": "S1", "period_start": "2026-02-01", "period_end": "2026-01-31",
            "opening": "0.00", "closing": "0.00", "pages": []
        }]
    });
    assert!(run_json("rev.json", reversed).contains("period_end is before period_start"));

    let unordered = json!({
        "direction": "deposit",
        "statements": [
            {"id": "S1", "period_start": "2026-02-01", "period_end": "2026-02-28",
             "opening": "0.00", "closing": "0.00", "pages": []},
            {"id": "S2", "period_start": "2026-01-01", "period_end": "2026-01-31",
             "opening": "0.00", "closing": "0.00", "pages": []}
        ]
    });
    assert!(run_json("order.json", unordered).contains("statements must be in period order"));
}

#[test]
fn sweep_cli_refuses_unknown_option_and_unix_resolves_relative_symlink() {
    let err = sweep::cli(["--unknown", "val"].map(OsString::from).into_iter())
        .expect_err("unknown sweep option must fail");
    assert!(
        err.to_string().contains("unknown sweep-outcome option"),
        "{err}"
    );

    #[cfg(unix)]
    {
        let dir = tempfile::tempdir().expect("tempdir");
        let report = "# Primary source sweep\n\n\
                      Swept 1 records over 1 distinct pages at 2026-09-20 19:00 UTC.\n\
                      - changed: 0\n- missing: 0\n- unreadable: 0\n- review-due: 0\n\
                      - baseline-required: 0\n- blocked: 0\n- unreachable: 0\n- client-rendered: 0\n";
        fs::write(dir.path().join("real.md"), report).expect("write report");
        let link = dir.path().join("link.md");
        std::os::unix::fs::symlink("real.md", &link).expect("relative symlink");
        let result = sweep::outcome(0, &link, "2026-09-20T19:00:05Z", dir.path())
            .expect("relative symlink within root");
        assert_eq!(result.name, "clean");
    }
}

#[test]
fn lib_replace_file_git_missing_dir_discover_and_source_evidence_edges() {
    let dir = tempfile::tempdir().expect("tempdir");
    assert!(replace_file(dir.path(), "x").is_err());
    assert!(replace_file(&dir.path().join("missing/file.txt"), "x").is_err());
    assert!(
        last_changed::cli(
            [
                OsString::from("--root"),
                dir.path().join("no-such-dir").into_os_string(),
            ]
            .into_iter()
        )
        .is_err()
    );

    fs::create_dir_all(dir.path().join(".claude/skills/not-a-skill")).expect("empty skill dir");
    fs::create_dir_all(dir.path().join(".claude/skills/alpha")).expect("alpha dir");
    fs::write(
        dir.path().join(".claude/skills/alpha/SKILL.md"),
        "# Alpha\n",
    )
    .expect("write skill");
    assert_eq!(discover_skills(dir.path()).expect("discover"), ["alpha"]);

    assert!(source_evidence(dir.path(), "../escape").is_err());
    assert!(source_evidence(dir.path(), "..").is_err());
    fs::write(dir.path().join(".claude/skills/alpha/sources.json"), "{}").expect("empty sources");
    let evidence = source_evidence(dir.path(), "alpha").expect("missing sources array");
    let json = serde_json::to_value(&evidence).expect("serialize");
    assert_eq!(json["indexed"], 0);
}

#[test]
fn lib_verification_page_handles_zero_sources_legacy_pass_and_bad_card_stem() {
    let dir = tempfile::tempdir().expect("tempdir");
    fs::create_dir_all(dir.path().join(".claude/skills/alpha")).expect("skill dir");
    fs::write(
        dir.path().join(".claude/skills/alpha/SKILL.md"),
        "# Alpha\n",
    )
    .expect("write skill");
    fs::create_dir_all(dir.path().join("validation/results")).expect("results dir");
    fs::write(
        dir.path().join("validation/results/legacy.json"),
        r#"{"results":{"card-a":"pass"}}"#,
    )
    .expect("legacy result");
    let (_, page) = rendered_with_page(dir.path()).expect("render page");
    assert!(page.contains("They record no fail."), "{page}");
    assert!(page.contains("| 0 | none |"), "{page}");

    fs::create_dir_all(dir.path().join("validation/cases")).expect("cases dir");
    fs::write(
        dir.path().join("validation/cases/...md"),
        "---\n- alpha\n---\n",
    )
    .expect("card");
    let zero_hash = "0".repeat(64);
    let confirmed = json!({
        "status": "confirmed",
        "results": {"..": "pass"},
        "provenance": {"..": {"rubric_sha256": zero_hash}},
    });
    fs::write(
        dir.path().join("validation/results/confirmed.json"),
        confirmed.to_string(),
    )
    .expect("confirmed result");
    let err = rendered_with_page(dir.path()).expect_err("dotdot card stem must fail");
    assert!(err.to_string().contains("card path escapes"), "{err}");
}

#[test]
fn case_targets_ignore_backups_of_markdown_cards() {
    let dir = tempfile::tempdir().unwrap();
    let cases = dir.path().join("validation/cases");
    fs::create_dir_all(&cases).unwrap();
    let card = "---\ntarget_skills:\n  - month-end-close\n---\n";
    for file in ["close.md", "copy.md.bak"] {
        fs::write(cases.join(file), card).unwrap();
    }
    let targets = accounting_skills::case_targets(dir.path()).unwrap();
    assert_eq!(targets["month-end-close"], ["close"]);
}

#[test]
fn missing_root_allows_normal_children_but_rejects_empty_and_parent_paths() {
    use accounting_skills::{canonical_root, within_root};

    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("uncreated");
    assert_eq!(canonical_root(&root).unwrap(), root);
    assert_eq!(
        within_root(&root, Path::new("docs/report")).unwrap(),
        root.join("docs/report")
    );
    for relative in ["", "../outside", "docs/../other"] {
        assert!(within_root(&root, Path::new(relative)).is_err());
    }
}

#[cfg(unix)]
#[test]
fn lib_unix_canonical_within_root_and_source_evidence_symlink_errors() {
    use accounting_skills::{canonical_root, within_root};
    use std::os::unix::fs::symlink;

    let root = tempfile::tempdir().expect("tempdir");
    let outside = tempfile::tempdir().expect("outside tempdir");
    let plain = root.path().join("plain");
    fs::write(&plain, "x").expect("write plain");
    assert!(canonical_root(&plain.join("child")).is_err());
    assert!(within_root(root.path(), Path::new("plain/child")).is_err());

    symlink(&plain, root.path().join("link")).expect("internal symlink");
    let link_err = within_root(root.path(), Path::new("link")).expect_err("final link refused");
    assert!(link_err.to_string().contains("regular file"), "{link_err}");

    let alpha = root.path().join(".claude/skills/alpha");
    fs::create_dir_all(&alpha).expect("alpha dir");
    let out_file = outside.path().join("ext.json");
    fs::write(&out_file, "{}").expect("outside file");
    symlink(&out_file, alpha.join("sources.exempt.json")).expect("outside exempt link");
    assert!(source_evidence(root.path(), "alpha").is_err());
    fs::remove_file(alpha.join("sources.exempt.json")).expect("remove exempt link");
    symlink("sources.exempt.json", alpha.join("sources.exempt.json")).expect("exempt loop");
    assert!(source_evidence(root.path(), "alpha").is_err());
    fs::remove_file(alpha.join("sources.exempt.json")).expect("remove exempt loop");

    symlink(&out_file, alpha.join("sources.json")).expect("outside sources link");
    assert!(source_evidence(root.path(), "alpha").is_err());
    fs::remove_file(alpha.join("sources.json")).expect("remove sources link");
    symlink("sources.json", alpha.join("sources.json")).expect("sources loop");
    assert!(source_evidence(root.path(), "alpha").is_err());
}

#[cfg(unix)]
#[test]
fn lib_git_refuses_non_utf8_output_from_ls_tree() {
    use std::os::unix::ffi::OsStringExt;

    let root = tempfile::tempdir().expect("tempdir");
    let folder = root.path().join(".claude/skills/alpha");
    fs::create_dir_all(&folder).expect("create skill dir");
    fs::write(folder.join("SKILL.md"), "# Alpha\n").expect("write skill");
    fs::write(folder.join(OsString::from_vec(vec![0xff])), "bad\n").expect("write non-utf8");
    git(root.path(), &["init", "-q"]);
    git(root.path(), &["add", "--all"]);
    git(
        root.path(),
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
    let err = skill_zips::skills(root.path()).expect_err("non-utf8 git ls-tree must fail");
    assert!(err.to_string().contains("not UTF-8"), "{err}");
}
