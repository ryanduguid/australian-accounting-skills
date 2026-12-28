// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use accounting_skills::plugin_dist::{Files, MAX_ENTRIES, MAX_TEXT_BYTES, build, check, manifest};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn git(root: &Path, args: &[&str]) -> Vec<u8> {
    static LOCAL_ENV: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    let local_env = LOCAL_ENV.get_or_init(|| {
        let output = Command::new("git")
            .args(["rev-parse", "--local-env-vars"])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    });
    let mut command = Command::new("git");
    for name in local_env {
        command.env_remove(name);
    }
    let output = command.args(args).current_dir(root).output().unwrap();
    assert!(output.status.success(), "{args:?}: {output:?}");
    output.stdout
}

#[test]
fn both_build_commands_print_their_usage_for_help_and_for_bad_arguments() {
    for command in ["build-plugin-dist", "build-skill-zips"] {
        let usage = format!("usage: accounting-skills {command} DESTINATION [--root PATH]\n");
        for (args, code) in [
            (&["--help"][..], 0),
            (&["-h"], 0),
            (&[], 2),
            (&["out", "--root"], 2),
            (&["out", "--root", "-x"], 2),
            (&["out", "other"], 2),
            (&["--bogus"], 2),
        ] {
            let output = Command::new(env!("CARGO_BIN_EXE_accounting-skills"))
                .arg(command)
                .args(args)
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(code), "{command} {args:?}");
            let printed = if code == 0 {
                output.stdout
            } else {
                output.stderr
            };
            assert_eq!(
                String::from_utf8(printed).unwrap(),
                usage,
                "{command} {args:?}"
            );
        }
    }
}

/// A committed repository holding a fabricated plugin and files it must not ship.
fn fixture(root: &Path, skip: &str) {
    let files: [(&str, &[u8]); 18] = [
        (
            "tools/accounting-skills/src/plugin_dist/wording.json",
            br#"[{"paths":["README.md"],"edits":[[1,"listing","directory"]]}]"#,
        ),
        (
            ".claude-plugin/plugin.json",
            br#"{"name": "fixture", "version": "1.0.0", "skills": "./.claude/skills", "commands": "./commands", "mcpServers": {"local": {"command": "aus-accounting-mcp", "args": []}}}"#,
        ),
        (
            "commands/bas-prep.md",
            b"---\ndescription: \"Prepare a BAS workpaper.\"\n---\n\nUse `bas-preparation`.\n",
        ),
        // A PNG signature and bytes that are not UTF-8.
        (".claude-plugin/icon.png", b"\x89PNG\r\n\x1a\n\xff\xfe"),
        (".claude-plugin/marketplace.json", b"{}"),
        (
            ".claude/skills/bas-preparation/SKILL.md",
            b"Read [the guide](references/guide.md).\n",
        ),
        (
            ".claude/skills/bas-preparation/references/guide.md",
            b"Back to [the skill](../SKILL.md).\n",
        ),
        (".claude/rules/rule.md", b"Fabricated rule\n"),
        (
            ".claude/skills/bas-preparation/LICENSE",
            b"Fabricated licence\n",
        ),
        (
            ".claude/skills/bas-preparation/NOTICE",
            b"Fabricated notice\n",
        ),
        ("DISCLAIMER.md", b"Fabricated disclaimer\n"),
        ("LICENSE", b"Fabricated licence\n"),
        ("NOTICE", b"Fabricated notice\n"),
        ("PRIVACY.md", b"Fabricated privacy policy\n"),
        ("SECURITY.md", b"Fabricated security policy\n"),
        ("README.md", b"The repository README\n"),
        ("docs/plugin-directory-readme.md", b"The listing README\n"),
        ("tests/fixture.bin", b"\xff\xfe"),
    ];
    for (path, bytes) in files {
        if path == skip {
            continue;
        }
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    git(root, &["init", "-q"]);
    git(root, &["add", "--all"]);
}

fn commit(root: &Path) {
    git(
        root,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "--no-verify",
            "-m",
            "Fixture",
        ],
    );
}

