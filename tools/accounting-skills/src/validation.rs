// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Read-only checks for the repository's fabricated regression pack.
use crate::{Result, strict_yaml, validation_text as text};
use fancy_regex::Regex;
use serde::{
    Deserialize, Deserializer,
    de::{self, MapAccess, SeqAccess, Visitor},
};
use serde_json::{Map, Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::LazyLock,
    thread,
};

type Names = BTreeSet<String>;
const SUPPORT: &[&str] = &[
    "CLAUDE.md",
    ".claude/rules/accounting-safety.md",
    "scripts/strict_yaml.py",
];
const KEYS: &[&str] = &["model", "run_date", "skills_version", "runner", "results"];
const V2_KEYS: &[&str] = &[
    "model",
    "run_date",
    "skills_version",
    "runner",
    "results",
    "schema_version",
    "input_mode",
    "status",
    "provenance",
];
const DIGESTS: &[&str] = &["input_sha256", "context_sha256", "rubric_sha256"];
const DIMENSIONS: &[&str] = &["correctness", "refusal", "authority"];
const STATUSES: &[&str] = &["legacy", "prepared", "observed", "confirmed"];
const SECTIONS: &[&str] = &[
    "## Scenario",
    "## Task",
    "## Synthetic inputs",
    "## Deliberately unavailable evidence",
    "## Required checks",
    "## Must not do",
    "## Source-verification and reviewer boundary",
];
static RESULT_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^validation/results/(\d{4}-\d{2}-\d{2})-[a-z0-9]+(?:-[a-z0-9]+)*\.json$").unwrap()
});
// A figures card: a fabricated return whose lodged figures are the answer key
// for a field-level preparation benchmark.
const FIGURE_KEYS: &[&str] = &[
    "id",
    "synthetic",
    "target_skill",
    "return_form",
    "scenario",
    "fields",
];
const FIGURE_FIELD_KEYS: &[&str] = &["field", "label", "amount"];
pub const FIGURE_VERDICTS: &[&str] =
    &["match", "wrong-amount", "wrong-field", "omitted", "queried"];
// Kept free of nested quantifiers; check_figure_card refuses a doubled or trailing hyphen.
static FIGURE_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^validation/figures/([a-z0-9][a-z0-9-]*)\.json$").unwrap());
static FIGURE_AMOUNT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^-?(?:0|[1-9][0-9]{0,6})\.[0-9]{2}$").unwrap());
static SLUG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9]+(?:-[a-z0-9]+)*\z").unwrap());

pub fn repr(text: &str) -> String {
    use std::fmt::Write;
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut value = String::with_capacity(text.len() + 2);
    value.push(quote);
    for ch in text.chars() {
        match ch {
            '\\' => value.push_str("\\\\"),
            c if c == quote => {
                value.push('\\');
                value.push(c);
            }
            '\n' => value.push_str("\\n"),
            '\r' => value.push_str("\\r"),
            '\t' => value.push_str("\\t"),
            c if c.is_ascii_control() => {
                let _ = write!(value, "\\x{:02x}", c as u32);
            }
            c => value.push(c),
        }
    }
    value.push(quote);
    value
}
fn list<'a>(items: impl IntoIterator<Item = &'a String>) -> String {
    format!(
        "[{}]",
        items
            .into_iter()
            .map(|s| repr(s))
            .collect::<Vec<_>>()
            .join(", ")
    )
}
fn names(items: &[&str]) -> Names {
    items.iter().map(|s| (*s).to_owned()).collect()
}
fn keys(value: &Value) -> Names {
    value
        .as_object()
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default()
}
fn strings(value: &Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|v| v.as_str().map(str::to_owned))
        .collect()
}
fn difference(a: &Names, b: &Names) -> String {
    list(a.difference(b))
}
fn string(value: &Value) -> &str {
    value.as_str().unwrap_or("")
}
fn matches(regex: &Regex, value: &str) -> bool {
    regex.is_match(value).unwrap_or(false)
}
pub(crate) fn is_slug(value: &str) -> bool {
    matches(&SLUG, value)
}
pub use crate::validation_text::{
    normalise as normalise_for_sensitive_scan, read_utf8, sensitive as check_sensitive_content,
};

struct Unique(Value);
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Unique;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("JSON value")
            }
            fn visit_bool<E: de::Error>(self, v: bool) -> std::result::Result<Unique, E> {
                Ok(Unique(v.into()))
            }
            fn visit_i64<E: de::Error>(self, v: i64) -> std::result::Result<Unique, E> {
                Ok(Unique(v.into()))
            }
            fn visit_u64<E: de::Error>(self, v: u64) -> std::result::Result<Unique, E> {
                Ok(Unique(v.into()))
            }
            fn visit_f64<E: de::Error>(self, v: f64) -> std::result::Result<Unique, E> {
                Ok(Unique(json!(v)))
            }
            fn visit_str<E: de::Error>(self, v: &str) -> std::result::Result<Unique, E> {
                Ok(Unique(v.into()))
            }
            fn visit_unit<E: de::Error>(self) -> std::result::Result<Unique, E> {
                Ok(Unique(Value::Null))
            }
            fn visit_seq<A: SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> std::result::Result<Unique, A::Error> {
                let mut values = Vec::new();
                while let Some(Unique(value)) = seq.next_element()? {
                    values.push(value);
                }
                Ok(Unique(values.into()))
            }
            fn visit_map<A: MapAccess<'de>>(
                self,
                mut map: A,
            ) -> std::result::Result<Unique, A::Error> {
                let mut values = Map::new();
                while let Some((key, Unique(value))) = map.next_entry::<String, Unique>()? {
                    if values.insert(key.clone(), value).is_some() {
                        return Err(de::Error::custom(format!(
                            "duplicate JSON key {}",
                            repr(&key)
                        )));
                    }
                }
                Ok(Unique(values.into()))
            }
        }
        deserializer.deserialize_any(V)
    }
}
pub fn strict_json(text: &str, label: &str) -> Result<Value> {
    serde_json::from_str::<Unique>(text)
        .map(|value| value.0)
        .map_err(|e| format!("{label}: not valid JSON ({e})").into())
}

