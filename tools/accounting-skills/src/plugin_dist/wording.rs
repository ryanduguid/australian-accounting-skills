// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! The directory checks the final text of every file, including the listing.
//! Each replacement names its files and expected count so a changed passage
//! stops the build until its directory wording has been reviewed again.

use super::Files;
use crate::Result;
use serde::Deserialize;
use std::num::NonZeroUsize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    paths: Vec<String>,
    edits: Vec<(NonZeroUsize, String, String)>,
}

pub(super) fn reword(files: &mut Files, table: &str) -> Result<()> {
    let groups: Vec<Group> =
        serde_json::from_str(table).map_err(|error| format!("wording.json: {error}"))?;
    for group in groups {
        for path in group.paths {
            let bytes = files.get_mut(&path).ok_or_else(|| {
                format!("wording.json names {path}, which the plugin does not ship")
            })?;
            let mut text = std::str::from_utf8(bytes)?.to_owned();
            for (expected, source, replacement) in &group.edits {
                let copies = text.matches(source).count();
                if source.is_empty() || copies != expected.get() {
                    return Err(format!(
                        "{path} has {copies} copies of a passage in wording.json, expected {expected}: {source}"
                    )
                    .into());
                }
                text = text.replace(source, replacement);
            }
            *bytes = text.into_bytes();
        }
    }
    Ok(())
}

// The directory skill name and the folder containing it must agree.
pub(super) fn rename_skill(files: &mut Files) -> Result<()> {
    let old = "skills/au-xero-mcp-safety-guardrails/";
    let paths: Vec<_> = files
        .keys()
        .filter(|p| p.starts_with(old))
        .cloned()
        .collect();
    for path in paths {
        let new = path.replacen(old, "skills/au-xero-connector-safety-guardrails/", 1);
        if files.contains_key(&new) {
            return Err(format!("the directory already contains {new}").into());
        }
        let bytes = files.remove(&path).expect("listed skill file");
        files.insert(new, bytes);
    }
    Ok(())
}

const REFUSED: [&str; 26] = [
    "australian-tax-calculators",
    "aus-accounting",
    "install",
    "download",
    "marketplace add",
    "git clone",
    "look it up",
    "look up a rule",
    "search stylemanual",
    "check that pdf",
    "claude.md",
    "claude.local.md",
    "agents.md",
    "gemini.md",
    ".env",
    "<http",
    ".mcp.json",
    "settings.json",
    "settings.local.json",
    "sessionstart",
    "sessionend",
    "subagentstop",
    "precompact",
    "pretooluse",
    "posttooluse",
    "userpromptsubmit",
];

/// The package managers and shell commands refused as whole words.
const REFUSED_WORDS: [&str; 24] = [
    "npm", "npx", "pnpm", "yarn", "pip", "pip3", "pipx", "uv", "uvx", "cargo", "brew", "homebrew",
    "winget", "apt", "docker", "bun", "deno", "curl", "wget", "bash", "sudo", "chmod", "pytest",
    "mcp",
];

/// The first phrase of `REFUSED`, word of `REFUSED_WORDS` or `code_shape` in
/// `text`. They cover what the directory's refusals name; its full list is not
/// public.
pub(super) fn refused_word(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    REFUSED
        .into_iter()
        .find(|phrase| lower.contains(phrase))
        .or_else(|| {
            lower
                .split(|c: char| !c.is_alphanumeric())
                .find(|word| REFUSED_WORDS.contains(word))
        })
        .or_else(|| code_shape(text))
        .map(str::to_owned)
}

/// The first shell variable (`$TOKEN`, `${name}`, `$(date)`), long option
/// (`--name`), character code (`&#39;`), browser object (`window.top`) or link
/// other than a plain `[text](target)`. A price such as $1 is none of them.
fn code_shape(text: &str) -> Option<&str> {
    let named = |rest: &str| rest.starts_with(|c: char| c.is_ascii_alphabetic());
    text.char_indices().find_map(|(at, _)| {
        let shape = &text[at..];
        let code = shape
            .strip_prefix('&')
            .and_then(|rest| rest.split_once(';'))
            .filter(|(code, _)| {
                !code.is_empty() && code.bytes().all(|b| b == b'#' || b.is_ascii_alphanumeric())
            });
        let found = code.is_some()
            || shape
                .strip_prefix('$')
                .is_some_and(|rest| rest.starts_with(['{', '_', '(']) || named(rest))
            || shape.strip_prefix("--").is_some_and(named)
            || ["window.", "document."]
                .iter()
                .any(|object| shape.strip_prefix(object).is_some_and(named))
            || shape.starts_with("][")
            || shape
                .strip_prefix("](")
                .and_then(|rest| rest.split(')').next())
                .is_some_and(|target| target.contains(|c: char| c.is_whitespace() || c == '<'));
        found.then(|| {
            shape
                .split(|c: char| c.is_whitespace() || c == '`')
                .next()
                .unwrap_or(shape)
        })
    })
}
