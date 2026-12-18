// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Verify that the documented Skills CLI consumer discovers every skill.
//!
//! Native Rust implementation of the Skills CLI discovery check;
//! `tests/verify_skills_cli.py` remains only as a thin compatibility shim for
//! the shared `subcontractor-accounting-v1` consumer verifier.

use std::collections::BTreeSet;
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

use fancy_regex::Regex;

use crate::{Result, canonical_root, platform_text};

/// Pinned npm `skills` package version verified by CI.
pub const SKILLS_CLI_VERSION: &str = "1.5.22";

/// Bound on `npx skills@<version> add . --list` so a stalled registry never hangs CI.
pub const NPX_TIMEOUT: Duration = Duration::from_secs(300);

/// Captured result of running the Skills CLI discovery command.
#[derive(Debug, PartialEq, Eq)]
pub enum DiscoveryRun {
    /// Process completed with an exit code (`None` if terminated by signal) and captured streams.
    Completed {
        code: Option<i32>,
        stdout: String,
        stderr: String,
    },
    /// `npx` was not found on `PATH`.
    MissingNpx,
    /// Process exceeded [`NPX_TIMEOUT`] and its process tree was terminated.
    TimedOut,
}

/// Process runner abstraction so verification logic is 100% testable offline.
pub trait SkillsRunner {
    fn run_list(&self, root: &Path, timeout: Duration) -> Result<DiscoveryRun>;
}

/// Real process runner invoking `npx` (`npx.cmd` or `npx.exe` on Windows) from a `PATH` value.
pub struct NpxRunner {
    /// `PATH` searched for `npx`; production CLI passes `env::var_os("PATH")`.
    pub path: Option<OsString>,
}

fn is_executable_file(path: &Path, is_windows: bool) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    if !is_windows {
        use std::os::unix::fs::PermissionsExt;
        return (meta.permissions().mode() & 0o111) != 0;
    }
    let _ = is_windows;
    true
}

fn find_npx_in_path(path_var: Option<&OsStr>, is_windows: bool) -> Option<PathBuf> {
    let paths = path_var?;
    let candidates: &[&str] = if is_windows {
        &["npx.cmd", "npx.exe"]
    } else {
        &["npx"]
    };
    for dir in env::split_paths(paths) {
        if dir.as_os_str().is_empty() {
            continue;
        }
        for name in candidates {
            let full = dir.join(name);
            if is_executable_file(&full, is_windows) {
                return Some(full);
            }
        }
    }
    None
}

fn kill_process_tree(child: &mut Child) {
    let pid = child.id();
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(unix)]
    {
        let _ = Command::new("kill")
            .args(["-KILL", "--", &format!("-{pid}")])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let _ = child.kill();
    let _ = child.wait();
}

struct ChildGuard {
    child: Option<Child>,
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            kill_process_tree(&mut child);
        }
    }
}

fn spawn_and_capture(cmd: &mut Command, timeout: Duration) -> Result<DiscoveryRun> {
    use std::io::Read;
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdout_pipe = child.stdout.take().expect("piped stdout");
    let mut stderr_pipe = child.stderr.take().expect("piped stderr");
    let mut guard = ChildGuard { child: Some(child) };
    let out_thread = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout_pipe.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    });
    let err_thread = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stderr_pipe.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    });
    let start = Instant::now();
    loop {
        if let Some(done) = guard.child.as_mut().expect("child live").try_wait()? {
            guard.child = None;
            return Ok(DiscoveryRun::Completed {
                code: done.code(),
                stdout: out_thread.join().unwrap_or_default(),
                stderr: err_thread.join().unwrap_or_default(),
            });
        }
        if start.elapsed() >= timeout {
            // Drop kills the whole process tree; do not block joining reader threads
            // in case an orphaned grandchild still holds an inherited pipe handle.
            drop(guard);
            return Ok(DiscoveryRun::TimedOut);
        }
        thread::sleep(Duration::from_millis(25));
    }
}