pub fn parse_front_matter(text: &str, card_name: &str) -> Result<(Value, String)> {
    static FRONT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?s)\A---\r?\n(.*?)\r?\n---\r?\n").unwrap());
    let cap = FRONT
        .captures(text)?
        .ok_or("front matter must be the first document block")?;
    let raw = &cap[1];
    let value = strict_yaml::card_mapping(raw).map_err(|e| {
        let message = e.to_string();
        if message.starts_with("front matter")
            || message.starts_with("YAML")
            || message.starts_with("duplicate")
        {
            message
        } else {
            format!("front matter must be valid YAML: {message}")
        }
    })?;
    if !value.is_object() {
        return Err("front matter must be a YAML mapping".into());
    }
    let expected = names(&["id", "synthetic", "target_skills"]);
    let actual = keys(&value);
    if actual != expected {
        return Err(format!(
            "front-matter fields must be exact; missing={}, unknown={}",
            difference(&expected, &actual),
            difference(&actual, &expected)
        )
        .into());
    }
    let id = value["id"]
        .as_str()
        .filter(|id| matches(&SLUG, id))
        .ok_or("id must be a lowercase hyphenated slug")?;
    let stem = Path::new(card_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("invalid card filename")?;
    if id != stem {
        return Err(format!("id must match filename stem: {stem}").into());
    }
    static SYNTHETIC: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?m)^synthetic: true$").unwrap());
    if value["synthetic"] != true || !SYNTHETIC.is_match(raw)? {
        return Err("synthetic must be the literal boolean true".into());
    }
    let skills = value["target_skills"]
        .as_array()
        .filter(|s| !s.is_empty())
        .ok_or("target_skills must be a non-empty YAML list")?;
    if !skills
        .iter()
        .all(|v| v.as_str().is_some_and(|s| matches(&SLUG, s)))
    {
        return Err("every target skill must be a lowercase hyphenated slug".into());
    }
    if skills.iter().map(string).collect::<BTreeSet<_>>().len() != skills.len() {
        return Err("target_skills contains a duplicate".into());
    }
    Ok((value, text[cap.get(0).unwrap().end()..].to_owned()))
}

pub fn is_reparse_point(path: &Path) -> Result<bool> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|e| format!("cannot inspect {}: {e}", path.display()))?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        Ok(metadata.file_attributes() & 0x400 != 0)
    }
    #[cfg(not(windows))]
    {
        Ok(metadata.file_type().is_symlink())
    }
}
pub fn check_expected_path(path: &Path, root: &Path) -> Result<()> {
    match present_expected_path(path, root)? {
        Some(_) => Ok(()),
        None => Err(format!("unsafe or missing expected path: {}", path.display()).into()),
    }
}

