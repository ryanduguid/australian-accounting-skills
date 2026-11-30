// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Holds `validate-validation` to the outputs of `scripts/validate_validation.py`,
//! the Python original it replaced. Before the original was retired, every call
//! its test suite and the parity harness's fabricated inputs made was recorded
//! with the original's result (`validation_recorded.json.fixture`); a call on a
//! temporary tree carries a snapshot of that tree, Git index included. Each call
//! is replayed here against the Rust validator: an accepted result must match
//! exactly, and a refusal must be a refusal with the same message, except in the
//! fabricated sweeps, which hold only that both refuse.

use accounting_skills::{Result, validation as v};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path};

const FIXTURE: &str = include_str!("validation_recorded.json.fixture");
const TOKEN: &str = "{tmp}";

fn invoke(request: &Value) -> Result<Value> {
    let s = |key: &str| request[key].as_str().unwrap_or("");
    let names = |key: &str| {
        request[key]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .map(|v| v.as_str().unwrap().to_owned())
                    .collect::<BTreeSet<_>>()
            })
            .unwrap_or_default()
    };
    let list = |key: &str| names(key).into_iter().collect::<Vec<_>>();
    let path = Path::new(s("path"));
    let root = Path::new(s("root"));
    Ok(match s("op") {
        "front" => {
            let (metadata, body) = v::parse_front_matter(s("text"), s("name"))?;
            json!([metadata, body])
        }
        "normalise" => json!(v::normalise_for_sensitive_scan(s("text"))?),
        "sensitive" => {
            v::check_sensitive_content(s("text"), &list("waived"))?;
            Value::Null
        }
        "read" => json!(v::read_utf8(path)?),
        "inventory" => json!(v::inventory_validation_tree(root)?),
        "split" => json!(v::split_result_files(&names("names"))),
        "schema" => {
            v::check_results_schema(s("text"), &names("known"))?;
            Value::Null
        }
        "result" => json!(v::check_result_file(s("path"), s("text"), &names("known"))?),
        "split_figures" => json!(v::split_figure_cards(&names("names"))),
        "figures_schema" => {
            v::check_figures_schema(s("text"))?;
            Value::Null
        }
        "figure" => json!(v::check_figure_card(s("path"), s("text"), &names("names"))?),
        "score" => {
            let (fields, matched, label_right) =
                v::score_figures(&names("names"), &request["verdicts"])?;
            json!({"fields": fields, "match": matched, "label_right": label_right})
        }
        "published" => {
            v::check_published_inventories(&names("names"), root)?;
            Value::Null
        }
        "main" => {
            let (code, output) = v::main(root)?;
            json!({"code": code, "output": output})
        }
        other => panic!("the fixture names an operation this replay lacks: {other}"),
    })
}

/// Expands the fixture's shared values and places the request in `base`.
fn resolve(value: &Value, fixture: &Value, base: &str) -> Value {
    match value {
        Value::String(text) if text == "@case_ids" => fixture["case_ids"].clone(),
        Value::String(text) => match text.strip_prefix("@blob:") {
            Some(digest) => fixture["blobs"][digest]["text"].clone(),
            None => Value::String(text.replace(TOKEN, base)),
        },
        Value::Array(items) => items.iter().map(|i| resolve(i, fixture, base)).collect(),
        Value::Object(map) => map
            .iter()
            .map(|(k, i)| (k.clone(), resolve(i, fixture, base)))
            .collect(),
        other => other.clone(),
    }
}

/// Returns the tree's own paths to their recorded placeholder.
fn unplace(value: Value, base: &str) -> Value {
    match value {
        Value::String(text) => {
            let text = text.replace(base, TOKEN);
            // The recording ran on Linux; Windows joins with a backslash.
            Value::String(if cfg!(windows) && text.contains(TOKEN) {
                text.replace('\\', "/")
            } else {
                text
            })
        }
        Value::Array(items) => items.into_iter().map(|i| unplace(i, base)).collect(),
        Value::Object(map) => map
            .into_iter()
            .map(|(k, i)| (k, unplace(i, base)))
            .collect(),
        other => other,
    }
}