impl SkillsRunner for NpxRunner {
    fn run_list(&self, root: &Path, timeout: Duration) -> Result<DiscoveryRun> {
        let Some(npx) = find_npx_in_path(self.path.as_deref(), cfg!(windows)) else {
            return Ok(DiscoveryRun::MissingNpx);
        };
        let mut cmd = Command::new(npx);
        cmd.args([
            "--yes",
            &format!("skills@{SKILLS_CLI_VERSION}"),
            "add",
            ".",
            "--list",
        ])
        .current_dir(root)
        .env("CI", "1")
        .env("DISABLE_TELEMETRY", "1")
        .env("DO_NOT_TRACK", "1")
        .env("FORCE_COLOR", "0")
        .env("NO_COLOR", "1");
        spawn_and_capture(&mut cmd, timeout)
    }
}

fn ansi_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\x1b(?:\[[0-?]*[ -/]*[@-~]|\][^\x07\x1b]*(?:\x07|\x1b\\))")
            .expect("valid ANSI escape regex")
    })
}

fn found_count_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\bFound\s+([0-9]+)\s+skills?\b").expect("valid count regex"))
}

/// Strip ANSI CSI (`ESC [ ... @-~`) and OSC (`ESC ] ... BEL/ST`) escape sequences,
/// leaving unterminated escape sequences intact.
#[must_use]
pub fn strip_ansi(input: &str) -> String {
    ansi_re().replace_all(input, "").into_owned()
}