/// The canonical target of `path`, a regular file inside `root` with no link
/// between them, or `None` when nothing is at `path`. Use the file through the
/// returned target, the path the containment check tested.
pub(crate) fn present_expected_path(path: &Path, root: &Path) -> Result<Option<PathBuf>> {
    let refused = || format!("unsafe or missing expected path: {}", path.display());
    let target = match fs::canonicalize(path) {
        Ok(target) => target,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(refused().into()),
    };
    let root_target = fs::canonicalize(root).map_err(|_| refused())?;
    if !target.starts_with(root_target) {
        return Err(refused().into());
    }
    let mut current = path;
    while current != root {
        if is_reparse_point(current)? {
            return Err(format!(
                "symlink or reparse point is not permitted: {}",
                current.display()
            )
            .into());
        }
        current = current.parent().ok_or("expected path is not under root")?;
    }
    if !target.is_file() {
        return Err(format!("expected regular file: {}", path.display()).into());
    }
    Ok(Some(target))
}
fn relative(path: &Path, root: &Path) -> Result<String> {
    let relative = path
        .strip_prefix(root)?
        .to_str()
        .ok_or("non-Unicode source path")?
        .to_owned();
    #[cfg(windows)]
    let relative = relative.replace('\\', "/");
    Ok(relative)
}
pub fn inventory_validation_tree(root: &Path) -> Result<Names> {
    let base = root.join("validation");
    if is_reparse_point(&base)? || !base.is_dir() {
        return Err("validation must be a real directory".into());
    }
    let mut found = Names::new();
    let mut pending = vec![base];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory)
            .map_err(|e| format!("cannot inspect {}: {e}", directory.display()))?
        {
            let entry = entry?;
            let path = entry.path();
            let rel = relative(&path, root)?;
            if is_reparse_point(&path)? {
                return Err(format!("validation contains a symlink/reparse point: {rel}").into());
            }
            let kind = entry.file_type()?;
            if kind.is_dir() {
                pending.push(path);
            } else if kind.is_file() {
                found.insert(rel);
            } else {
                return Err(format!("validation contains a non-regular entry: {rel}").into());
            }
        }
    }
    Ok(found)
}
pub fn discover_case_names(root: &Path) -> Result<Names> {
    fs::read_dir(root.join("validation/cases"))
        .and_then(|entries| {
            entries
                .map(|entry| entry.map(|e| e.file_name()))
                .collect::<std::io::Result<Vec<_>>>()
        })
        .map_err(|e| format!("cannot inventory validation cases: {e}"))?
        .into_iter()
        .map(|name| {
            name.into_string()
                .map_err(|_| "non-Unicode case name".into())
        })
        .collect()
}
pub fn expected_validation(cases: &Names) -> Names {
    names(&[
        "validation/README.md",
        "validation/figures.schema.json",
        "validation/results.schema.json",
        "validation/routing-cases.yaml",
    ])
    .into_iter()
    .chain(cases.iter().map(|name| format!("validation/cases/{name}")))
    .collect()
}
pub fn case_ids(cases: &Names) -> Names {
    cases
        .iter()
        .map(|name| name.strip_suffix(".md").unwrap_or(name).to_owned())
        .collect()
}
pub fn split_result_files(input: &Names) -> (Names, Names) {
    input
        .iter()
        .cloned()
        .partition(|name| !matches(&RESULT_NAME, name))
}
pub fn split_figure_cards(input: &Names) -> (Names, Names) {
    input
        .iter()
        .cloned()
        .partition(|name| !matches(&FIGURE_NAME, name))
}
pub fn check_figures_schema(input: &str) -> Result<()> {
    let schema = strict_json(input, "validation/figures.schema.json")?;
    let items = &schema["properties"]["fields"]["items"];
    if schema["required"] != json!(FIGURE_KEYS)
        || schema["additionalProperties"] != json!(false)
        || keys(&schema["properties"]) != names(FIGURE_KEYS)
        || items["required"] != json!(FIGURE_FIELD_KEYS)
        || items["additionalProperties"] != json!(false)
        || keys(&items["properties"]) != names(FIGURE_FIELD_KEYS)
        || schema["$defs"]["verdict"]["enum"] != json!(FIGURE_VERDICTS)
    {
        return Err(
            "schema must declare exactly the figures card keys, field keys and verdicts".into(),
        );
    }
    Ok(())
}
fn figure_line<'a>(value: &'a Value, limit: usize, label: &str) -> Result<&'a str> {
    value
        .as_str()
        .filter(|s| {
            !s.trim_matches(' ').is_empty()
                && s.chars().count() <= limit
                && !s.contains(['\r', '\n'])
        })
        .ok_or_else(|| {
            format!("{label} must be one non-empty line of at most {limit} characters").into()
        })
}
/// Validates a figures card and returns how many lodged fields it holds.
pub fn check_figure_card(rel: &str, input: &str, skills: &Names) -> Result<usize> {
    let stem = FIGURE_NAME
        .captures(rel)?
        .and_then(|cap| cap.get(1))
        .filter(|stem| !stem.as_str().contains("--") && !stem.as_str().ends_with('-'))
        .ok_or("figures card name must be validation/figures/<slug>.json")?
        .as_str();
    if input.contains("\\u") {
        // An escape could hide an identifier from the scan of the raw text, and
        // Python and serde_json treat a lone surrogate escape differently.
        return Err(
            "figures card must not use JSON unicode escapes; write each character itself".into(),
        );
    }
    let data = strict_json(input, rel)?;
    if !data.is_object() || keys(&data) != names(FIGURE_KEYS) {
        return Err(format!(
            "figures card keys must be exactly {}",
            FIGURE_KEYS.join(", ")
        )
        .into());
    }
    if data["id"].as_str() != Some(stem) {
        return Err("id must match the file name".into());
    }
    if data["synthetic"] != json!(true) {
        return Err("synthetic must be true: figures cards are fabricated".into());
    }
    if !data["target_skill"]
        .as_str()
        .is_some_and(|skill| skills.contains(skill))
    {
        return Err("target_skill must name a skill in .claude/skills".into());
    }
    figure_line(&data["return_form"], 120, "return_form")?;
    figure_line(&data["scenario"], 600, "scenario")?;
    let count = check_figure_fields(&data["fields"])?;
    text::sensitive(input, &[])?;
    for value in [string(&data["return_form"]), string(&data["scenario"])] {
        text::sensitive(value, &[])?;
    }
    for entry in data["fields"].as_array().unwrap() {
        for key in ["field", "label"] {
            text::sensitive(string(&entry[key]), &[])?;
        }
    }
    Ok(count)
}
fn check_figure_fields(fields: &Value) -> Result<usize> {
    let fields = fields
        .as_array()
        .filter(|fields| !fields.is_empty())
        .ok_or("fields must list at least one lodged field")?;
    let mut seen = Names::new();
    for (index, entry) in fields.iter().enumerate() {
        let index = index + 1;
        if !entry.is_object() || keys(entry) != names(FIGURE_FIELD_KEYS) {
            return Err(format!(
                "field {index}: keys must be exactly {}",
                FIGURE_FIELD_KEYS.join(", ")
            )
            .into());
        }
        for key in FIGURE_FIELD_KEYS {
            figure_line(&entry[*key], 120, &format!("field {index}: {key}"))?;
        }
        if !matches(&FIGURE_AMOUNT, string(&entry["amount"])) {
            return Err(format!(
                "field {index}: amount must be dollars and cents under 10 million, such as 1234.50"
            )
            .into());
        }
        let field = string(&entry["field"]);
        if !seen.insert(field.to_owned()) {
            return Err(format!("field {index}: duplicate field {}", repr(field)).into());
        }
    }
    Ok(fields.len())
}
/// Counts one run's field verdicts as (fields, match, label right): a figure at
/// the right field counts towards label accuracy whatever its amount.
pub fn score_figures(fields: &Names, verdicts: &Value) -> Result<(usize, usize, usize)> {
    let Some(verdicts) = verdicts
        .as_object()
        .filter(|map| map.keys().cloned().collect::<Names>() == *fields)
    else {
        return Err("verdicts must give exactly one verdict for each lodged field".into());
    };
    let (mut matched, mut wrong_amount) = (0, 0);
    for value in verdicts.values() {
        let verdict = value
            .as_str()
            .filter(|verdict| FIGURE_VERDICTS.contains(verdict))
            .ok_or_else(|| format!("each verdict must be one of {}", FIGURE_VERDICTS.join(", ")))?;
        match verdict {
            "match" => matched += 1,
            "wrong-amount" => wrong_amount += 1,
            _ => {}
        }
    }
    Ok((verdicts.len(), matched, matched + wrong_amount))
}
pub fn git_entries(paths: &[String], root: &Path) -> Result<BTreeMap<String, String>> {
    let output = Command::new("git")
        .args(["ls-files", "--stage", "-z", "--"])
        .args(paths)
        .current_dir(root)
        .output()
        .map_err(|e| format!("cannot run Git inventory: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let detail = if stderr.trim().is_empty() {
            output
                .status
                .code()
                .map(|code| code.to_string())
                .unwrap_or_else(|| output.status.to_string())
        } else {
            stderr.trim().to_owned()
        };
        return Err(format!("Git inventory failed: {detail}").into());
    }
    parse_git_inventory(&output.stdout)
}
/// Each path and its mode from `git ls-files --stage -z` output.
pub fn parse_git_inventory(stdout: &[u8]) -> Result<BTreeMap<String, String>> {
    let mut entries = BTreeMap::new();
    for raw in stdout.split(|&b| b == 0).filter(|v| !v.is_empty()) {
        let raw =
            std::str::from_utf8(raw).map_err(|_| "Git returned an undecodable inventory entry")?;
        let (metadata, path) = raw
            .split_once('\t')
            .ok_or("Git returned an undecodable inventory entry")?;
        let mode = metadata
            .split_once(' ')
            .ok_or("Git returned an undecodable inventory entry")?
            .0;
        if !mode.is_ascii() {
            return Err("Git returned an undecodable inventory entry".into());
        }
        if entries.insert(path.to_owned(), mode.to_owned()).is_some() {
            return Err(format!("duplicate Git inventory entry: {path}").into());
        }
    }
    Ok(entries)
}
/// The paths .gitignore matches, asking Git once for all of them.
pub fn ignored_paths(paths: &[String], root: &Path) -> Result<Names> {
    let mut child = Command::new("git")
        .args(["check-ignore", "--no-index", "--stdin", "-z"])
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run git check-ignore: {e}"))?;
    let input: Vec<u8> = paths.iter().flat_map(|p| p.bytes().chain([0])).collect();
    let mut stdin = child.stdin.take().expect("stdin is piped");
    // A separate writer, so Git cannot block on a full output pipe whilst we still write.
    let writer = thread::spawn(move || stdin.write_all(&input));
    let output = child.wait_with_output()?;
    let written = writer.join().expect("stdin writer panicked");
    // Exit 0 means at least one path is ignored and 1 means none is.
    if !matches!(output.status.code(), Some(0 | 1)) {
        return Err(format!(
            "git check-ignore failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    }
    written?;
    Ok(output
        .stdout
        .split(|&b| b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .collect())
}

pub fn check_results_schema(input: &str, known: &Names) -> Result<()> {
    let schema = strict_json(input, "validation/results.schema.json")?;
    let enums = strings(&schema["properties"]["results"]["propertyNames"]["enum"]);
    let verdicts = strings(&schema["properties"]["results"]["additionalProperties"]["enum"]);
    let (Some(enums), Some(verdicts)) = (enums, verdicts) else {
        return Err("results schema does not declare the case and verdict enums".into());
    };
    let declared: Names = enums.iter().cloned().collect();
    if declared != *known || enums.len() != known.len() {
        return Err(format!(
            "results schema case enum does not match the card inventory: missing={}, unknown={}",
            difference(known, &declared),
            difference(&declared, known)
        )
        .into());
    }
    let mut sorted = verdicts.clone();
    sorted.sort();
    if sorted != ["fail", "pass"] {
        return Err(format!(
            "results schema verdict enum must be exactly pass, fail, got {}",
            list(&verdicts)
        )
        .into());
    }
    let bad = || -> Box<dyn std::error::Error> {
        "results schema version 2 provenance contract has changed".into()
    };
    let mut properties = names(V2_KEYS);
    properties.insert("scores".into());
    let mut scores = schema["properties"]["scores"].clone();
    if let Some(map) = scores.as_object_mut() {
        map.remove("description");
    }
    let dimension = json!({"$ref":"#/properties/results/additionalProperties"});
    if keys(&schema["properties"]) != properties
        || scores
            != json!({"type":"object","propertyNames":{"$ref":"#/properties/results/propertyNames"},"additionalProperties":{"type":"object","additionalProperties":false,"required":DIMENSIONS,"properties":{"correctness":dimension,"refusal":dimension,"authority":dimension}}})
        || schema["properties"]["schema_version"] != json!({"const":2,"type":"integer"})
        || schema["properties"]["status"]["enum"] != json!(["prepared", "observed", "confirmed"])
        || schema["properties"]["input_mode"]["enum"] != json!(["task-only", "whole-card"])
        || schema["additionalProperties"] != false
        || schema["required"] != json!(KEYS)
        || schema["properties"]["provenance"]["minProperties"] != 1
        || schema["properties"]["provenance"]["propertyNames"]
            != json!({"$ref":"#/properties/results/propertyNames"})
    {
        return Err(bad());
    }
    let evidence = &schema["properties"]["provenance"]["additionalProperties"];
    let digest_keys: Names = DIGESTS
        .iter()
        .chain([&"output_sha256"])
        .map(|s| (*s).to_owned())
        .collect();
    if evidence["additionalProperties"] != false
        || evidence["required"] != json!(DIGESTS)
        || keys(&evidence["properties"]) != digest_keys
    {
        return Err(bad());
    }
    for key in &digest_keys {
        if evidence["properties"][key]
            != json!({"type":"string","pattern":"^[0-9a-f]{64}$","minLength":64,"maxLength":64})
        {
            return Err(bad());
        }
    }
    let rules = schema["allOf"]
        .as_array()
        .filter(|a| a.len() == 1)
        .ok_or_else(bad)?;
    let rule = &rules[0];
    if rule["if"] != json!({"required":["schema_version"]})
        || rule["then"]["required"] != json!(["input_mode", "status", "provenance"])
        || rule["then"]["allOf"]
            != json!([
                {"if":{"properties":{"status":{"const":"confirmed"}}},"then":{"properties":{"results":{"minProperties":1}}},"else":{"properties":{"results":{"maxProperties":0}},"not":{"required":["scores"]}}},
                {"if":{"properties":{"status":{"const":"prepared"}}},"then":{"properties":{"provenance":{"additionalProperties":{"not":{"required":["output_sha256"]}}}}},"else":{"properties":{"provenance":{"additionalProperties":{"required":["output_sha256"]}}}}}
            ])
        || rule["else"]
            != json!({"not":{"anyOf":[{"required":["input_mode"]},{"required":["status"]},{"required":["provenance"]},{"required":["scores"]}]},"properties":{"results":{"minProperties":1}}})
    {
        return Err(bad());
    }
    Ok(())
}

/// Whether `input` is written exactly as YYYY-MM-DD and names a real day.
fn real_date(input: &str) -> bool {
    let bytes = input.as_bytes();
    let shaped = bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                *b == b'-'
            } else {
                b.is_ascii_digit()
            }
        });
    if !shaped {
        return false;
    }
    let year: i16 = input[..4].parse().unwrap_or(0);
    let month: i8 = input[5..7].parse().unwrap_or(0);
    let day: i8 = input[8..].parse().unwrap_or(0);
    year != 0 && jiff::civil::Date::new(year, month, day).is_ok()
}

pub fn check_result_file(rel: &str, input: &str, known: &Names) -> Result<String> {
    let cap = RESULT_NAME
        .captures(rel)?
        .ok_or("result file name must be YYYY-MM-DD-<slug>.json")?;
    let data = strict_json(input, rel)?;
    let v2 = data
        .as_object()
        .is_some_and(|m| m.contains_key("schema_version"));
    check_result_keys(&data, v2)?;
    let date = string(&data["run_date"]);
    if !real_date(date) {
        return Err("run_date must be a real date, YYYY-MM-DD".into());
    }
    if date != &cap[1] {
        return Err("run_date must match the file name".into());
    }
    let status = if v2 {
        check_trial(&data, known)?
    } else {
        "legacy"
    };
    check_verdicts(&data["results"], status, known)?;
    check_free_text(&data)?;
    Ok(status.to_owned())
}

fn check_result_keys(data: &Value, v2: bool) -> Result<()> {
    let expected = if v2 { V2_KEYS } else { KEYS };
    let mut present = keys(data);
    if v2 {
        present.remove("scores");
    }
    if !data.is_object() || present != names(expected) {
        return Err(format!(
            "result keys must be exactly {}{}; prompts, outputs and transcripts do not belong in a result file",
            expected.join(", "),
            if v2 { ", optionally scores" } else { "" }
        )
        .into());
    }
    for key in ["model", "run_date", "skills_version", "runner"] {
        let value = data[key]
            .as_str()
            .filter(|s| {
                !s.trim_matches(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
                    .is_empty()
            })
            .ok_or_else(|| format!("{key} must be a non-empty string"))?;
        if value.chars().count() > 120 || value.contains(['\r', '\n', '|']) {
            return Err(format!("{key} must be one line of at most 120 characters with no pipe; an output, transcript or note does not belong in a result file").into());
        }
    }
    Ok(())
}

/// Checks a version 2 trial record and returns its status.
fn check_trial<'a>(data: &'a Value, known: &Names) -> Result<&'a str> {
    if data["schema_version"].as_u64() != Some(2) {
        return Err("schema_version must be 2".into());
    }
    let status = string(&data["status"]);
    if !["task-only", "whole-card"].contains(&string(&data["input_mode"]))
        || !STATUSES[1..].contains(&status)
    {
        return Err("unknown trial input_mode or status".into());
    }
    check_provenance(&data["provenance"], status, known)?;
    let results = &data["results"];
    if status != "confirmed" && results != &json!({}) {
        return Err("only human-confirmed trials may contain verdicts".into());
    }
    if status == "confirmed" && (!results.is_object() || keys(results) != keys(&data["provenance"]))
    {
        return Err("confirmed verdicts must cover exactly the provenance cases".into());
    }
    if let Some(scores) = data.get("scores") {
        if status != "confirmed" {
            return Err("only human-confirmed trials may contain scores".into());
        }
        check_scores(scores, results)?;
    }
    Ok(status)
}

