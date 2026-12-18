// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Verify that the documented Skills CLI consumer discovers every skill.
//!
//! Native Rust replacement for `tests/verify_skills_cli.py`.

use std::collections::BTreeSet;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::{Result, canonical_root, platform_text};

/// Pinned npm `skills` package version verified by CI.
pub const SKILLS_CLI_VERSION: &str = "1.5.22";

/// Bound on `npx skills@<version> add . --list` so a stalled registry never hangs CI.
pub const NPX_TIMEOUT: Duration = Duration::from_secs(300);

/// Captured result of running the Skills CLI discovery command.
#[derive(Debug, PartialEq, Eq)]
pub enum DiscoveryRun {
    /// Process completed with an exit code (`None` if terminated by signal) and merged output.
    Completed {
        code: Option<i32>,
        stdout: String,
        stderr: String,
    },
    /// `npx` was not found on `PATH`.
    MissingNpx,
    /// Process exceeded [`NPX_TIMEOUT`] and was terminated.
    TimedOut,
}

/// Process runner abstraction so verification logic is 100% testable offline.
pub trait SkillsRunner {
    fn run_list(&self, root: &Path, timeout: Duration) -> Result<DiscoveryRun>;
}

/// Real process runner invoking `npx` (or `npx.cmd` on Windows) from a `PATH` value.
pub struct NpxRunner {
    /// `PATH` searched for `npx`; production CLI passes `env::var_os("PATH")`.
    pub path: Option<OsString>,
}

fn find_npx_in_path(path_var: Option<OsString>, is_windows: bool) -> Option<PathBuf> {
    let paths = path_var?;
    let candidates: &[&str] = if is_windows {
        &["npx.cmd", "npx.exe", "npx"]
    } else {
        &["npx"]
    };
    for dir in env::split_paths(&paths) {
        for name in candidates {
            let full = dir.join(name);
            if full.is_file() {
                return Some(full);
            }
        }
    }
    None
}

