// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Moves the skills, verification workflow and tests to a new calculators release.

use crate::{Result, canonical_root, git, platform_text, replace_file, within_root};
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
};

const VERIFY_WORKFLOW: &str = ".github/workflows/verify.yml";
const RELEASE_NOTES: &str = "RELEASE_NOTES.md";
const SKILLS_PREFIX: &str = ".claude/skills/";
const TESTS_PREFIX: &str = "tests/";
const SKILL_LINK_PREFIX: &str = "australian-accounting/tree/";
const SKILL_LINK_SUFFIX: &str = "/packages/australian-tax-calculators";
const IMAGE_EXTENSIONS: &[&str] = &[
    "avif", "bmp", "gif", "ico", "jpeg", "jpg", "png", "svg", "tif", "tiff", "webp",
];
const USAGE: &str = "usage: accounting-skills repin [--root PATH] --calculators <X.Y.Z> \
                     --calculators-commit <40 lower hex> --linux-sha256 <64 lower hex>";

struct Options {
    root: PathBuf,
    calculators: String,
    calculators_commit: String,
    linux_sha256: String,
}

fn is_lower_hex(value: &str, len: usize) -> bool {
    value.len() == len
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_version(value: &str) -> bool {
    let mut parts = value.split('.');
    matches!(
        (parts.next(), parts.next(), parts.next(), parts.next()),
        (Some(major), Some(minor), Some(patch), None)
            if [major, minor, patch]
                .into_iter()
                .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
    )
}

fn is_image(relative: &str) -> bool {
    Path::new(relative)
        .extension()
        .and_then(std::ffi::OsStr::to_str)
        .is_some_and(|ext| {
            let lower = ext.to_ascii_lowercase();
            IMAGE_EXTENSIONS.contains(&lower.as_str())
        })
}

fn is_version_scope(relative: &str) -> bool {
    relative.starts_with(SKILLS_PREFIX)
        || relative == VERIFY_WORKFLOW
        || relative.starts_with(TESTS_PREFIX)
}

fn parse_args(args: impl Iterator<Item = OsString>) -> Result<Options> {
    let mut args = args;
    let mut root: Option<PathBuf> = None;
    let mut calculators: Option<String> = None;
    let mut calculators_commit: Option<String> = None;
    let mut linux_sha256: Option<String> = None;
    while let Some(arg) = args.next() {
        let flag = arg.to_str().ok_or(USAGE)?;
        let value = |slot: &mut Option<String>,
                     name: &str,
                     args: &mut dyn Iterator<Item = OsString>|
         -> Result<()> {
            if slot.is_some() {
                return Err(format!("{name} specified more than once").into());
            }
            let raw = args
                .next()
                .ok_or_else(|| format!("{name} requires a value"))?;
            *slot = Some(
                raw.into_string()
                    .map_err(|_| format!("{name} must be valid UTF-8"))?,
            );
            Ok(())
        };
        match flag {
            "--root" => {
                if root.is_some() {
                    return Err("--root specified more than once".into());
                }
                root = Some(PathBuf::from(args.next().ok_or("--root requires a path")?));
            }
            "--calculators" => value(&mut calculators, "--calculators", &mut args)?,
            "--calculators-commit" => {
                value(&mut calculators_commit, "--calculators-commit", &mut args)?;
            }
            "--linux-sha256" => value(&mut linux_sha256, "--linux-sha256", &mut args)?,
            _ => return Err(USAGE.into()),
        }
    }
    let calculators = calculators.ok_or(USAGE)?;
    let calculators_commit = calculators_commit.ok_or(USAGE)?;
    let linux_sha256 = linux_sha256.ok_or(USAGE)?;
    if !is_version(&calculators) {
        return Err(format!("--calculators must be X.Y.Z, got '{calculators}'").into());
    }
    if !is_lower_hex(&calculators_commit, 40) {
        return Err(format!(
            "--calculators-commit must be 40 lower-case hex digits, got '{calculators_commit}'"
        )
        .into());
    }
    if !is_lower_hex(&linux_sha256, 64) {
        return Err(format!(
            "--linux-sha256 must be 64 lower-case hex digits, got '{linux_sha256}'"
        )
        .into());
    }
    Ok(Options {
        root: root.unwrap_or(std::env::current_dir()?),
        calculators,
        calculators_commit,
        linux_sha256,
    })
}

fn tracked_files(root: &Path) -> Result<Vec<String>> {
    let output = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run git: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "git ls-files -z failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    }
    Ok(output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
        .filter_map(|entry| std::str::from_utf8(entry).ok().map(str::to_owned))
        .collect())
}

/// Returns the file's contents when it is a regular UTF-8 text file inside `root`.
fn read_tracked_text(root: &Path, relative: &str) -> Result<Option<(PathBuf, String)>> {
    if is_image(relative) {
        return Ok(None);
    }
    let raw = root.join(relative);
    let Ok(metadata) = fs::symlink_metadata(&raw) else {
        return Ok(None);
    };
    if !metadata.file_type().is_file() {
        return Ok(None);
    }
    let path = within_root(root, Path::new(relative))?;
    let bytes = fs::read(&path)?;
    if bytes.contains(&0) {
        return Ok(None);
    }
    match String::from_utf8(bytes) {
        Ok(text) => Ok(Some((path, text))),
        Err(_) => Ok(None),
    }
}

fn read_workflow_value(text: &str, key: &str) -> Result<String> {
    let mut found = Vec::new();
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix(key) else {
            continue;
        };
        let Some(raw) = rest.strip_prefix(':') else {
            continue;
        };
        let trimmed = raw.trim();
        let unquoted = trimmed
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .or_else(|| {
                trimmed
                    .strip_prefix('\'')
                    .and_then(|s| s.strip_suffix('\''))
            })
            .unwrap_or(trimmed);
        found.push(unquoted.to_owned());
    }
    match found.as_slice() {
        [value] => Ok(value.clone()),
        [] => Err(format!("{VERIFY_WORKFLOW} has no {key} entry").into()),
        _ => Err(format!("{VERIFY_WORKFLOW} has multiple {key} entries").into()),
    }
}