fn listing(root: &Path) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let relative = path.strip_prefix(root).unwrap();
                found.insert(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    found
}

#[test]
fn the_build_ships_the_skills_in_skills_without_the_mcp_server() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("repository");
    fs::create_dir(&root).unwrap();
    fixture(&root, "");
    commit(&root);
    // An uncommitted edit is not shipped: the build reads the commit.
    fs::write(root.join("LICENSE"), "Uncommitted licence\n").unwrap();
    let destination = directory.path().join("plugin");
    assert_eq!(build(&root, &destination).unwrap(), (11, 16));
    assert_eq!(
        listing(&destination),
        BTreeSet::from(
            [
                ".claude-plugin/icon.png",
                ".claude-plugin/plugin.json",
                "DISCLAIMER.md",
                "LICENSE",
                "NOTICE",
                "PRIVACY.md",
                "README.md",
                "SECURITY.md",
                "commands/bas-prep.md",
                "skills/bas-preparation/SKILL.md",
                "skills/bas-preparation/references/guide.md",
            ]
            .map(str::to_owned)
        )
    );
    assert_eq!(
        fs::read_to_string(destination.join("LICENSE")).unwrap(),
        "Fabricated licence\n"
    );
    assert_eq!(
        fs::read_to_string(destination.join("README.md")).unwrap(),
        "The directory README\n"
    );
    let shipped: Value =
        serde_json::from_slice(&fs::read(destination.join(".claude-plugin/plugin.json")).unwrap())
            .unwrap();
    assert_eq!(
        shipped,
        json!({"name": "fixture", "version": "1.0.0", "skills": "./skills", "commands": "./commands"})
    );
    // The destination must be new.
    assert!(build(&root, &destination).is_err());

    // A distinct skill notice must not be omitted as a copy of the root notice.
    let notice = ".claude/skills/bas-preparation/NOTICE";
    fs::write(root.join(notice), "Distinct skill notice\n").unwrap();
    git(&root, &["add", "--", notice]);
    commit(&root);
    let error = build(&root, &directory.path().join("distinct")).unwrap_err();
    assert_eq!(
        error.to_string(),
        "skills/bas-preparation/NOTICE is not a file type the directory accepts"
    );
}

#[test]
fn the_build_refuses_a_missing_path_and_an_executable_file() {
    let directory = tempfile::tempdir().unwrap();
    let missing = directory.path().join("missing");
    fs::create_dir(&missing).unwrap();
    fixture(&missing, "docs/plugin-directory-readme.md");
    commit(&missing);
    let error = build(&missing, &directory.path().join("a")).unwrap_err();
    assert_eq!(
        error.to_string(),
        "docs/plugin-directory-readme.md is not committed at HEAD"
    );

    let executable = directory.path().join("executable");
    fs::create_dir(&executable).unwrap();
    fixture(&executable, "");
    git(&executable, &["update-index", "--chmod=+x", "NOTICE"]);
    commit(&executable);
    let error = build(&executable, &directory.path().join("b")).unwrap_err();
    assert_eq!(
        error.to_string(),
        "NOTICE must be a regular, non-executable file, not mode 100755"
    );
    assert!(!directory.path().join("b").exists());
}

#[test]
fn duplicate_manifest_keys_are_rejected_before_the_server_is_removed() {
    let input = br#"{"version":"1.0.0","mcpServers":{"name":"first","\u006eame":"last"}}"#;
    assert_eq!(
        manifest(input).unwrap_err().to_string(),
        ".claude-plugin/plugin.json contains duplicate JSON keys"
    );
}