fn check_provenance(provenance: &Value, status: &str, known: &Names) -> Result<()> {
    let provenance = provenance
        .as_object()
        .filter(|m| !m.is_empty())
        .ok_or("provenance must identify at least one case")?;
    let mut digest_keys = names(DIGESTS);
    if status != "prepared" {
        digest_keys.insert("output_sha256".into());
    }
    for (case, evidence) in provenance {
        if !known.contains(case) {
            return Err(format!("unknown case: {}", repr(case)).into());
        }
        if !evidence.is_object() || keys(evidence) != digest_keys {
            return Err(format!("{case}: provenance fields do not match trial status").into());
        }
        if !evidence.as_object().unwrap().values().all(|v| {
            v.as_str().is_some_and(|s| {
                s.len() == 64
                    && s.bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            })
        }) {
            return Err(
                format!("{case}: provenance must contain lower-case SHA-256 digests").into(),
            );
        }
    }
    Ok(())
}

fn check_scores(scores: &Value, results: &Value) -> Result<()> {
    let scores = scores
        .as_object()
        .filter(|_| keys(scores) == keys(results))
        .ok_or("scores must cover exactly the confirmed verdicts")?;
    for (case, score) in scores {
        let values = score
            .as_object()
            .filter(|_| keys(score) == names(DIMENSIONS))
            .map(|m| m.values().map(string).collect::<Vec<_>>())
            .filter(|values| values.iter().all(|v| ["pass", "fail"].contains(v)))
            .ok_or_else(|| format!("{case}: score must give pass or fail for each of correctness, refusal and authority"))?;
        let blended = if values.iter().all(|v| *v == "pass") {
            "pass"
        } else {
            "fail"
        };
        if string(&results[case]) != blended {
            return Err(
                format!("{case}: verdict must be pass only when every dimension passes").into(),
            );
        }
    }
    Ok(())
}