fn spawn_and_capture(cmd: &mut Command, timeout: Duration) -> Result<DiscoveryRun> {
    let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let mut stdout_pipe = child.stdout.take().ok_or("missing stdout pipe")?;
    let mut stderr_pipe = child.stderr.take().ok_or("missing stderr pipe")?;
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
    let status = loop {
        if let Some(done) = child.try_wait()? {
            break Some(done);
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        thread::sleep(Duration::from_millis(25));
    };
    let stdout = out_thread.join().unwrap_or_default();
    let stderr = err_thread.join().unwrap_or_default();
    match status {
        Some(done) => Ok(DiscoveryRun::Completed {
            code: done.code(),
            stdout,
            stderr,
        }),
        None => Ok(DiscoveryRun::TimedOut),
    }
}

impl SkillsRunner for NpxRunner {
    fn run_list(&self, root: &Path, timeout: Duration) -> Result<DiscoveryRun> {
        let Some(npx) = find_npx_in_path(self.path.clone(), cfg!(windows)) else {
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

/// Strip ANSI CSI (`ESC [ ... @-~`) and OSC (`ESC ] ... BEL/ST`) escape sequences.
#[must_use]
pub fn strip_ansi(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() {
            match bytes[i + 1] {
                b'[' => {
                    i += 2;
                    while i < bytes.len() && !(0x40..=0x7e).contains(&bytes[i]) {
                        i += 1;
                    }
                    i = (i + 1).min(bytes.len());
                    continue;
                }
                b']' => {
                    i += 2;
                    while i < bytes.len() {
                        if bytes[i] == 0x07 {
                            i += 1;
                            break;
                        }
                        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'\\' {
                            i += 2;
                            break;
                        }
                        i += 1;
                    }
                    continue;
                }
                _ => {}
            }
        }
        let ch = input[i..].chars().next().expect("valid utf-8 boundary");
        out.push(ch);
        i += ch.len_utf8();
    }
    out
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
    let mut discovered = BTreeSet::new();
    let mut reported_count = None;
    for line in clean.lines() {
        let trimmed = line.trim();
        let after_bar = trimmed
            .strip_prefix('|')
            .or_else(|| trimmed.strip_prefix('│'));
        if let Some(rest) = after_bar {
            let leading_ws = rest.len() - rest.trim_start().len();
            let slug = rest.trim();
            if leading_ws >= 2 && is_skill_slug(slug) {
                discovered.insert(slug.to_owned());
            }
        }
        if reported_count.is_none() {
            let tokens: Vec<&str> = trimmed.split_whitespace().collect();
            reported_count = tokens.windows(3).find_map(|win| {
                (win[0] == "Found" && matches!(win[2], "skill" | "skills"))
                    .then(|| win[1].parse::<usize>().ok())
                    .flatten()
            });
        }
    }
    (discovered, reported_count)
}

/// Read every skill directory name containing `SKILL.md` under `.claude/skills/`.
pub fn expected_skills(root: &Path) -> Result<BTreeSet<String>> {
    let skills_dir = root.join(".claude").join("skills");
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(&skills_dir)? {
        let path = entry?.path();
        if path.join("SKILL.md").is_file() {
            let name = path
                .file_name()
                .ok_or("skill directory has no name")?
                .to_string_lossy()
                .into_owned();
            names.insert(name);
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
    let (discovered, reported_count) = parse_cli_output(merged);
    if code != Some(0) || reported_count != Some(expected.len()) || discovered != *expected {
        let clean = strip_ansi(merged).replace('\r', "");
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
    fn find_npx_and_spawn_capture_handle_platform_and_timeout() {
        let dir = TempDir::new().expect("tempdir");
        fs::write(dir.path().join("npx.cmd"), "@echo off\n").expect("write npx.cmd");
        let path_val = env::join_paths([dir.path()]).expect("join paths");
        assert!(find_npx_in_path(Some(path_val.clone()), true).is_some());
        assert!(find_npx_in_path(Some(path_val), false).is_none());
        assert!(find_npx_in_path(None, false).is_none());

        let mut ok_cmd = {
            #[cfg(windows)]
            {
                let mut c = Command::new("cmd");
                c.args(["/C", "echo hello"]);
                c
            }
            #[cfg(not(windows))]
            {
                let mut c = Command::new("sh");
                c.args(["-c", "echo hello"]);
                c
            }
        };
        let res = spawn_and_capture(&mut ok_cmd, Duration::from_secs(10)).expect("ok cmd");
        assert!(matches!(res, DiscoveryRun::Completed { code: Some(0), .. }));

        let mut slow_cmd = {
            #[cfg(windows)]
            {
                let mut c = Command::new("ping");
                c.args(["-n", "6", "127.0.0.1"]);
                c
            }
            #[cfg(not(windows))]
            {
                let mut c = Command::new("sleep");
                c.arg("5");
                c
            }
        };
        let timed = spawn_and_capture(&mut slow_cmd, Duration::from_millis(80)).expect("timeout");
        assert_eq!(timed, DiscoveryRun::TimedOut);
    }

    #[test]
    fn npx_runner_with_path_and_empty_slug_paths_work() {
        assert_eq!(strip_ansi("\x1bXkeep"), "\x1bXkeep");
        assert!(!is_skill_slug(""));
        let (slugs, count) = parse_cli_output("|   \nFound 0 skills\n");
        assert!(slugs.is_empty());
        assert_eq!(count, Some(0));

        let dir = TempDir::new().expect("tempdir");
        let missing = NpxRunner { path: None }
            .run_list(dir.path(), Duration::from_secs(5))
            .expect("missing npx");
        assert_eq!(missing, DiscoveryRun::MissingNpx);

        let bin = dir.path().join("bin");
        fs::create_dir_all(&bin).expect("mkdir bin");
        #[cfg(windows)]
        fs::write(bin.join("npx.cmd"), "@echo off\r\necho Found 1 skill\r\n").expect("write");
        #[cfg(not(windows))]
        {
            use std::os::unix::fs::PermissionsExt;
            let script = bin.join("npx");
            fs::write(&script, "#!/bin/sh\necho 'Found 1 skill'\n").expect("write");
            fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("chmod");
        }
        let path_val = env::join_paths([&bin]).expect("join paths");
        let res = NpxRunner {
            path: Some(path_val),
        }
        .run_list(dir.path(), Duration::from_secs(10))
        .expect("fake npx");
        assert!(matches!(res, DiscoveryRun::Completed { code: Some(0), .. }));
    }
}