#[test]
fn manifest_drops_only_the_mcp_servers_and_refuses_an_unknown_component() {
    let source = br#"{"$schema": "s", "name": "n", "version": "2.0.0", "skills": "./.claude/skills", "keywords": ["a"], "mcpServers": {}}"#;
    let shipped = String::from_utf8(manifest(source).unwrap()).unwrap();
    // Key order is kept, with the skills path in place.
    assert_eq!(
        shipped,
        "{\n  \"$schema\": \"s\",\n  \"name\": \"n\",\n  \"version\": \"2.0.0\",\n  \"skills\": \"./skills\",\n  \"keywords\": [\n    \"a\"\n  ]\n}\n"
    );
    for key in ["hooks", "lspServers", "monitors", "agents"] {
        let source = format!(r#"{{"name": "n", "{key}": "./x"}}"#);
        assert_eq!(
            manifest(source.as_bytes()).unwrap_err().to_string(),
            format!("plugin.json key {key} is not one the directory build ships")
        );
    }
    // sort -V would order a pre-release above its release and 0.6.00 above
    // 0.6.0, so only X.Y.Z without leading zeros ships.
    for version in [
        "\"0.6.00\"",
        "\"01.0.0\"",
        "",
        "1",
        "\"\"",
        "\"1.0\"",
        "\"1.0.0-rc.1\"",
        "\"1..0\"",
        "\"1.0.0.0\"",
        "\"v1.0.0\"",
    ] {
        let source = if version.is_empty() {
            r#"{"name": "n"}"#.to_owned()
        } else {
            format!(r#"{{"name": "n", "version": {version}}}"#)
        };
        assert_eq!(
            manifest(source.as_bytes()).unwrap_err().to_string(),
            "plugin.json version must be X.Y.Z",
            "{version}"
        );
    }
    for version in ["0.0.0", "0.6.0", "10.0.12"] {
        let source = format!(r#"{{"name": "n", "version": "{version}"}}"#);
        assert!(manifest(source.as_bytes()).is_ok(), "{version}");
    }
}

fn files(entries: &[(&str, &[u8])]) -> Files {
    entries
        .iter()
        .map(|(path, bytes)| ((*path).to_owned(), bytes.to_vec()))
        .collect()
}

#[test]
fn check_refuses_what_the_directory_would_refuse_or_a_link_that_leaves_the_plugin() {
    let error = |files: &Files| check(files).unwrap_err().to_string();
    assert_eq!(
        check(&files(&[
            ("icon.png", b"\xff"),
            ("LICENSE", b"Licence"),
            (
                "skills/a/SKILL.md",
                b"[guide](references/guide.md#top) [web](https://example.com)"
            ),
            ("skills/a/references/guide.md", b"[skill](../SKILL.md)"),
            ("skills/a/sources.json", b"{}"),
            ("notes.txt", b""),
            ("config.yaml", b""),
        ]))
        .unwrap(),
        10
    );
    for (path, message) in [
        (
            "source.bin",
            "source.bin is not a file type the directory accepts",
        ),
        (
            "skills/a/verify.py",
            "skills/a/verify.py is not a file type the directory accepts",
        ),
        (
            "skills/LICENSE",
            "skills/LICENSE is not a file type the directory accepts",
        ),
        (
            ".claude/skills/a/SKILL.md",
            ".claude/skills/a/SKILL.md is in a folder the directory refuses",
        ),
        (
            "skills/.claude-plugin/plugin.json",
            "skills/.claude-plugin/plugin.json is in a folder the directory refuses",
        ),
        (
            "skills/a/hooks.json",
            "skills/a/hooks.json is a file the directory refuses",
        ),
        (".mcp.json", ".mcp.json is a file the directory refuses"),
        (
            "package.json",
            "package.json is a file the directory refuses",
        ),
    ] {
        assert_eq!(error(&files(&[(path, b"{}")])), message);
    }
    for bytes in [&b"\xff"[..], b"a\0b"] {
        assert_eq!(
            error(&files(&[("a.md", bytes)])),
            "a.md must be UTF-8 text without NUL bytes"
        );
    }
    // The #! rule covers every file, images included.
    for path in ["a.md", "skills/a/payload.png", "LICENSE"] {
        assert_eq!(
            error(&files(&[(path, b"#!/bin/sh\n")])),
            format!("{path} starts with #!, which the directory refuses")
        );
    }
    let large = vec![b'a'; MAX_TEXT_BYTES + 1];
    assert_eq!(
        error(&files(&[("large.json", &large)])),
        format!(
            "large.json has {} bytes; the directory accepts up to {MAX_TEXT_BYTES}",
            MAX_TEXT_BYTES + 1
        )
    );
    // 510 files and their folder are 511 entries, which fits; one more file does not.
    let fits: Files = (0..MAX_ENTRIES - 2)
        .map(|n| (format!("f/{n}.md"), Vec::new()))
        .collect();
    assert_eq!(check(&fits).unwrap(), MAX_ENTRIES - 1);
    let many: Files = (0..MAX_ENTRIES - 1)
        .map(|n| (format!("f/{n}.md"), Vec::new()))
        .collect();
    assert_eq!(
        error(&many),
        format!(
            "the plugin has {MAX_ENTRIES} files and folders; the directory needs fewer than {MAX_ENTRIES}"
        )
    );
    assert_eq!(
        error(&files(&[(
            "skills/a/SKILL.md",
            b"[policy](../../../PRIVACY.md)"
        )])),
        "skills/a/SKILL.md links to ../../../PRIVACY.md, which the plugin does not ship"
    );
}

#[test]
fn the_directory_checks_non_markdown_text_and_all_code_shapes() {
    for term in [
        "InStAlLeD",
        "download",
        "australian-tax-calculators",
        "aus-accounting",
        "MCP",
        "npm",
        "cargo",
        "curl",
        "CLAUDE.md",
        "settings.local.json",
        "never read `.env`",
        "<HTTPS://example.org>",
        "PreToolUse",
        "$TOKEN",
        "$_value",
        "${word}",
        "$(date)",
        "--period",
        "&#39;",
        "&amp;",
        "window.top",
        "document.body",
        "][",
        "](<a>)",
        "](two words)",
    ] {
        for path in ["README.md", "NOTICE", "skills/a/sources.json"] {
            let error = check(&files(&[(path, term.as_bytes())])).unwrap_err();
            assert!(
                error
                    .to_string()
                    .starts_with(&format!("{path} contains wording the directory refuses:")),
                "{term}: {error}"
            );
        }
    }
    assert_eq!(
        check(&files(&[
            (
                "NOTICE",
                b"carpooling, carpeting, cargoes, $123.45 and A & B;"
            ),
            ("icon.png", b"cargo install"),
        ]))
        .unwrap(),
        2
    );
}

#[test]
fn changed_or_ambiguous_wording_fails_before_creating_the_directory() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root, "");
    let table = "tools/accounting-skills/src/plugin_dist/wording.json";
    let out = root.join("out");
    for (json, message) in [
        (
            r#"[{"paths":["README.md"],"edits":[[1,"missing","ok"]]}]"#,
            "README.md has 0 copies",
        ),
        (
            r#"[{"paths":["README.md"],"edits":[[1,"i","I"]]}]"#,
            "README.md has 2 copies",
        ),
        (
            r#"[{"paths":["gone.md"],"edits":[[1,"a","b"]]}]"#,
            "wording.json names gone.md",
        ),
        (
            r#"[{"paths":["README.md"],"edits":[[0,"missing","ok"]]}]"#,
            "wording.json:",
        ),
        (
            r#"[{"paths":["README.md"],"paths":[],"edits":[]}]"#,
            "wording.json: duplicate field",
        ),
        (
            r#"[{"paths":["README.md"],"edits":[[1,"listing","cargo"]]}]"#,
            "README.md contains wording",
        ),
    ] {
        fs::write(root.join(table), json).unwrap();
        git(root, &["add", table]);
        commit(root);
        fs::write(root.join(table), "[]").unwrap();
        let error = build(root, &out).unwrap_err().to_string();
        assert!(error.starts_with(message), "{error}");
        assert!(!out.exists());
    }
}

#[test]
fn the_xero_skill_and_its_sources_move_together_without_overwriting_another_skill() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root, "");
    let old = ".claude/skills/au-xero-mcp-safety-guardrails";
    let new = "skills/au-xero-connector-safety-guardrails";
    fs::create_dir(root.join(old)).unwrap();
    for (name, contents) in [("SKILL.md", "# Xero"), ("sources.json", "[]")] {
        fs::write(root.join(old).join(name), contents).unwrap();
    }
    git(root, &["add", old]);
    commit(root);
    let out = root.join("out");
    build(root, &out).unwrap();
    assert_eq!(fs::read(out.join(new).join("SKILL.md")).unwrap(), b"# Xero");
    assert_eq!(fs::read(out.join(new).join("sources.json")).unwrap(), b"[]");
    assert!(!out.join(old.strip_prefix(".claude/").unwrap()).exists());
    let existing = root.join(".claude").join(new);
    fs::create_dir(&existing).unwrap();
    fs::write(existing.join("SKILL.md"), "# Another").unwrap();
    git(root, &["add", ".claude/skills"]);
    commit(root);
    let blocked = root.join("blocked");
    let error = build(root, &blocked).unwrap_err().to_string();
    assert_eq!(
        error,
        format!("the directory already contains {new}/SKILL.md")
    );
    assert!(!blocked.exists());
}