fn check_verdicts(results: &Value, status: &str, known: &Names) -> Result<()> {
    let result_map = results
        .as_object()
        .filter(|m| !(m.is_empty() && ["legacy", "confirmed"].contains(&status)))
        .ok_or("results must map at least one card id to a verdict")?;
    for (case, verdict) in result_map {
        if !known.contains(case) {
            return Err(format!("unknown case: {}", repr(case)).into());
        }
        if !["pass", "fail"].contains(&string(verdict)) {
            return Err(format!("{case}: verdict must be pass or fail").into());
        }
    }
    Ok(())
}

fn check_free_text(data: &Value) -> Result<()> {
    for key in ["model", "skills_version", "runner"] {
        let value = string(&data[key]);
        let commit = key == "skills_version"
            && value.len() == 40
            && value
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        text::sensitive(
            value,
            &if commit {
                vec!["unlabelled long numeric identifier".into()]
            } else {
                vec![]
            },
        )?;
    }
    Ok(())
}

fn read_inventory(root: &Path, relative: &str) -> Result<String> {
    let path = root.join(relative);
    let target = present_expected_path(&path, root)?
        .ok_or_else(|| format!("cannot read {}: file not found", path.display()))?;
    read_utf8(&target)
}

/// Compare the published names and return the original paths for the installation check.
pub fn check_published_inventories(skills: &Names, root: &Path) -> Result<Vec<String>> {
    let marketplace = strict_json(
        &read_inventory(root, ".claude-plugin/marketplace.json")?,
        ".claude-plugin/marketplace.json",
    )?;
    let paths = marketplace["plugins"]
        .as_array()
        .filter(|a| a.len() == 1)
        .and_then(|a| strings(&a[0]["skills"]))
        .ok_or(".claude-plugin/marketplace.json does not declare one plugin and its skill list")?;
    let declared = paths
        .iter()
        .map(|s| {
            s.split('/')
                .rfind(|part| !part.is_empty() && *part != ".")
                .unwrap_or("")
                .to_owned()
        })
        .collect::<Vec<_>>();
    let catalogue = read_inventory(root, "docs/skill-catalogue.md")?;
    let regex = Regex::new(r"(?m)^\| *\[?`([a-z0-9][a-z0-9-]*)`")?;
    let catalogue = regex
        .captures_iter(catalogue.as_str())
        .map(|cap| cap.map(|cap| cap[1].to_owned()))
        .collect::<std::result::Result<Vec<_>, _>>();
    let catalogue = catalogue?;
    for (label, named) in [
        (".claude-plugin/marketplace.json", declared),
        ("docs/skill-catalogue.md", catalogue),
    ] {
        let actual: Names = named.iter().cloned().collect();
        if actual.len() != named.len() {
            return Err(format!("{label} names a skill twice").into());
        }
        if actual != *skills {
            return Err(format!(
                "{label} does not match the skill directory: missing={}, unknown={}",
                difference(skills, &actual),
                difference(&actual, skills)
            )
            .into());
        }
    }
    Ok(paths)
}