fn skill_commits_in_text(text: &str, commits: &mut BTreeSet<String>) {
    let mut cursor = 0;
    while let Some(offset) = text[cursor..].find(SKILL_LINK_PREFIX) {
        let commit_start = cursor + offset + SKILL_LINK_PREFIX.len();
        let commit_end = commit_start + 40;
        if let Some(candidate) = text.get(commit_start..commit_end)
            && is_lower_hex(candidate, 40)
            && text[commit_end..].starts_with(SKILL_LINK_SUFFIX)
        {
            commits.insert(candidate.to_owned());
            cursor = commit_end + SKILL_LINK_SUFFIX.len();
        } else {
            cursor = commit_start;
        }
    }
}

fn find_skill_commit(root: &Path, files: &[String]) -> Result<String> {
    let mut commits = BTreeSet::new();
    for relative in files {
        if !relative.starts_with(SKILLS_PREFIX) {
            continue;
        }
        if let Some((_, text)) = read_tracked_text(root, relative)? {
            skill_commits_in_text(&text, &mut commits);
        }
    }
    match commits.len() {
        0 => Err("no calculators commit link found under .claude/skills".into()),
        1 => Ok(commits.into_iter().next().unwrap_or_default()),
        _ => {
            let list: Vec<String> = commits.into_iter().collect();
            Err(format!(
                "multiple calculators commits found under .claude/skills: {}",
                list.join(", ")
            )
            .into())
        }
    }
}

fn replace_whole_version(text: &str, old: &str, new: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0;
    while let Some(offset) = text[cursor..].find(old) {
        let start = cursor + offset;
        let end = start + old.len();
        let before_digit = start > 0 && bytes[start - 1].is_ascii_digit();
        let after_digit = end < bytes.len() && bytes[end].is_ascii_digit();
        out.push_str(&text[cursor..start]);
        if !before_digit && !after_digit {
            out.push_str(new);
        } else {
            out.push_str(old);
        }
        cursor = end;
    }
    out.push_str(&text[cursor..]);
    out
}

/// Runs the `repin` command to update the pinned calculators version, commit
/// and Linux SHA-256 digest whilst preserving existing line endings.
pub fn cli(args: impl Iterator<Item = OsString>) -> Result<u8> {
    let options = parse_args(args)?;
    if !git(&options.root, &["rev-parse", "--show-prefix"])?.is_empty() {
        return Err("--root must be the top of the checkout".into());
    }
    let root = canonical_root(&options.root)?;
    if !git(&root, &["status", "--porcelain"])?.is_empty() {
        return Err("working tree is not clean; commit or stash changes before repinning".into());
    }
    let files = tracked_files(&root)?;
    let (_, workflow) = read_tracked_text(&root, VERIFY_WORKFLOW)?
        .ok_or_else(|| format!("{VERIFY_WORKFLOW} is missing or not UTF-8 text"))?;
    let old_version = read_workflow_value(&workflow, "CALCULATORS_VERSION")?;
    if !is_version(&old_version) {
        return Err(format!(
            "{VERIFY_WORKFLOW} CALCULATORS_VERSION must be X.Y.Z, got '{old_version}'"
        )
        .into());
    }
    let old_sha256 = read_workflow_value(&workflow, "CALCULATORS_SHA256")?;
    if !is_lower_hex(&old_sha256, 64) {
        return Err(format!(
            "{VERIFY_WORKFLOW} CALCULATORS_SHA256 must be 64 lower-case hex digits, got '{old_sha256}'"
        )
        .into());
    }
    if options.calculators == old_version {
        return Err(
            format!("--calculators must differ from the current version {old_version}").into(),
        );
    }
    let old_commit = find_skill_commit(&root, &files)?;

    let mut changed_files = 0usize;
    let mut remaining = Vec::new();
    for relative in &files {
        let Some((path, text)) = read_tracked_text(&root, relative)? else {
            continue;
        };
        if relative == RELEASE_NOTES {
            for (index, line) in text.lines().enumerate() {
                if line.contains(&old_version) {
                    remaining.push(format!("{relative}:{}:{line}", index + 1));
                }
            }
            continue;
        }
        let mut updated = text
            .replace(&old_commit, &options.calculators_commit)
            .replace(&old_sha256, &options.linux_sha256);
        if is_version_scope(relative) {
            updated = replace_whole_version(&updated, &old_version, &options.calculators);
        }
        if updated != text {
            replace_file(&path, &updated)?;
            changed_files += 1;
        }
        for (index, line) in updated.lines().enumerate() {
            if line.contains(&old_version) {
                remaining.push(format!("{relative}:{}:{line}", index + 1));
            }
        }
    }

    if !remaining.is_empty() {
        let mut body = remaining.join("\n");
        body.push('\n');
        io::stdout().write_all(platform_text(&body).as_bytes())?;
    }
    eprintln!(
        "repin: {old_version} -> {}, updated {changed_files} file(s), {} line(s) still contain {old_version}",
        options.calculators,
        remaining.len()
    );
    Ok(0)
}
