// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use std::{fs, path::Path, process::Command};
use tempfile::{TempDir, tempdir};

const OLD_VERSION: &str = "2.3.6";
const NEW_VERSION: &str = "2.3.7";
const OLD_COMMIT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const NEW_COMMIT: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const OLD_SHA: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
const NEW_SHA: &str = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
const OTHER_COMMIT: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .expect("run git");
    assert!(
        output.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
}

fn write_bytes(root: &Path, rel: &str, bytes: &[u8]) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::write(path, bytes).expect("write fixture");
}

fn commit_all(root: &Path, message: &str) {
    git(root, &["add", "-A"]);
    git(
        root,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "--no-verify",
            "-qm",
            message,
        ],
    );
}

fn sample_repo() -> TempDir {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    git(root, &["init", "-q"]);
    git(root, &["config", "core.autocrlf", "false"]);

    write_bytes(
        root,
        ".github/workflows/verify.yml",
        format!(
            "jobs:\r\n  verify:\r\n    env:\r\n      CALCULATORS_VERSION: \"{OLD_VERSION}\"\r\n      CALCULATORS_SHA256: \"{OLD_SHA}\"\r\n"
        )
        .as_bytes(),
    );
    write_bytes(
        root,
        ".claude/skills/alpha/SKILL.md",
        format!(
            "Use v{OLD_VERSION} and `{OLD_VERSION}`.\n\
             [src](https://github.com/ryanduguid/australian-accounting/tree/{OLD_COMMIT}/packages/australian-tax-calculators)\n\
             Leave 12.3.6 and 2.3.60 alone.\n\
             Digest: {OLD_SHA}\n"
        )
        .as_bytes(),
    );
    write_bytes(
        root,
        "tests/test_calc.py",
        format!("PIN = \"{OLD_VERSION}\"\r\nCOMMIT = \"{OLD_COMMIT}\"\r\n").as_bytes(),
    );
    write_bytes(
        root,
        "docs/history.md",
        format!(
            "Recorded on {OLD_VERSION} at commit {OLD_COMMIT}.\n\
             Old digest: {OLD_SHA}\n"
        )
        .as_bytes(),
    );
    write_bytes(
        root,
        "RELEASE_NOTES.md",
        format!("Released {OLD_VERSION} ({OLD_COMMIT}) {OLD_SHA}\n").as_bytes(),
    );
    write_bytes(root, "assets/icon.png", &[0x89, b'P', b'N', b'G', 0, 1, 2]);
    write_bytes(
        root,
        "assets/banner.svg",
        format!("<svg>{OLD_VERSION} {OLD_COMMIT} {OLD_SHA}</svg>\n").as_bytes(),
    );
    write_bytes(
        root,
        "data/blob.bin",
        format!("head\0{OLD_COMMIT}\0{OLD_SHA}\0{OLD_VERSION}").as_bytes(),
    );

    commit_all(root, "initial fixture");
    dir
}

fn run_repin(root: &Path, version: &str, commit: &str, sha: &str) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_accounting-skills"))
        .args([
            "repin",
            "--root",
            root.to_str().expect("utf-8 root"),
            "--calculators",
            version,
            "--calculators-commit",
            commit,
            "--linux-sha256",
            sha,
        ])
        .output()
        .expect("run accounting-skills repin")
}