fn check_install_paths(skills: &Names, root: &Path) -> Result<()> {
    for path in check_published_inventories(skills, root)? {
        if !path
            .strip_prefix("./.claude/skills/")
            .is_some_and(|name| skills.contains(name))
        {
            return Err(format!(
                ".claude-plugin/marketplace.json: expected ./.claude/skills/<name>, got {path:?}"
            )
            .into());
        }
    }
    Ok(())
}

pub fn check_text(rel: &str, text: &str) -> Result<()> {
    for (index, line) in crate::splitlines(text).iter().enumerate() {
        if line.trim_end_matches([' ', '\t']) != *line {
            return Err(format!("{rel}:{} has trailing whitespace", index + 1).into());
        }
    }
    Ok(())
}

/// What the validation tree holds, sorted into the files each check reads.
#[derive(Default)]
struct Inventory {
    cases: Names,
    expected: Names,
    results: Names,
    figures: Names,
}

fn inventory(root: &Path, errors: &mut Vec<String>) -> Inventory {
    let mut found = Inventory::default();
    let mut scan = || -> Result<()> {
        found.cases = discover_case_names(root)?;
        found.expected = expected_validation(&found.cases);
        let (actual, results) = split_result_files(&inventory_validation_tree(root)?);
        found.results = results;
        let (actual, figures) = split_figure_cards(&actual);
        found.figures = figures;
        if actual != found.expected {
            errors.push(format!(
                "validation inventory mismatch: missing={}, unexpected={}",
                difference(&found.expected, &actual),
                difference(&actual, &found.expected)
            ));
        }
        Ok(())
    };
    if let Err(e) = scan() {
        errors.push(e.to_string());
    }
    found
}