fn is_skill_slug(s: &str) -> bool {
    let mut bytes = s.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    (first.is_ascii_lowercase() || first.is_ascii_digit())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Parse skill slugs and the reported `Found N skills` count from cleaned CLI output.
#[must_use]
pub fn parse_cli_output(raw: &str) -> (BTreeSet<String>, Option<usize>) {
    let clean = strip_ansi(raw).replace('\r', "");
    parse_clean_output(&clean)
}

fn parse_clean_output(clean: &str) -> (BTreeSet<String>, Option<usize>) {
    let mut discovered = BTreeSet::new();
    for line in clean.lines() {
        let trimmed = line.trim();
        let after_bar = trimmed
            .strip_prefix('|')
            .or_else(|| trimmed.strip_prefix('│'));
        if let Some(rest) = after_bar {
            let leading_ws = rest.chars().take_while(|c| c.is_whitespace()).count();
            let slug = rest.trim();
            if leading_ws >= 2 && is_skill_slug(slug) {
                discovered.insert(slug.to_owned());
            }
        }
    }
    let reported_count = found_count_re()
        .captures(clean)
        .ok()
        .flatten()
        .and_then(|caps| caps.get(1))
        .and_then(|m| m.as_str().parse::<usize>().ok());
    (discovered, reported_count)
}

/// Resolve `parent/name` canonically inside `parent`, refusing entries that escape it.
fn contained_entry(parent: &Path, name: impl AsRef<Path>) -> Option<PathBuf> {
    let target = fs::canonicalize(parent.join(name)).ok()?;
    target.starts_with(parent).then_some(target)
}

/// Read every skill directory name containing `SKILL.md` under `.claude/skills/`.
pub fn expected_skills(root: &Path) -> Result<BTreeSet<String>> {
    let root = fs::canonicalize(root)?;
    let skills_dir = contained_entry(&root, ".claude")
        .and_then(|claude| contained_entry(&claude, "skills"))
        .filter(|skills| skills.is_dir())
        .ok_or_else(|| {
            format!(
                "reading {}: directory not found",
                root.join(".claude").join("skills").display()
            )
        })?;
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(&skills_dir)? {
        let name = entry?.file_name();
        if contained_entry(&skills_dir, &name)
            .filter(|dir| dir.is_dir())
            .and_then(|dir| contained_entry(&dir, "SKILL.md"))
            .is_some_and(|file| file.is_file())
        {
            names.insert(name.to_string_lossy().into_owned());
        }
    }
    Ok(names)
}

fn write_line(w: &mut dyn Write, msg: &str) -> Result<()> {
    w.write_all(platform_text(msg).as_bytes())?;
    Ok(())
}

fn report_completed(
    expected: &BTreeSet<String>,
    code: Option<i32>,
    merged: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<u8> {
    let clean = strip_ansi(merged).replace('\r', "");
    let (discovered, reported_count) = parse_clean_output(&clean);
    if code != Some(0) || reported_count != Some(expected.len()) || discovered != *expected {
        write_line(err, &format!("{clean}\n"))?;
        write_line(
            err,
            &format!(
                "Skills CLI discovery mismatch: exit={code:?}, reported={reported_count:?}, expected={expected:?}, discovered={discovered:?}\n"
            ),
        )?;
        return Ok(1);
    }
    write_line(
        out,
        &format!(
            "skills@{SKILLS_CLI_VERSION} discovered all {} expected skills\n",
            expected.len()
        ),
    )?;
    Ok(0)
}

/// Verify Skills CLI discovery against the repository tree; returns exit code 0 or 1.
pub fn verify_with_runner(
    root: &Path,
    runner: &dyn SkillsRunner,
    timeout: Duration,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<u8> {
    let expected = expected_skills(root)?;
    match runner.run_list(root, timeout)? {
        DiscoveryRun::MissingNpx => {
            write_line(err, "npx is required for the Skills CLI discovery check\n")?;
            Ok(1)
        }
        DiscoveryRun::TimedOut => {
            let secs = timeout.as_secs();
            write_line(
                err,
                &format!(
                    "Skills CLI discovery timed out after {secs}s: the npm registry stalled or the CLI waited on input\n"
                ),
            )?;
            Ok(1)
        }
        DiscoveryRun::Completed {
            code,
            stdout,
            stderr,
        } => report_completed(&expected, code, &format!("{stdout}\n{stderr}"), out, err),
    }
}

/// CLI entrypoint for `accounting-skills verify-skills-cli [--root PATH]`.
pub fn cli(mut args: impl Iterator<Item = OsString>) -> Result<u8> {
    let mut root = env::current_dir()?;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--root") => {
                root = PathBuf::from(
                    args.next()
                        .filter(|a| !a.as_encoded_bytes().starts_with(b"-"))
                        .ok_or("--root requires a path")?,
                );
            }
            _ => return Err("usage: accounting-skills verify-skills-cli [--root PATH]".into()),
        }
    }
    let root = canonical_root(&root)?;
    verify_with_runner(
        &root,
        &NpxRunner {
            path: env::var_os("PATH"),
        },
        NPX_TIMEOUT,
        &mut io::stdout(),
        &mut io::stderr(),
    )
}

#[cfg(test)]
mod unit_tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn find_npx_rejects_empty_dirs_and_wrong_platform_files() {
        let dir = TempDir::new().expect("tempdir");
        fs::write(dir.path().join("npx"), "#!/bin/sh\n").expect("write extensionless npx");
        let path_val = env::join_paths([Path::new(""), dir.path()]).expect("join paths");
        assert!(find_npx_in_path(Some(path_val.as_os_str()), /* is_windows = */ true).is_none());
        #[cfg(unix)]
        assert!(find_npx_in_path(Some(path_val.as_os_str()), /* is_windows = */ false).is_none());