#[test]
fn the_repository_plugin_fits_the_directory() {
    let directory = tempfile::tempdir().unwrap();
    let destination = directory.path().join("plugin");
    let root = fs::canonicalize(repository()).unwrap();
    let (count, entries) = build(&root, &destination).unwrap();
    assert!(entries < MAX_ENTRIES, "{entries}");
    let top: BTreeSet<String> = fs::read_dir(&destination)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        top,
        BTreeSet::from(
            [
                ".claude-plugin",
                "DISCLAIMER.md",
                "LICENSE",
                "NOTICE",
                "PRIVACY.md",
                "README.md",
                "SECURITY.md",
                "commands",
                "skills",
            ]
            .map(str::to_owned)
        )
    );
    // The directory ships the same metadata apart from its layout and links.
    let mut expected: Value =
        serde_json::from_slice(&git(&root, &["show", "HEAD:.claude-plugin/plugin.json"])).unwrap();
    expected
        .as_object_mut()
        .unwrap()
        .remove("mcpServers")
        .unwrap();
    expected.as_object_mut().unwrap().remove("$schema").unwrap();
    expected["documentationUrl"] = json!(
        "https://github.com/ryanduguid/australian-accounting-skills/blob/claude-plugin/README.md"
    );
    expected["skills"] = json!("./skills");
    let shipped: Value =
        serde_json::from_slice(&fs::read(destination.join(".claude-plugin/plugin.json")).unwrap())
            .unwrap();
    assert_eq!(shipped, expected);
    let committed = String::from_utf8(git(
        &root,
        &[
            "ls-tree",
            "-r",
            "HEAD",
            "--",
            ".claude/skills",
            "commands",
            "LICENSE",
            "NOTICE",
        ],
    ))
    .unwrap();
    let readme = fs::read_to_string(destination.join("README.md")).unwrap();
    let sources: BTreeSet<_> = readme
        .lines()
        .filter_map(|line| {
            line.strip_prefix("- [Source ")?
                .strip_suffix(')')?
                .split_once("](https://")
                .map(|(id, _)| id)
        })
        .collect();
    assert!(!sources.is_empty());
    let table: Vec<Value> = serde_json::from_slice(&git(
        &root,
        &[
            "show",
            "HEAD:tools/accounting-skills/src/plugin_dist/wording.json",
        ],
    ))
    .unwrap();
    let reviewed: BTreeSet<_> = table
        .iter()
        .flat_map(|group| group["paths"].as_array().unwrap())
        .map(|path| path.as_str().unwrap())
        .collect();
    // Compare the standalone notices before the root credits move to the listing.
    let tree: std::collections::BTreeMap<_, _> = committed
        .lines()
        .map(|line| {
            let (blob, path) = line.split_once('\t').unwrap();
            (path, blob)
        })
        .collect();
    for (file, required) in [
        (
            "xero-exports/references/debtor-review.md",
            "supplied arithmetic",
        ),
        (
            "au-tax-research/SKILL.md",
            "supplied legislation search results",
        ),
        (
            "au-aasb-standards-reference/SKILL.md",
            "supplied list of PDFs",
        ),
        ("au-payroll-review/SKILL.md", "supplied ATO schedule"),
        (
            "au-inter-entity-loan-reconciliation/SKILL.md",
            "same run on the sanitised input",
        ),
    ] {
        let text = fs::read_to_string(destination.join("skills").join(file)).unwrap();
        assert!(text.contains(required), "{file}: {required}");
    }
    let mut skill_files = 0;
    let mut command_files = 0;
    for (&path, &blob) in &tree {
        if !path.contains('/') {
            continue;
        }
        let relative = path.strip_prefix(".claude/").unwrap_or(path).replace(
            "au-xero-mcp-safety-guardrails",
            "au-xero-connector-safety-guardrails",
        );
        let shipped = destination.join(&relative);
        if let [".claude", "skills", _, name @ ("LICENSE" | "NOTICE")] =
            path.split('/').collect::<Vec<_>>().as_slice()
        {
            assert!(!shipped.exists(), "{path}");
            assert_eq!(blob, tree[*name], "{path}");
            continue;
        }
        let original = String::from_utf8(git(&root, &["show", &format!("HEAD:{path}")])).unwrap();
        let text = fs::read_to_string(&shipped).unwrap();
        if path.starts_with("commands/") {
            command_files += 1;
            assert_eq!(
                text.split_once("## Steps").unwrap().0,
                original
                    .replace("`$ARGUMENTS`", "the request")
                    .replace("requested in the request.", "requested.")
                    .split_once("## Steps")
                    .unwrap()
                    .0,
                "{path}"
            );
        } else {
            skill_files += 1;
        }
        if path.ends_with("/SKILL.md") {
            let name = relative.split('/').nth(1).unwrap();
            assert!(text.contains(&format!("\nname: {name}\n")), "{path}");
            assert!(!text.contains("AUS_TAX_CALCULATORS_"), "{path}");
            assert!(!text.contains("XERO_SCOPES"), "{path}");
            if original.contains("runs in the browser; it is not a substitute")
                || original.contains("run in the browser; they are not a substitute")
            {
                assert!(text.contains("no inputs left the browser"), "{path}");
            }
            if original.contains("Send only figures, never client names or identifiers.") {
                assert!(text.contains("the service received only figures"), "{path}");
            }
            if name == "au-final-pay-lsl-review" {
                assert!(text.contains("For each supplied local result"), "{path}");
                assert!(text.contains("an open item for missing evidence"), "{path}");
            }
            if original.contains("cargo install") {
                assert!(text.contains("reviewed source"), "{path}");
                assert!(text.contains("Never supply a figure from memory"), "{path}");
            }
        }
        if path.ends_with("/sources.json") {
            let before: Value = serde_json::from_str(&original).unwrap();
            let after: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(
                after["skill"],
                relative.split('/').nth(1).unwrap(),
                "{path}"
            );
            let old = before["sources"].as_array().unwrap();
            let new = after["sources"].as_array().unwrap();
            assert_eq!(old.len(), new.len(), "{path}");
            for (a, b) in old.iter().zip(new) {
                let id = b["url"].as_str().unwrap().strip_prefix("Source ").unwrap();
                assert!(sources.contains(id), "{path} has an invalid source ID {id}");
                for key in [
                    "verification_status",
                    "review_required_since",
                    "content_hash",
                    "checked_at",
                ] {
                    assert_eq!(a[key], b[key], "{path} {key}");
                }
            }
        }
        let input = path.strip_prefix(".claude/").unwrap_or(path);
        if !reviewed.contains(input) && !text.contains("Source ") {
            assert_eq!(text, original, "{path}");
        }
        for rest in text.split("Source ").skip(1) {
            if let Some(id) = rest.get(..10)
                && id.bytes().all(|b| b.is_ascii_hexdigit())
            {
                assert!(sources.contains(id), "{path} cites missing source {id}");
            }
        }
    }
    assert!(command_files > 0, "expected committed slash commands");
    // The manifest, icon, README and 5 notices beside the skills and commands.
    assert_eq!(count, skill_files + command_files + 8);
}