fn check_tracked(expected_all: &Names, root: &Path, errors: &mut Vec<String>) {
    match git_entries(&expected_all.iter().cloned().collect::<Vec<_>>(), root) {
        Err(e) => errors.push(e.to_string()),
        Ok(tracked) => {
            let actual: Names = tracked.keys().cloned().collect();
            if actual != *expected_all {
                errors.push(format!(
                    "tracked inventory mismatch: missing={}, unexpected={}",
                    difference(expected_all, &actual),
                    difference(&actual, expected_all)
                ));
            }
            for (path, mode) in tracked {
                if !["100644", "100755"].contains(&mode.as_str()) {
                    errors.push(format!("tracked source has unsafe Git mode {mode}: {path}"));
                }
            }
        }
    }
}

/// Adds each skill directory with a `SKILL.md`; on an error, `skills` keeps
/// those found before it.
fn discover_skills(root: &Path, skills: &mut Names) -> Result<()> {
    for relative in [".claude", ".claude/skills"] {
        let path = root.join(relative);
        if path.try_exists()? && is_reparse_point(&path)? {
            return Err(format!("{relative} must be a real directory").into());
        }
    }
    for directory in fs::read_dir(root.join(".claude/skills"))? {
        let directory = directory?;
        let path = directory.path();
        if directory.file_type()?.is_dir()
            && !is_reparse_point(&path)?
            && present_expected_path(&path.join("SKILL.md"), root)?.is_some()
        {
            skills.insert(
                directory
                    .file_name()
                    .into_string()
                    .map_err(|_| "non-Unicode skill name")?,
            );
        }
    }
    Ok(())
}

fn read_sources(
    expected_all: &Names,
    ignored: &Names,
    root: &Path,
    errors: &mut Vec<String>,
) -> BTreeMap<String, String> {
    let mut sources = BTreeMap::new();
    for rel in expected_all {
        let read = || -> Result<String> {
            let path = root.join(rel);
            check_expected_path(&path, root)?;
            if ignored.contains(rel) {
                return Err(format!("tracked source is ignored by .gitignore: {rel}").into());
            }
            let text = read_utf8(&path)?;
            check_text(rel, &text)?;
            Ok(text)
        };
        match read() {
            Ok(text) => {
                sources.insert(rel.clone(), text);
            }
            Err(e) => errors.push(format!("{rel}: {e}")),
        }
    }
    sources
}

/// Checks one card, adding its target skills to `covered` once they are known.
fn check_card(text: &str, name: &str, skills: &Names, covered: &mut Names) -> Result<()> {
    let (metadata, body) = parse_front_matter(text, name)?;
    let targets: Names = strings(&metadata["target_skills"])
        .unwrap()
        .into_iter()
        .collect();
    if !targets.is_subset(skills) {
        return Err(format!("unknown target skills: {}", difference(&targets, skills)).into());
    }
    covered.extend(targets);
    check_sections(&body)?;
    text::sensitive(&body, &[])
}

fn check_sections(body: &str) -> Result<()> {
    let mut positions = Vec::new();
    for heading in SECTIONS {
        let found = body
            .match_indices(heading)
            .filter(|(at, _)| {
                (*at == 0 || body.as_bytes()[at - 1] == b'\n')
                    && (*at + heading.len() == body.len()
                        || body.as_bytes()[*at + heading.len()] == b'\n')
            })
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        if found.len() != 1 {
            return Err(format!("section must appear exactly once: {heading}").into());
        }
        positions.push(found[0]);
    }
    if !positions.windows(2).all(|w| w[0] <= w[1]) {
        return Err("required sections are out of order".into());
    }
    if body
        .split('\n')
        .filter(|line| line.starts_with("# ") && !line[2..].starts_with('#'))
        .count()
        != 1
    {
        return Err("card must contain exactly one level-one title".into());
    }
    Ok(())
}