        fs::write(dir.path().join("npx.cmd"), "@echo off\n").expect("write npx.cmd");
        assert!(find_npx_in_path(Some(path_val.as_os_str()), /* is_windows = */ true).is_some());
        assert!(find_npx_in_path(None, /* is_windows = */ false).is_none());
    }

    #[test]
    fn spawn_capture_kills_process_tree_without_blocking_on_grandchild_pipes() {
        let dir = TempDir::new().expect("tempdir");
        let bin = dir.path().join("bin");
        fs::create_dir_all(&bin).expect("mkdir bin");
        #[cfg(windows)]
        fs::write(
            bin.join("npx.cmd"),
            "@echo off\r\nping -n 6 127.0.0.1 >nul\r\n",
        )
        .expect("write slow npx.cmd");
        #[cfg(not(windows))]
        {
            use std::os::unix::fs::PermissionsExt;
            let script = bin.join("npx");
            fs::write(&script, "#!/bin/sh\nsleep 5\n").expect("write slow npx");
            fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("chmod");
        }
        let path_val = env::join_paths([&bin]).expect("join paths");
        let started = Instant::now();
        let res = NpxRunner {
            path: Some(path_val),
        }
        .run_list(dir.path(), Duration::from_millis(120))
        .expect("timeout run");
        assert_eq!(res, DiscoveryRun::TimedOut);
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "timeout blocked for {:?}",
            started.elapsed()
        );
    }

    #[test]
    fn parser_and_npx_runner_cover_edge_cases() {
        assert_eq!(
            strip_ansi("\x1b]0;unterminated\nkeep"),
            "\x1b]0;unterminated\nkeep"
        );
        assert!(!is_skill_slug(""));
        let (slugs, count) = parse_cli_output("|   \n|\u{00a0}au-one-ws\n(Found 2 skills.)\n");
        assert!(slugs.is_empty());
        assert_eq!(count, Some(2));
        let (_, signed_count) = parse_cli_output("Found +2 skills\n");
        assert_eq!(signed_count, None);

        let dir = TempDir::new().expect("tempdir");
        fs::create_dir_all(dir.path().join("npx.cmd")).expect("dir named npx.cmd");
        assert!(!is_executable_file(
            &dir.path().join("npx.cmd"),
            /* is_windows = */ true
        ));
        let missing = NpxRunner { path: None }
            .run_list(dir.path(), Duration::from_secs(5))
            .expect("missing npx");
        assert_eq!(missing, DiscoveryRun::MissingNpx);

        let bin = dir.path().join("ok_bin");
        fs::create_dir_all(&bin).expect("mkdir bin");
        #[cfg(windows)]
        fs::write(bin.join("npx.cmd"), "@echo off\r\necho Found 1 skill\r\n").expect("write ok");
        #[cfg(not(windows))]
        {
            use std::os::unix::fs::PermissionsExt;
            let script = bin.join("npx");
            fs::write(&script, "#!/bin/sh\necho 'Found 1 skill'\n").expect("write ok");
            fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("chmod");
        }
        let path_val = env::join_paths([&bin]).expect("join paths");
        let done = NpxRunner {
            path: Some(path_val),
        }
        .run_list(dir.path(), Duration::from_secs(10))
        .expect("fast fake npx");
        assert!(matches!(
            done,
            DiscoveryRun::Completed { code: Some(0), .. }
        ));
    }

    #[test]
    fn expected_skills_enforces_containment_and_handles_missing_dirs() {
        let dir = TempDir::new().expect("tempdir");
        assert!(expected_skills(&dir.path().join("missing-root")).is_err());
        assert!(expected_skills(dir.path()).is_err());

        let skills = dir.path().join(".claude").join("skills");
        fs::create_dir_all(skills.join("good-skill")).expect("mkdir skill");
        fs::write(skills.join("good-skill").join("SKILL.md"), "# Good\n").expect("write skill");
        fs::create_dir_all(skills.join("empty-dir")).expect("mkdir empty");
        fs::write(skills.join("notes.txt"), "ignore\n").expect("write file");

        #[cfg(unix)]
        {
            let outside = TempDir::new().expect("outside");
            fs::write(outside.path().join("SKILL.md"), "# Escaped\n").expect("write outside");
            std::os::unix::fs::symlink(outside.path(), skills.join("escaped-skill"))
                .expect("symlink");
        }

        let found = expected_skills(dir.path()).expect("expected skills");
        assert_eq!(found, BTreeSet::from(["good-skill".to_owned()]));
    }
}
