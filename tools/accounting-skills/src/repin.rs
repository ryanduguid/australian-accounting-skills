// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Moves the skills, verification workflow and tests to a new calculators release.

use crate::{Result, canonical_root, git, platform_text, replace_file, within_root};
use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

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

struct CurrentPins {
    version: String,
    commit: String,
    sha256: String,
}

struct RepinPlan {
    writes: Vec<(PathBuf, String)>,
    remaining: Vec<String>,
}

fn is_lower_hex(value: &str, len: usize) -> bool {
    value.len() == len
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_ascii_hex(value: &str, len: usize) -> bool {
    value.len() == len && value.bytes().all(|byte| byte.is_ascii_hexdigit())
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
        .and_then(OsStr::to_str)
        .is_some_and(|ext| {
            let lower = ext.to_ascii_lowercase();
            IMAGE_EXTENSIONS.contains(&lower.as_str())
        })
}

fn is_release_notes(relative: &str) -> bool {
    Path::new(relative).file_name() == Some(OsStr::new(RELEASE_NOTES))
}

fn is_version_scope(relative: &str) -> bool {
    relative.starts_with(SKILLS_PREFIX)
        || relative == VERIFY_WORKFLOW
        || relative.starts_with(TESTS_PREFIX)
}

fn take_value(
    slot: &mut Option<String>,
    name: &str,
    args: &mut dyn Iterator<Item = OsString>,
) -> Result<()> {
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
}

fn take_root(slot: &mut Option<PathBuf>, args: &mut dyn Iterator<Item = OsString>) -> Result<()> {
    if slot.is_some() {
        return Err("--root specified more than once".into());
    }
    let raw = args
        .next()
        .filter(|value| !value.as_encoded_bytes().starts_with(b"-"))
        .ok_or("--root requires a path")?;
    *slot = Some(PathBuf::from(raw));
    Ok(())
}

fn validate_options(
    root: Option<PathBuf>,
    calculators: Option<String>,
    calculators_commit: Option<String>,
    linux_sha256: Option<String>,
) -> Result<Options> {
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
    let root = match root {
        Some(path) => path,
        None => std::env::current_dir()?,
    };
    Ok(Options {
        root,
        calculators,
        calculators_commit,
        linux_sha256,
    })
}

fn parse_args(args: impl Iterator<Item = OsString>) -> Result<Options> {
    let mut args = args;
    let mut root: Option<PathBuf> = None;
    let mut calculators: Option<String> = None;
    let mut calculators_commit: Option<String> = None;
    let mut linux_sha256: Option<String> = None;
    while let Some(arg) = args.next() {
        match arg.to_str().ok_or(USAGE)? {
            "--root" => take_root(&mut root, &mut args)?,
            "--calculators" => take_value(&mut calculators, "--calculators", &mut args)?,
            "--calculators-commit" => {
                take_value(&mut calculators_commit, "--calculators-commit", &mut args)?;
            }
            "--linux-sha256" => take_value(&mut linux_sha256, "--linux-sha256", &mut args)?,
            _ => return Err(USAGE.into()),
        }
    }
    validate_options(root, calculators, calculators_commit, linux_sha256)
}

fn tracked_files(root: &Path) -> Result<Vec<String>> {
    let output = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root)
        .output()?;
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
    let mut iter = found.into_iter();
    match (iter.next(), iter.next()) {
        (Some(value), None) => Ok(value),
        (None, _) => Err(format!("{VERIFY_WORKFLOW} has no {key} entry").into()),
        (Some(_), Some(_)) => Err(format!("{VERIFY_WORKFLOW} has multiple {key} entries").into()),
    }
}

fn is_link_end(rest: &str) -> bool {
    rest.bytes().next().is_none_or(|byte| {
        matches!(
            byte,
            b'/' | b')'
                | b']'
                | b'?'
                | b'#'
                | b'"'
                | b'\''
                | b'`'
                | b'>'
                | b','
                | b';'
                | b':'
                | b'.'
        ) || byte.is_ascii_whitespace()
    })
}

fn skill_commits_in_text(text: &str, commits: &mut BTreeSet<String>) -> Result<()> {
    let mut cursor = 0;
    while let Some(offset) = text[cursor..].find(SKILL_LINK_PREFIX) {
        let commit_start = cursor + offset + SKILL_LINK_PREFIX.len();
        let commit_end = commit_start + 40;
        if let Some(candidate) = text.get(commit_start..commit_end)
            && is_ascii_hex(candidate, 40)
            && let Some(after_suffix) = text[commit_end..].strip_prefix(SKILL_LINK_SUFFIX)
            && is_link_end(after_suffix)
        {
            if !is_lower_hex(candidate, 40) {
                return Err(format!(
                    "calculators commit link under .claude/skills must use lower-case hex, got '{candidate}'"
                )
                .into());
            }
            commits.insert(candidate.to_owned());
            cursor = commit_end + SKILL_LINK_SUFFIX.len();
        } else {
            cursor = commit_start;
        }
    }
    Ok(())
}