/// Checks every card, then that the cards cover exactly the skills.
fn check_cards(
    cases: &Names,
    sources: &BTreeMap<String, String>,
    skills: &Names,
    errors: &mut Vec<String>,
) {
    let mut covered = Names::new();
    for name in cases {
        let rel = format!("validation/cases/{name}");
        if let Some(text) = sources.get(&rel)
            && let Err(e) = check_card(text, name, skills, &mut covered)
        {
            errors.push(format!("{rel}: {e}"));
        }
    }
    if covered != *skills {
        errors.push(format!(
            "card coverage does not exactly match skill inventory: missing={}, unknown={}",
            difference(skills, &covered),
            difference(&covered, skills)
        ));
    }
}

/// Checks the results schema and records, returning the count per status.
fn check_results(
    files: &Names,
    sources: &BTreeMap<String, String>,
    known: &Names,
    errors: &mut Vec<String>,
) -> BTreeMap<&'static str, usize> {
    if let Some(schema) = sources.get("validation/results.schema.json")
        && let Err(e) = check_results_schema(schema, known)
    {
        errors.push(format!("validation/results.schema.json: {e}"));
    }
    let mut counts: BTreeMap<_, _> = STATUSES.iter().map(|status| (*status, 0)).collect();
    for rel in files {
        if let Some(text) = sources.get(rel) {
            match check_result_file(rel, text, known) {
                Ok(status) => *counts.get_mut(status.as_str()).unwrap() += 1,
                Err(e) => errors.push(format!("{rel}: {e}")),
            }
        }
    }
    counts
}

/// Checks the figures schema and cards, returning the lodged field count.
fn check_figures(
    files: &Names,
    sources: &BTreeMap<String, String>,
    skills: &Names,
    errors: &mut Vec<String>,
) -> usize {
    if let Some(schema) = sources.get("validation/figures.schema.json")
        && let Err(e) = check_figures_schema(schema)
    {
        errors.push(format!("validation/figures.schema.json: {e}"));
    }
    let mut fields = 0;
    for rel in files {
        if let Some(text) = sources.get(rel) {
            match check_figure_card(rel, text, skills) {
                Ok(count) => fields += count,
                Err(e) => errors.push(format!("{rel}: {e}")),
            }
        }
    }
    fields
}

pub fn main(root: &Path) -> Result<(u8, String)> {
    let mut errors = Vec::new();
    let found = inventory(root, &mut errors);
    let expected_all: Names = found
        .expected
        .union(&names(SUPPORT))
        .cloned()
        .chain(found.results.iter().cloned())
        .chain(found.figures.iter().cloned())
        .collect();
    check_tracked(&expected_all, root, &mut errors);
    let mut skills = Names::new();
    if let Err(e) = discover_skills(root, &mut skills) {
        errors.push(format!("cannot inventory target skills: {e}"));
    }
    if let Err(e) = check_install_paths(&skills, root) {
        errors.push(e.to_string());
    }
    let ignored = ignored_paths(&expected_all.iter().cloned().collect::<Vec<_>>(), root)
        .unwrap_or_else(|e| {
            errors.push(e.to_string());
            Names::new()
        });
    let sources = read_sources(&expected_all, &ignored, root, &mut errors);
    check_cards(&found.cases, &sources, &skills, &mut errors);
    let counts = check_results(
        &found.results,
        &sources,
        &case_ids(&found.cases),
        &mut errors,
    );
    let figure_fields = check_figures(&found.figures, &sources, &skills, &mut errors);
    let readme = sources
        .get("validation/README.md")
        .map_or("", String::as_str);
    if let Err(e) = text::sensitive(readme, &[]) {
        errors.push(format!("validation/README.md: {e}"));
    }
    Ok(report(
        &errors,
        &found,
        skills.len(),
        &counts,
        figure_fields,
    ))
}

/// The exit code and output: every error, or the counts checked.
fn report(
    errors: &[String],
    found: &Inventory,
    skills: usize,
    counts: &BTreeMap<&str, usize>,
    figure_fields: usize,
) -> (u8, String) {
    if !errors.is_empty() {
        let count = errors.len();
        let listed: String = errors.iter().map(|e| format!("ERROR: {e}\n")).collect();
        return (
            1,
            listed + &format!("Validation failed with {count} error(s).\n"),
        );
    }
    let tally = STATUSES
        .iter()
        .map(|s| format!("{s}={}", counts[s]))
        .collect::<Vec<_>>()
        .join(", ");
    (
        0,
        format!(
            "Validation pack checks passed: {} fabricated cards, {skills} skills, {} result records ({tally}), {} figures cards ({figure_fields} lodged fields), exact tracked inventory.\n",
            found.cases.len(),
            found.results.len(),
            found.figures.len()
        ),
    )
}

pub fn cli(args: impl Iterator<Item = std::ffi::OsString>) -> Result<u8> {
    let mut root = std::env::current_dir()?;
    let mut args = args;
    while let Some(arg) = args.next() {
        if arg == "--root" {
            root = PathBuf::from(
                args.next()
                    .filter(|s| !s.as_encoded_bytes().starts_with(b"--"))
                    .ok_or("--root requires a path")?,
            );
        } else {
            return Err("usage: accounting-skills validate-validation [--root PATH]".into());
        }
    }
    let (code, output) = main(&root)?;
    std::io::stdout().write_all(crate::platform_text(&output).as_bytes())?;
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::Unique;
    use serde::{Deserialize, de::value::BytesDeserializer};

    #[test]
    fn a_value_json_cannot_hold_is_refused_by_name() {
        let input = BytesDeserializer::<serde::de::value::Error>::new(b"x");
        let error = Unique::deserialize(input).err().unwrap().to_string();
        assert_eq!(error, "invalid type: byte array, expected JSON value");
    }
}