#[test]
fn repins_scoped_files_preserves_exclusions_and_line_endings() {
    let repo = sample_repo();
    let root = repo.path();
    let png_before = fs::read(root.join("assets/icon.png")).unwrap();
    let svg_before = fs::read(root.join("assets/banner.svg")).unwrap();
    let bin_before = fs::read(root.join("data/blob.bin")).unwrap();
    let notes_before = fs::read(root.join("RELEASE_NOTES.md")).unwrap();

    let output = run_repin(root, NEW_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let workflow = fs::read_to_string(root.join(".github/workflows/verify.yml")).unwrap();
    assert_eq!(
        workflow,
        format!(
            "jobs:\r\n  verify:\r\n    env:\r\n      CALCULATORS_VERSION: \"{NEW_VERSION}\"\r\n      CALCULATORS_SHA256: \"{NEW_SHA}\"\r\n"
        )
    );

    let skill = fs::read_to_string(root.join(".claude/skills/alpha/SKILL.md")).unwrap();
    assert!(!skill.contains('\r'), "LF file must remain LF");
    assert_eq!(
        skill,
        format!(
            "Use v{NEW_VERSION} and `{NEW_VERSION}`.\n\
             [src](https://github.com/ryanduguid/australian-accounting/tree/{NEW_COMMIT}/packages/australian-tax-calculators)\n\
             Leave 12.3.6 and 2.3.60 alone.\n\
             Digest: {NEW_SHA}\n"
        )
    );

    let test_file = fs::read_to_string(root.join("tests/test_calc.py")).unwrap();
    assert_eq!(
        test_file,
        format!("PIN = \"{NEW_VERSION}\"\r\nCOMMIT = \"{NEW_COMMIT}\"\r\n")
    );

    let docs = fs::read_to_string(root.join("docs/history.md")).unwrap();
    assert!(!docs.contains('\r'), "LF file must remain LF");
    assert_eq!(
        docs,
        format!(
            "Recorded on {OLD_VERSION} at commit {NEW_COMMIT}.\n\
             Old digest: {NEW_SHA}\n"
        )
    );

    assert_eq!(
        fs::read(root.join("RELEASE_NOTES.md")).unwrap(),
        notes_before
    );
    assert_eq!(fs::read(root.join("assets/icon.png")).unwrap(), png_before);
    assert_eq!(
        fs::read(root.join("assets/banner.svg")).unwrap(),
        svg_before
    );
    assert_eq!(fs::read(root.join("data/blob.bin")).unwrap(), bin_before);

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(&format!("docs/history.md:1:Recorded on {OLD_VERSION}")));
    assert!(stdout.contains(&format!("RELEASE_NOTES.md:1:Released {OLD_VERSION}")));
}

#[test]
fn refuses_bad_inputs_and_changes_nothing() {
    let repo = sample_repo();
    let root = repo.path();

    let bad_commit_len = run_repin(root, NEW_VERSION, "aaaa", NEW_SHA);
    assert!(!bad_commit_len.status.success());

    let upper_commit = "A".repeat(40);
    let bad_commit_case = run_repin(root, NEW_VERSION, &upper_commit, NEW_SHA);
    assert!(!bad_commit_case.status.success());

    let bad_sha_len = run_repin(root, NEW_VERSION, NEW_COMMIT, "bbbb");
    assert!(!bad_sha_len.status.success());

    let upper_sha = "B".repeat(64);
    let bad_sha_case = run_repin(root, NEW_VERSION, NEW_COMMIT, &upper_sha);
    assert!(!bad_sha_case.status.success());

    for bad_version in ["v2.3.7", "2.3", "2.3.7.1", "2.3.7-rc1", "2.a.7", ""] {
        let out = run_repin(root, bad_version, NEW_COMMIT, NEW_SHA);
        assert!(
            !out.status.success(),
            "should reject version '{bad_version}'"
        );
    }

    let same_version = run_repin(root, OLD_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(!same_version.status.success());

    let status = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(status.stdout.is_empty(), "working tree must stay clean");
}

#[test]
fn refuses_dirty_working_tree() {
    let repo = sample_repo();
    let root = repo.path();
    write_bytes(root, "untracked.txt", b"dirty\n");

    let out = run_repin(root, NEW_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("not clean"), "stderr: {stderr}");

    let workflow = fs::read_to_string(root.join(".github/workflows/verify.yml")).unwrap();
    assert!(workflow.contains(OLD_VERSION));
}

#[test]
fn refuses_multiple_skill_commits() {
    let repo = sample_repo();
    let root = repo.path();
    write_bytes(
        root,
        ".claude/skills/beta/SKILL.md",
        format!(
            "[src](https://github.com/ryanduguid/australian-accounting/tree/{OTHER_COMMIT}/packages/australian-tax-calculators)\n"
        )
        .as_bytes(),
    );
    commit_all(root, "add second commit link");

    let out = run_repin(root, NEW_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("multiple calculators commits"),
        "stderr: {stderr}"
    );

    let workflow = fs::read_to_string(root.join(".github/workflows/verify.yml")).unwrap();
    assert!(workflow.contains(OLD_VERSION));
}

#[test]
fn refuses_zero_skill_commits() {
    let repo = sample_repo();
    let root = repo.path();
    write_bytes(
        root,
        ".claude/skills/alpha/SKILL.md",
        format!("Use {OLD_VERSION} without a link.\n").as_bytes(),
    );
    commit_all(root, "remove commit link");

    let out = run_repin(root, NEW_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("no calculators commit link"),
        "stderr: {stderr}"
    );
}