fn find_skill_commit(root: &Path, files: &[String]) -> Result<String> {
    let mut commits = BTreeSet::new();
    for relative in files {
        if !relative.starts_with(SKILLS_PREFIX) {
            continue;
        }
        if let Some((_, text)) = read_tracked_text(root, relative)? {
            skill_commits_in_text(&text, &mut commits)?;
        }
    }
    let list: Vec<String> = commits.into_iter().collect();
    match list.as_slice() {
        [] => Err("no calculators commit link found under .claude/skills".into()),
        [commit] => Ok(commit.clone()),
        _ => Err(format!(
            "multiple calculators commits found under .claude/skills: {}",
            list.join(", ")
        )
        .into()),
    }
}

fn read_current_pins(root: &Path, files: &[String], new_version: &str) -> Result<CurrentPins> {
    if !files.iter().any(|relative| relative == VERIFY_WORKFLOW) {
        return Err(format!("{VERIFY_WORKFLOW} is not tracked").into());
    }
    let (_, workflow) = read_tracked_text(root, VERIFY_WORKFLOW)?
        .ok_or_else(|| format!("{VERIFY_WORKFLOW} is missing or not UTF-8 text"))?;
    let version = read_workflow_value(&workflow, "CALCULATORS_VERSION")?;
    if !is_version(&version) {
        return Err(format!(
            "{VERIFY_WORKFLOW} CALCULATORS_VERSION must be X.Y.Z, got '{version}'"
        )
        .into());
    }
    let sha256 = read_workflow_value(&workflow, "CALCULATORS_SHA256")?;
    if !is_lower_hex(&sha256, 64) {
        return Err(format!(
            "{VERIFY_WORKFLOW} CALCULATORS_SHA256 must be 64 lower-case hex digits, got '{sha256}'"
        )
        .into());
    }
    if new_version == version {
        return Err(format!("--calculators must differ from the current version {version}").into());
    }
    let commit = find_skill_commit(root, files)?;
    Ok(CurrentPins {
        version,
        commit,
        sha256,
    })
}

fn has_version_boundary(bytes: &[u8], start: usize, end: usize) -> bool {
    let before_digit = start > 0 && bytes[start - 1].is_ascii_digit();
    let before_dot_digit =
        start >= 2 && bytes[start - 1] == b'.' && bytes[start - 2].is_ascii_digit();
    let after_digit = end < bytes.len() && bytes[end].is_ascii_digit();
    let after_dot_digit =
        end + 1 < bytes.len() && bytes[end] == b'.' && bytes[end + 1].is_ascii_digit();
    !(before_digit || before_dot_digit || after_digit || after_dot_digit)
}

fn replace_whole_version(text: &str, old: &str, new: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0;
    while let Some(offset) = text[cursor..].find(old) {
        let start = cursor + offset;
        let end = start + old.len();
        out.push_str(&text[cursor..start]);
        if has_version_boundary(bytes, start, end) {
            out.push_str(new);
        } else {
            out.push_str(old);
        }
        cursor = end;
    }
    out.push_str(&text[cursor..]);
    out
}

fn collect_remaining(remaining: &mut Vec<String>, relative: &str, text: &str, old_version: &str) {
    for (index, line) in text.lines().enumerate() {
        if line.contains(old_version) {
            remaining.push(format!("{relative}:{}:{line}", index + 1));
        }
    }
}

