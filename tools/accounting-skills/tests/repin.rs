// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use std::fs;
use std::path::Path;
use std::process::Command;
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
            "jobs:\r\n  verify:\r\n    env:\r\n      CALCULATORS_VERSION_NOTE: ignored\r\n      CALCULATORS_VERSION: \"{OLD_VERSION}\"\r\n      CALCULATORS_SHA256: \"{OLD_SHA}\"\r\n"
        )
        .as_bytes(),
    );
    write_bytes(
        root,
        ".claude/skills/alpha/SKILL.md",
        format!(
            "Use v{OLD_VERSION}, `{OLD_VERSION}` and {OLD_VERSION}.\n\
             [src](https://github.com/ryanduguid/australian-accounting/tree/{OLD_COMMIT}/packages/australian-tax-calculators)\n\
             [main](https://github.com/ryanduguid/australian-accounting/tree/main/packages/australian-tax-calculators)\n\
             [extra](https://github.com/ryanduguid/australian-accounting/tree/{OLD_COMMIT}/packages/australian-tax-calculators-extra)\n\
             Leave 12.3.6, 2.3.60, 1.2.3.6 and 2.3.6.1 alone.\n\
             Digest: {OLD_SHA}\n"
        )
        .as_bytes(),
    );
    write_bytes(
        root,
        ".claude/skills/alpha/icon.png",
        &[0x89, b'P', b'N', b'G', 0, 1, 2],
    );
    write_bytes(
        root,
        "tests/sub/test_calc.py",
        format!("PIN = \"{OLD_VERSION}\"\r\nCOMMIT = \"{OLD_COMMIT}\"\r\n").as_bytes(),
    );
    write_bytes(
        root,
        "docs/sub/history.md",
        format!(
            "Recorded on {OLD_VERSION} at commit {OLD_COMMIT}.\n\
             Old digest: {OLD_SHA}\n"
        )
        .as_bytes(),
    );
    write_bytes(
        root,
        "docs/no_newline.md",
        format!("commit={OLD_COMMIT}").as_bytes(),
    );
    write_bytes(
        root,
        "README.md",
        format!("Version {OLD_VERSION} commit {OLD_COMMIT} digest {OLD_SHA}\n").as_bytes(),
    );
    write_bytes(
        root,
        "RELEASE_NOTES.md",
        format!("Released {OLD_VERSION} ({OLD_COMMIT}) {OLD_SHA}\n").as_bytes(),
    );
    write_bytes(
        root,
        "docs/RELEASE_NOTES.md",
        format!("Nested release {OLD_VERSION} ({OLD_COMMIT}) {OLD_SHA}\n").as_bytes(),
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
    write_bytes(
        root,
        "data/latin1.txt",
        &[0xff, 0xfe, b' ', b'2', b'.', b'3', b'.', b'6', b'\n'],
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
    let png_before = fs::read(root.join("assets/icon.png")).expect("read png");
    let svg_before = fs::read(root.join("assets/banner.svg")).expect("read svg");
    let bin_before = fs::read(root.join("data/blob.bin")).expect("read bin");
    let latin1_before = fs::read(root.join("data/latin1.txt")).expect("read latin1");
    let notes_before = fs::read(root.join("RELEASE_NOTES.md")).expect("read notes");
    let nested_notes_before =
        fs::read(root.join("docs/RELEASE_NOTES.md")).expect("read nested notes");

    let output = run_repin(root, NEW_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let workflow =
        fs::read_to_string(root.join(".github/workflows/verify.yml")).expect("read workflow");
    assert_eq!(
        workflow,
        format!(
            "jobs:\r\n  verify:\r\n    env:\r\n      CALCULATORS_VERSION_NOTE: ignored\r\n      CALCULATORS_VERSION: \"{NEW_VERSION}\"\r\n      CALCULATORS_SHA256: \"{NEW_SHA}\"\r\n"
        )
    );

    let skill = fs::read_to_string(root.join(".claude/skills/alpha/SKILL.md")).expect("read skill");
    assert!(!skill.contains('\r'), "LF file must remain LF");
    assert_eq!(
        skill,
        format!(
            "Use v{NEW_VERSION}, `{NEW_VERSION}` and {NEW_VERSION}.\n\
             [src](https://github.com/ryanduguid/australian-accounting/tree/{NEW_COMMIT}/packages/australian-tax-calculators)\n\
             [main](https://github.com/ryanduguid/australian-accounting/tree/main/packages/australian-tax-calculators)\n\
             [extra](https://github.com/ryanduguid/australian-accounting/tree/{NEW_COMMIT}/packages/australian-tax-calculators-extra)\n\
             Leave 12.3.6, 2.3.60, 1.2.3.6 and 2.3.6.1 alone.\n\
             Digest: {NEW_SHA}\n"
        )
    );

    let test_file = fs::read_to_string(root.join("tests/sub/test_calc.py")).expect("read test");
    assert_eq!(
        test_file,
        format!("PIN = \"{NEW_VERSION}\"\r\nCOMMIT = \"{NEW_COMMIT}\"\r\n")
    );

    let docs = fs::read_to_string(root.join("docs/sub/history.md")).expect("read docs");
    assert!(!docs.contains('\r'), "LF file must remain LF");
    assert_eq!(
        docs,
        format!(
            "Recorded on {OLD_VERSION} at commit {NEW_COMMIT}.\n\
             Old digest: {NEW_SHA}\n"
        )
    );

    let no_newline = fs::read_to_string(root.join("docs/no_newline.md")).expect("read no_newline");
    assert_eq!(no_newline, format!("commit={NEW_COMMIT}"));

    let readme = fs::read_to_string(root.join("README.md")).expect("read readme");
    assert_eq!(
        readme,
        format!("Version {OLD_VERSION} commit {NEW_COMMIT} digest {NEW_SHA}\n")
    );

    assert_eq!(
        fs::read(root.join("RELEASE_NOTES.md")).expect("read notes after"),
        notes_before
    );
    assert_eq!(
        fs::read(root.join("docs/RELEASE_NOTES.md")).expect("read nested notes after"),
        nested_notes_before
    );
    assert_eq!(
        fs::read(root.join("assets/icon.png")).expect("read png after"),
        png_before
    );
    assert_eq!(
        fs::read(root.join("assets/banner.svg")).expect("read svg after"),
        svg_before
    );
    assert_eq!(
        fs::read(root.join("data/blob.bin")).expect("read bin after"),
        bin_before
    );
    assert_eq!(
        fs::read(root.join("data/latin1.txt")).expect("read latin1 after"),
        latin1_before
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(&format!("docs/sub/history.md:1:Recorded on {OLD_VERSION}")));
    assert!(stdout.contains(&format!("README.md:1:Version {OLD_VERSION}")));
    assert!(stdout.contains(&format!("RELEASE_NOTES.md:1:Released {OLD_VERSION}")));
    assert!(stdout.contains(&format!(
        "docs/RELEASE_NOTES.md:1:Nested release {OLD_VERSION}"
    )));
    assert!(!stdout.contains("tests/sub/test_calc.py"));
    assert!(!stdout.contains(".github/workflows/verify.yml"));
    assert!(!stdout.contains("Use v2.3.6"));

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr.trim(),
        "repin: 2.3.6 -> 2.3.7, updated 6 file(s), 5 line(s) still contain 2.3.6"
    );
}

#[test]
fn supports_single_quoted_workflow_values() {
    let repo = sample_repo();
    let root = repo.path();
    write_bytes(
        root,
        ".github/workflows/verify.yml",
        format!(
            "env:\n  CALCULATORS_VERSION: '{OLD_VERSION}'\n  CALCULATORS_SHA256: '{OLD_SHA}'\n"
        )
        .as_bytes(),
    );
    commit_all(root, "single-quoted workflow");

    let output = run_repin(root, NEW_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let workflow =
        fs::read_to_string(root.join(".github/workflows/verify.yml")).expect("read workflow");
    assert_eq!(
        workflow,
        format!(
            "env:\n  CALCULATORS_VERSION: '{NEW_VERSION}'\n  CALCULATORS_SHA256: '{NEW_SHA}'\n"
        )
    );
}

#[test]
fn refuses_bad_inputs_and_changes_nothing() {
    let repo = sample_repo();
    let root = repo.path();

    let bad_commit_len = run_repin(root, NEW_VERSION, "aaaa", NEW_SHA);
    assert!(!bad_commit_len.status.success());
    assert!(String::from_utf8_lossy(&bad_commit_len.stderr).contains("40 lower-case hex digits"));

    let upper_commit = "A".repeat(40);
    let bad_commit_case = run_repin(root, NEW_VERSION, &upper_commit, NEW_SHA);
    assert!(!bad_commit_case.status.success());
    assert!(String::from_utf8_lossy(&bad_commit_case.stderr).contains("40 lower-case hex digits"));

    let bad_sha_len = run_repin(root, NEW_VERSION, NEW_COMMIT, "bbbb");
    assert!(!bad_sha_len.status.success());
    assert!(String::from_utf8_lossy(&bad_sha_len.stderr).contains("64 lower-case hex digits"));

    let upper_sha = "B".repeat(64);
    let bad_sha_case = run_repin(root, NEW_VERSION, NEW_COMMIT, &upper_sha);
    assert!(!bad_sha_case.status.success());
    assert!(String::from_utf8_lossy(&bad_sha_case.stderr).contains("64 lower-case hex digits"));

    for bad_version in ["v2.3.7", "2.3", "2.3.7.1", "2.3.7-rc1", "2.a.7", ""] {
        let out = run_repin(root, bad_version, NEW_COMMIT, NEW_SHA);
        assert!(
            !out.status.success(),
            "should reject version '{bad_version}'"
        );
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("must be X.Y.Z"),
            "stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    let same_version = run_repin(root, OLD_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(!same_version.status.success());
    assert!(String::from_utf8_lossy(&same_version.stderr).contains("must differ from the current"));

    let status = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(root)
        .output()
        .expect("git status");
    assert!(status.stdout.is_empty(), "working tree must stay clean");
}

#[test]
fn refuses_dirty_working_tree_untracked_and_staged() {
    let repo = sample_repo();
    let root = repo.path();
    write_bytes(root, "untracked.txt", b"dirty\n");

    let out = run_repin(root, NEW_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("not clean"), "stderr: {stderr}");
    fs::remove_file(root.join("untracked.txt")).expect("remove untracked");

    write_bytes(root, "README.md", b"staged change\n");
    git(root, &["add", "README.md"]);
    let staged_out = run_repin(root, NEW_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(!staged_out.status.success());
    assert!(String::from_utf8_lossy(&staged_out.stderr).contains("not clean"));

    let workflow =
        fs::read_to_string(root.join(".github/workflows/verify.yml")).expect("read workflow");
    assert!(workflow.contains(OLD_VERSION));
}

#[test]
fn refuses_multiple_zero_and_uppercase_skill_commits() {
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
    let multi = run_repin(root, NEW_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(!multi.status.success());
    assert!(String::from_utf8_lossy(&multi.stderr).contains("multiple calculators commits"));

    fs::remove_file(root.join(".claude/skills/beta/SKILL.md")).expect("remove beta");
    write_bytes(
        root,
        ".claude/skills/alpha/SKILL.md",
        format!(
            "[upper](https://github.com/ryanduguid/australian-accounting/tree/{}/packages/australian-tax-calculators)\n",
            OLD_COMMIT.to_ascii_uppercase()
        )
        .as_bytes(),
    );
    commit_all(root, "uppercase commit link");
    let upper = run_repin(root, NEW_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(!upper.status.success());
    assert!(String::from_utf8_lossy(&upper.stderr).contains("lower-case hex"));

    write_bytes(
        root,
        ".claude/skills/alpha/SKILL.md",
        format!("Use {OLD_VERSION} without a link.\n").as_bytes(),
    );
    commit_all(root, "remove commit link");
    let zero = run_repin(root, NEW_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(!zero.status.success());
    assert!(String::from_utf8_lossy(&zero.stderr).contains("no calculators commit link"));

    let workflow =
        fs::read_to_string(root.join(".github/workflows/verify.yml")).expect("read workflow");
    assert!(workflow.contains(OLD_VERSION));
}

#[test]
fn refuses_workflow_errors_and_subdirectory_root() {
    let repo = sample_repo();
    let root = repo.path();

    let sub = run_repin(&root.join("docs"), NEW_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(!sub.status.success());
    assert!(String::from_utf8_lossy(&sub.stderr).contains("top of the checkout"));

    let cases = [
        (
            format!("env:\n  CALCULATORS_SHA256: \"{OLD_SHA}\"\n"),
            "no CALCULATORS_VERSION entry",
        ),
        (
            format!(
                "env:\n  CALCULATORS_VERSION: \"2.3.6\"\n  CALCULATORS_VERSION: \"2.3.7\"\n  CALCULATORS_SHA256: \"{OLD_SHA}\"\n"
            ),
            "multiple CALCULATORS_VERSION entries",
        ),
        (
            format!("env:\n  CALCULATORS_VERSION: \"bad\"\n  CALCULATORS_SHA256: \"{OLD_SHA}\"\n"),
            "CALCULATORS_VERSION must be X.Y.Z",
        ),
        (
            format!("env:\n  CALCULATORS_VERSION: \"{OLD_VERSION}\"\n"),
            "no CALCULATORS_SHA256 entry",
        ),
        (
            format!(
                "env:\n  CALCULATORS_VERSION: \"{OLD_VERSION}\"\n  CALCULATORS_SHA256: \"{OLD_SHA}\"\n  CALCULATORS_SHA256: \"{NEW_SHA}\"\n"
            ),
            "multiple CALCULATORS_SHA256 entries",
        ),
        (
            format!(
                "env:\n  CALCULATORS_VERSION: \"{OLD_VERSION}\"\n  CALCULATORS_SHA256: \"bad\"\n"
            ),
            "CALCULATORS_SHA256 must be 64 lower-case hex digits",
        ),
    ];

    for (content, expected) in cases {
        write_bytes(root, ".github/workflows/verify.yml", content.as_bytes());
        commit_all(root, "workflow edge case");
        let out = run_repin(root, NEW_VERSION, NEW_COMMIT, NEW_SHA);
        assert!(!out.status.success(), "expected failure for '{expected}'");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains(expected), "stderr: {stderr}");
    }

    write_bytes(root, ".github/workflows/verify.yml", &[0xff, 0xfe]);
    commit_all(root, "non-utf8 workflow");
    let non_utf8 = run_repin(root, NEW_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(!non_utf8.status.success());
    assert!(String::from_utf8_lossy(&non_utf8.stderr).contains("missing or not UTF-8 text"));

    git(root, &["rm", "-q", ".github/workflows/verify.yml"]);
    commit_all(root, "remove workflow");
    let missing = run_repin(root, NEW_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("is not tracked"));
}

#[test]
fn repins_cleanly_with_untouched_file_and_zero_remaining() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    git(root, &["init", "-q"]);
    git(root, &["config", "core.autocrlf", "false"]);
    write_bytes(
        root,
        ".github/workflows/verify.yml",
        format!(
            "env:\n  CALCULATORS_VERSION: \"{OLD_VERSION}\"\n  CALCULATORS_SHA256: \"{OLD_SHA}\"\n"
        )
        .as_bytes(),
    );
    write_bytes(
        root,
        ".claude/skills/alpha/SKILL.md",
        format!(
            "https://github.com/ryanduguid/australian-accounting/tree/{OLD_COMMIT}/packages/australian-tax-calculators\n"
        )
        .as_bytes(),
    );
    write_bytes(root, "notes.txt", b"no pins here\n");
    commit_all(root, "minimal clean fixture");

    let out = run_repin(root, NEW_VERSION, NEW_COMMIT, NEW_SHA);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stdout.is_empty(), "expected no remaining lines");
    assert_eq!(
        String::from_utf8_lossy(&out.stderr).trim(),
        "repin: 2.3.6 -> 2.3.7, updated 2 file(s), 0 line(s) still contain 2.3.6"
    );
    assert_eq!(
        fs::read_to_string(root.join("notes.txt")).expect("read notes"),
        "no pins here\n"
    );
}
