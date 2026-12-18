// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Offline tests for `accounting-skills verify-skills-cli`.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use accounting_skills::Result;
use accounting_skills::verify_skills_cli::{
    DiscoveryRun, SkillsRunner, expected_skills, parse_cli_output, strip_ansi, verify_with_runner,
};
use tempfile::TempDir;

struct StubRunner(fn() -> DiscoveryRun);

impl SkillsRunner for StubRunner {
    fn run_list(&self, _root: &Path, _timeout: Duration) -> Result<DiscoveryRun> {
        Ok((self.0)())
    }
}

fn seed_skills(root: &Path, names: &[&str]) {
    for name in names {
        let dir = root.join(".claude/skills").join(name);
        fs::create_dir_all(&dir).expect("mkdir skill");
        fs::write(dir.join("SKILL.md"), "# Skill\n").expect("write skill");
    }
    fs::create_dir_all(root.join(".claude/skills/not-a-skill")).expect("mkdir extra");
}

#[test]
fn strip_ansi_and_parse_cli_output_handle_csi_osc_and_bars() {
    let raw = "\x1b[32mFound 2 skills\x1b[0m\r\n\
               \x1b]0;title\x07│  au-bas-review\r\n\
               \x1b]8;;https://example.invalid\x1b\\|   au-cgt-check\r\n\
               |  NotASlug\r\n\
               | single-space\r\n\
               |   \r\n\
               |\r\n\
               \x1b]0;unterminated";
    assert_eq!(strip_ansi("\x1b[1mHi\x1b[0m"), "Hi");
    let (found, count) = parse_cli_output(raw);
    assert_eq!(count, Some(2));
    assert!(found.contains("au-bas-review"));
    assert!(found.contains("au-cgt-check"));
    assert_eq!(found.len(), 2);
}

#[test]
fn verify_with_runner_reports_success_mismatch_missing_npx_and_timeout() {
    let dir = TempDir::new().expect("tempdir");
    seed_skills(dir.path(), &["au-alpha", "au-beta"]);
    assert_eq!(expected_skills(dir.path()).expect("expected").len(), 2);

    let ok_runner = StubRunner(|| DiscoveryRun::Completed {
        code: Some(0),
        stdout: "Found 2 skills\n│  au-alpha\n│  au-beta\n".into(),
        stderr: String::new(),
    });
    let mut out = Vec::new();
    let mut err = Vec::new();
    assert_eq!(
        verify_with_runner(
            dir.path(),
            &ok_runner,
            Duration::from_secs(5),
            &mut out,
            &mut err
        )
        .expect("ok"),
        0
    );
    assert!(String::from_utf8_lossy(&out).contains("discovered all 2 expected skills"));

    let bad_runner = StubRunner(|| DiscoveryRun::Completed {
        code: Some(0),
        stdout: "Found 1 skill\n│  au-alpha\n".into(),
        stderr: String::new(),
    });
    err.clear();
    assert_eq!(
        verify_with_runner(
            dir.path(),
            &bad_runner,
            Duration::from_secs(5),
            &mut out,
            &mut err
        )
        .expect("mismatch"),
        1
    );
    assert!(String::from_utf8_lossy(&err).contains("Skills CLI discovery mismatch"));
}

#[test]
fn verify_with_runner_reports_missing_npx_and_timeout() {
    let dir = TempDir::new().expect("tempdir");
    seed_skills(dir.path(), &["au-alpha"]);
    let mut out = Vec::new();
    let mut err = Vec::new();
    assert_eq!(
        verify_with_runner(
            dir.path(),
            &StubRunner(|| DiscoveryRun::MissingNpx),
            Duration::from_secs(5),
            &mut out,
            &mut err,
        )
        .expect("missing npx"),
        1
    );
    assert!(String::from_utf8_lossy(&err).contains("npx is required"));

    err.clear();
    assert_eq!(
        verify_with_runner(
            dir.path(),
            &StubRunner(|| DiscoveryRun::TimedOut),
            Duration::from_secs(12),
            &mut out,
            &mut err,
        )
        .expect("timeout"),
        1
    );
    assert!(String::from_utf8_lossy(&err).contains("timed out after 12s"));
}

#[test]
fn cli_rejects_unknown_argument() {
    let args = vec!["--bogus".into()];
    assert!(accounting_skills::verify_skills_cli::cli(args.into_iter()).is_err());
    let missing_root = vec!["--root".into()];
    assert!(accounting_skills::verify_skills_cli::cli(missing_root.into_iter()).is_err());
    let flag_as_root = vec!["--root".into(), "--other".into()];
    assert!(accounting_skills::verify_skills_cli::cli(flag_as_root.into_iter()).is_err());
    let empty_dir = TempDir::new().expect("tempdir");
    let no_skills = vec!["--root".into(), empty_dir.path().as_os_str().to_os_string()];
    assert!(accounting_skills::verify_skills_cli::cli(no_skills.into_iter()).is_err());
}

fn write_fake_npx(bin_dir: &Path) {
    fs::create_dir_all(bin_dir).expect("mkdir bin");
    #[cfg(windows)]
    {
        fs::write(
            bin_dir.join("npx.cmd"),
            "@echo off\r\necho Found 1 skill\r\necho ^|  au-alpha\r\n",
        )
        .expect("write fake npx.cmd");
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = bin_dir.join("npx");
        fs::write(
            &script,
            "#!/bin/sh\necho 'Found 1 skill'\necho '|  au-alpha'\n",
        )
        .expect("write fake npx");
        let mut perms = fs::metadata(&script).expect("meta").permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&script, perms).expect("chmod");
    }
}

#[test]
fn binary_runs_verify_skills_cli_against_fake_npx_and_empty_path() {
    let dir = TempDir::new().expect("tempdir");
    let repo = dir.path().join("repo");
    let bin_dir = dir.path().join("bin");
    seed_skills(&repo, &["au-alpha"]);
    write_fake_npx(&bin_dir);
    let exe = env!("CARGO_BIN_EXE_accounting-skills");
    let ok = Command::new(exe)
        .args(["verify-skills-cli", "--root"])
        .arg(&repo)
        .env("PATH", &bin_dir)
        .output()
        .expect("run binary with fake npx");
    assert!(
        ok.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let missing = Command::new(exe)
        .args(["verify-skills-cli", "--root"])
        .arg(&repo)
        .env("PATH", dir.path().join("empty"))
        .output()
        .expect("run binary without npx");
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("npx is required"));
}