fn plan_edits(
    root: &Path,
    files: &[String],
    pins: &CurrentPins,
    options: &Options,
) -> Result<RepinPlan> {
    let mut writes = Vec::new();
    let mut remaining = Vec::new();
    for relative in files {
        let Some((path, text)) = read_tracked_text(root, relative)? else {
            continue;
        };
        if is_release_notes(relative) {
            collect_remaining(&mut remaining, relative, &text, &pins.version);
            continue;
        }
        let mut updated = text
            .replace(&pins.commit, &options.calculators_commit)
            .replace(&pins.sha256, &options.linux_sha256);
        if is_version_scope(relative) {
            updated = replace_whole_version(&updated, &pins.version, &options.calculators);
        }
        collect_remaining(&mut remaining, relative, &updated, &pins.version);
        if updated != text {
            writes.push((path, updated));
        }
    }
    Ok(RepinPlan { writes, remaining })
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
    let pins = read_current_pins(&root, &files, &options.calculators)?;
    // Prepare every edit before modifying any file so a read or confinement
    // failure leaves the checkout untouched.
    let plan = plan_edits(&root, &files, &pins, &options)?;
    for (path, updated) in &plan.writes {
        replace_file(path, updated)?;
    }
    if !plan.remaining.is_empty() {
        let mut body = plan.remaining.join("\n");
        body.push('\n');
        io::stdout().write_all(platform_text(&body).as_bytes())?;
    }
    eprintln!(
        "repin: {} -> {}, updated {} file(s), {} line(s) still contain {}",
        pins.version,
        options.calculators,
        plan.writes.len(),
        plan.remaining.len(),
        pins.version
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::parse_args;
    use super::read_tracked_text;
    use super::read_workflow_value;
    use super::replace_whole_version;
    use super::skill_commits_in_text;
    use super::tracked_files;
    use std::collections::BTreeSet;
    use std::ffi::OsString;
    use std::fs;
    use tempfile::tempdir;

    const COMMIT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const SHA: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

    fn invalid_os_string() -> OsString {
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStringExt;
            OsString::from_wide(&[0xD800])
        }
        #[cfg(not(windows))]
        {
            use std::os::unix::ffi::OsStringExt;
            OsString::from_vec(vec![0xff])
        }
    }

    fn base_args() -> Vec<OsString> {
        vec![
            OsString::from("--calculators"),
            OsString::from("2.3.7"),
            OsString::from("--calculators-commit"),
            OsString::from(COMMIT),
            OsString::from("--linux-sha256"),
            OsString::from(SHA),
        ]
    }

    fn parse_err(args: Vec<OsString>) -> String {
        match parse_args(args.into_iter()) {
            Ok(_) => panic!("expected parse_args error"),
            Err(error) => error.to_string(),
        }
    }

    #[test]
    fn parse_args_defaults_root_and_refuses_bad_flags() {
        let ok = parse_args(base_args().into_iter()).expect("valid args");
        assert_eq!(ok.calculators, "2.3.7");

        let mut non_utf8_flag = vec![invalid_os_string()];
        non_utf8_flag.extend(base_args());
        assert!(!parse_err(non_utf8_flag).is_empty());

        let non_utf8_value = vec![
            OsString::from("--calculators"),
            invalid_os_string(),
            OsString::from("--calculators-commit"),
            OsString::from(COMMIT),
            OsString::from("--linux-sha256"),
            OsString::from(SHA),
        ];
        assert!(parse_err(non_utf8_value).contains("valid UTF-8"));

        let mut dup_flag = base_args();
        dup_flag.extend([OsString::from("--calculators"), OsString::from("2.3.8")]);
        assert!(parse_err(dup_flag).contains("more than once"));

        let mut dup_root = vec![
            OsString::from("--root"),
            OsString::from("a"),
            OsString::from("--root"),
            OsString::from("b"),
        ];
        dup_root.extend(base_args());
        assert!(parse_err(dup_root).contains("more than once"));

        let dash_root = vec![OsString::from("--root"), OsString::from("-bad")];
        assert!(parse_err(dash_root).contains("requires a path"));

        let missing_value = vec![OsString::from("--calculators")];
        assert!(parse_err(missing_value).contains("requires a value"));

        let mut unknown = base_args();
        unknown.push(OsString::from("--unknown"));
        assert!(!parse_err(unknown).is_empty());

        assert!(!parse_err(Vec::new()).is_empty());
        assert!(!parse_err(base_args()[..2].to_vec()).is_empty());
        assert!(!parse_err(base_args()[..4].to_vec()).is_empty());
    }

    #[test]
    fn tracked_files_and_read_tracked_text_handle_missing_and_non_files() {
        let dir = tempdir().expect("tempdir");
        assert!(
            tracked_files(dir.path())
                .expect_err("non-git dir")
                .to_string()
                .contains("git ls-files -z failed")
        );
        assert!(
            read_tracked_text(dir.path(), "missing.md")
                .expect("missing read")
                .is_none()
        );
        fs::create_dir(dir.path().join("subdir")).expect("mkdir");
        assert!(
            read_tracked_text(dir.path(), "subdir")
                .expect("dir read")
                .is_none()
        );
    }

    #[test]
    fn replace_whole_version_guards_four_part_versions_and_keeps_prose_period() {
        let input = "2.3.6 v2.3.6 2.3.6. 2.3.6. Next 12.3.6 2.3.60 1.2.3.6 2.3.6.1";
        assert_eq!(
            replace_whole_version(input, "2.3.6", "2.3.7"),
            "2.3.7 v2.3.7 2.3.7. 2.3.7. Next 12.3.6 2.3.60 1.2.3.6 2.3.6.1"
        );
    }

    #[test]
    fn skill_commits_enforces_suffix_boundary_and_lower_case_hex() {
        let mut commits = BTreeSet::new();
        let text = format!(
            "https://example.invalid/australian-accounting/tree/main/packages/australian-tax-calculators \
             https://example.invalid/australian-accounting/tree/{COMMIT}/packages/australian-tax-calculators-extra \
             https://example.invalid/australian-accounting/tree/{COMMIT}/packages/australian-tax-calculators"
        );
        skill_commits_in_text(&text, &mut commits).expect("valid links");
        assert_eq!(commits.len(), 1);
        assert!(commits.contains(COMMIT));

        let upper = COMMIT.to_ascii_uppercase();
        let bad = format!(
            "https://example.invalid/australian-accounting/tree/{upper}/packages/australian-tax-calculators"
        );
        let mut bad_commits = BTreeSet::new();
        assert!(
            skill_commits_in_text(&bad, &mut bad_commits)
                .expect_err("uppercase commit")
                .to_string()
                .contains("lower-case hex")
        );
    }

    #[test]
    fn read_workflow_value_accepts_unquoted_entry() {
        let value = read_workflow_value("CALCULATORS_VERSION: 2.3.6\n", "CALCULATORS_VERSION")
            .expect("unquoted value");
        assert_eq!(value, "2.3.6");
    }
}