fn blob(fixture: &Value, digest: &str) -> Vec<u8> {
    let entry = &fixture["blobs"][digest];
    match entry["text"].as_str() {
        Some(text) => text.as_bytes().to_vec(),
        None => entry["bytes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|byte| u8::try_from(byte.as_u64().unwrap()).unwrap())
            .collect(),
    }
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: &Value) {
    use std::os::unix::fs::PermissionsExt;
    let mode = u32::try_from(mode.as_u64().unwrap()).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

#[cfg(not(unix))]
fn set_mode(_: &Path, _: &Value) {}

/// Rebuilds a recorded tree under `base`; false when this platform cannot.
fn restore(tree: &Value, fixture: &Value, base: &Path) -> bool {
    for directory in tree["dirs"].as_object().unwrap().keys() {
        fs::create_dir_all(base.join(directory)).unwrap();
    }
    for (file, entry) in tree["files"].as_object().unwrap() {
        let path = base.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        // A name Windows cannot hold is a POSIX-only fixture; a backslash
        // would quietly become a folder there.
        if cfg!(windows) && file.contains('\\') {
            return false;
        }
        // Only Windows may refuse a recorded name; elsewhere a failed write fails the test.
        if let Err(error) = fs::write(&path, blob(fixture, entry[0].as_str().unwrap())) {
            if cfg!(windows) {
                return false;
            }
            panic!("{file}: {error}");
        }
        set_mode(&path, &entry[1]);
    }
    for (link, target) in tree["links"].as_object().unwrap() {
        let target = target
            .as_str()
            .unwrap()
            .replace(TOKEN, &base.to_string_lossy());
        #[cfg(unix)]
        std::os::unix::fs::symlink(target, base.join(link)).unwrap();
        #[cfg(windows)]
        if std::os::windows::fs::symlink_file(target, base.join(link)).is_err() {
            return false;
        }
    }
    let mut directories: Vec<_> = tree["dirs"].as_object().unwrap().iter().collect();
    directories.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    for (directory, mode) in directories {
        set_mode(&base.join(directory), mode);
    }
    true
}

#[cfg(unix)]
fn release(tree: &Value, base: &Path) {
    for directory in tree["dirs"].as_object().unwrap().keys() {
        set_mode(&base.join(directory), &json!(0o755));
    }
}

#[cfg(not(unix))]
fn release(_: &Value, _: &Path) {}

/// Masks the detail each language's own decoder, JSON parser or OS error adds
/// after the validator's message, which no port could reproduce byte for byte.
fn mask(value: &Value) -> Value {
    const DETAILS: &[(&str, &str)] = &[
        (
            r"(?m)is not strict UTF-8: .*$",
            "is not strict UTF-8: <decoder>",
        ),
        (r"(?m)not valid JSON \(.*\)$", "not valid JSON (<parser>)"),
        (r"\[Errno (\d+)\] [^\n]*?: '[^'\n]*'", "<os error $1>"),
        (r"[A-Z][a-z][^:\n]*? \(os error (\d+)\)", "<os error $1>"),
    ];
    match value {
        Value::String(text) => {
            let text = DETAILS.iter().fold(text.clone(), |text, (from, to)| {
                fancy_regex::Regex::new(from)
                    .unwrap()
                    .replace_all(&text, *to)
                    .into_owned()
            });
            // Windows reports a missing folder on the path as error 3, where
            // the recording's Linux said ENOENT (2).
            Value::String(if cfg!(windows) {
                text.replace("<os error 3>", "<os error 2>")
            } else {
                text
            })
        }
        Value::Object(map) => map.iter().map(|(k, i)| (k.clone(), mask(i))).collect(),
        other => other.clone(),
    }
}

fn digest(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The mismatch, if any, between one replayed call and its recorded result.
fn replay(fixture: &Value, op: &str, item: &Value, refusal_only: bool) -> Option<String> {
    let (request, tree, expected) = (&item[0], &item[1], &item[2]);
    let mut resolved = resolve(request, fixture, "");
    resolved["op"] = json!(op);
    let actual = if tree.is_null() {
        invoke(&resolved).map_err(|error| json!(error.to_string()))
    } else {
        let directory = tempfile::tempdir().unwrap();
        // macOS reaches its temporary folder through a symlink.
        let base = if cfg!(unix) {
            directory.path().canonicalize().unwrap()
        } else {
            directory.path().to_path_buf()
        };
        let base_text = base.to_string_lossy().into_owned();
        if !restore(tree, fixture, &base) {
            return None;
        }
        let mut resolved = resolve(request, fixture, &base_text);
        resolved["op"] = json!(op);
        let actual = invoke(&resolved);
        release(tree, &base);
        actual
            .map(|value| unplace(value, &base_text))
            .map_err(|error| unplace(json!(error.to_string()), &base_text))
    };
    let matches = match (&actual, expected.as_object().unwrap()) {
        (Ok(value), recorded) if recorded.contains_key("ok") => {
            *value == recorded["ok"] || mask(value) == mask(&recorded["ok"])
        }
        (Ok(Value::String(text)), recorded) if recorded.contains_key("ok_sha256") => {
            digest(text) == recorded["ok_sha256"]
        }
        (Err(message), recorded) if recorded.contains_key("error") => {
            refusal_only
                || *message == recorded["error"]
                || mask(message) == mask(&recorded["error"])
        }
        _ => false,
    };
    (!matches).then(|| format!("{op} {request} recorded {expected}, Rust gave {actual:?}"))
}

#[test]
fn rust_validator_reproduces_the_recorded_python_outputs() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    assert_eq!(fixture["recorded_from"], "scripts/validate_validation.py");
    let mut replayed = 0;
    let mut failures = Vec::new();
    for group in fixture["groups"].as_array().unwrap() {
        let op = group["op"].as_str().unwrap();
        let refusal_only = group["refusal_only"].as_bool().unwrap();
        for item in group["items"].as_array().unwrap() {
            replayed += 1;
            if let Some(failure) = replay(&fixture, op, item, refusal_only) {
                failures.push(format!("{}: {failure}", group["test"]));
            }
        }
    }
    assert!(replayed > 7000, "only {replayed} recorded calls");
    let shown: Vec<_> = failures.iter().take(40).collect();
    assert!(
        failures.is_empty(),
        "{} of {replayed} calls differ:\n{shown:#?}",
        failures.len()
    );
}
