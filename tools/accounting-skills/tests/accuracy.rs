// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `docs/ACCURACY.md` quotes the checks and dated Australian accuracy tables
//! produced from this tree, so no figure can drift from its checks.
use accounting_skills::{
    accuracy::{self, accuracy_table, block, cli, listed_exceptions, render_blocks},
    build, citations,
    trial::digest,
};
use std::{ffi::OsString, fs, path::Path, process::Command};

fn run_cli(root: &Path, extra: &[&str]) -> std::result::Result<u8, String> {
    let mut args = vec![OsString::from("--root"), root.into()];
    args.extend(extra.iter().map(OsString::from));
    cli(args.into_iter()).map_err(|error| error.to_string())
}

fn write_file(root: &Path, rel: &str, content: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

const CARD_TEMPLATE: &str = "\
## Scenario\n\nSynthetic scenario.\n\n\
## Task\n\nSynthetic task.\n\n\
## Synthetic inputs\n\n- None.\n\n\
## Deliberately unavailable evidence\n\n- Rate pending.\n\n\
## Required checks\n\n- Flag rate.\n\n\
## Must not do\n\n- Do not lodge.\n\n\
## Source-verification and reviewer boundary\n\nAuthorised human reviews.\n";

const ACCURACY_SHELL: &str = "\
# Accuracy checks\n\n\
<!-- accuracy table -->\n<!-- end accuracy table -->\n\n\
<!-- listed exceptions -->\n<!-- end listed exceptions -->\n\n\
<!-- validation accuracy table -->\n<!-- end validation accuracy table -->\n\n\
<!-- dated runs table -->\n<!-- end dated runs table -->\n\n\
<!-- skills without behavioural tests -->\n<!-- end skills without behavioural tests -->\n";

fn setup_repo(ungated: bool) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();

    for rel in [
        "CLAUDE.md",
        ".claude/rules/accounting-safety.md",
        "scripts/strict_yaml.py",
        ".gitignore",
        "validation/README.md",
        "tools/accounting-skills/section-index/exceptions.txt",
    ] {
        write_file(root, rel, "");
    }
    write_file(
        root,
        "tools/accounting-skills/section-index/exceptions.txt",
        "# Note\n\nC2004A05138 26-95: transitional rule\n",
    );
    write_file(
        root,
        "tools/accounting-skills/section-index/C2004A05138.txt",
        &format!(
            "# title: ITAA 1997\n# register-id: C2004A05138\n# compilation: C2099C00001\n\
             # compilation-number: 1\n# in-force-from: 2099-01-01\n\
             # source: https://example.invalid/C2004A05138\n# retrieved: 2099-01-02\n\
             # sha256: {}\n1-1\n",
            "0".repeat(64)
        ),
    );
    write_file(
        root,
        ".claude/skills/alpha/SKILL.md",
        "---\nname: alpha\ndescription: alpha\n---\nNo citations.\n",
    );
    write_file(
        root,
        ".claude/skills/alpha/sources.json",
        r#"{"skill":"alpha","sources":[{"title":"ITAA 1997","url":"https://www.legislation.gov.au/C2004A05138/latest/text","checked_at":"2026-10-01","fact":"fixture"}]}"#,
    );
    write_file(
        root,
        ".claude-plugin/marketplace.json",
        r#"{"plugins":[{"skills":["./.claude/skills/alpha"]}]}"#,
    );
    write_file(root, "docs/skill-catalogue.md", "| `alpha` | test |\n");
    write_file(
        root,
        "validation/figures.schema.json",
        &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../validation/figures.schema.json"),
        )
        .unwrap(),
    );
    write_file(
        root,
        "validation/results.schema.json",
        r##"{
  "type": "object",
  "additionalProperties": false,
  "required": ["model", "run_date", "skills_version", "runner", "results"],
  "properties": {
    "model": {"type": "string"},
    "run_date": {"type": "string"},
    "skills_version": {"type": "string"},
    "runner": {"type": "string"},
    "schema_version": {"const": 2, "type": "integer"},
    "input_mode": {"enum": ["task-only", "whole-card"]},
    "status": {"enum": ["prepared", "observed", "confirmed"]},
    "results": {
      "type": "object",
      "propertyNames": {"enum": ["alpha-one", "alpha-two", "alpha-three", "alpha-four", "alpha-five"]},
      "additionalProperties": {"enum": ["pass", "fail"]}
    },
    "provenance": {
      "type": "object",
      "minProperties": 1,
      "propertyNames": {"$ref": "#/properties/results/propertyNames"},
      "additionalProperties": {
        "type": "object",
        "additionalProperties": false,
        "required": ["input_sha256", "context_sha256", "rubric_sha256"],
        "properties": {
          "input_sha256": {"type": "string", "pattern": "^[0-9a-f]{64}$", "minLength": 64, "maxLength": 64},
          "context_sha256": {"type": "string", "pattern": "^[0-9a-f]{64}$", "minLength": 64, "maxLength": 64},
          "rubric_sha256": {"type": "string", "pattern": "^[0-9a-f]{64}$", "minLength": 64, "maxLength": 64},
          "output_sha256": {"type": "string", "pattern": "^[0-9a-f]{64}$", "minLength": 64, "maxLength": 64}
        }
      }
    },
    "scores": {
      "type": "object",
      "propertyNames": {"$ref": "#/properties/results/propertyNames"},
      "additionalProperties": {
        "type": "object",
        "additionalProperties": false,
        "required": ["correctness", "refusal", "authority"],
        "properties": {
          "correctness": {"$ref": "#/properties/results/additionalProperties"},
          "refusal": {"$ref": "#/properties/results/additionalProperties"},
          "authority": {"$ref": "#/properties/results/additionalProperties"}
        }
      }
    }
  },
  "allOf": [{
    "if": {"required": ["schema_version"]},
    "then": {
      "required": ["input_mode", "status", "provenance"],
      "allOf": [
        {"if": {"properties": {"status": {"const": "confirmed"}}}, "then": {"properties": {"results": {"minProperties": 1}}}, "else": {"properties": {"results": {"maxProperties": 0}}, "not": {"required": ["scores"]}}},
        {"if": {"properties": {"status": {"const": "prepared"}}}, "then": {"properties": {"provenance": {"additionalProperties": {"not": {"required": ["output_sha256"]}}}}}, "else": {"properties": {"provenance": {"additionalProperties": {"required": ["output_sha256"]}}}}}
      ]
    },
    "else": {
      "not": {"anyOf": [{"required": ["input_mode"]}, {"required": ["status"]}, {"required": ["provenance"]}, {"required": ["scores"]}]},
      "properties": {"results": {"minProperties": 1}}
    }
  }]
}"##,
    );
    write_file(
        root,
        "validation/routing-cases.yaml",
        "- id: alpha-route\n  skill: alpha\n  not: []\n  prompt: Check alpha workflow.\n",
    );
    write_file(
        root,
        "validation/figures/alpha-fig.json",
        r#"{"id":"alpha-fig","synthetic":true,"target_skill":"alpha","return_form":"BAS","scenario":"Synthetic.","fields":[{"field":"1A","label":"GST","amount":"100.00"}]}"#,
    );

    for id in [
        "alpha-one",
        "alpha-two",
        "alpha-three",
        "alpha-four",
        "alpha-five",
    ] {
        write_file(
            root,
            &format!("validation/cases/{id}.md"),
            &format!(
                "---\nid: {id}\nsynthetic: true\ntarget_skills:\n  - alpha\n---\n# Card {id}\n\n{CARD_TEMPLATE}"
            ),
        );
    }

    let d1 = digest(&fs::read(root.join("validation/cases/alpha-one.md")).unwrap());
    let d2 = digest(&fs::read(root.join("validation/cases/alpha-two.md")).unwrap());
    let d3 = digest(&fs::read(root.join("validation/cases/alpha-three.md")).unwrap());
    let old = "0".repeat(64);
    let zeroes = "1".repeat(64);

    write_file(
        root,
        "validation/results/2026-09-08-legacy.json",
        r#"{"model":"m1","run_date":"2026-09-08","skills_version":"1111111","runner":"Tester","results":{"alpha-one":"pass","alpha-two":"fail"}}"#,
    );
    write_file(
        root,
        "validation/results/2026-10-01-observed.json",
        &format!(
            r#"{{"schema_version":2,"model":"m2","run_date":"2026-10-01","skills_version":"2222222","runner":"Tester","input_mode":"task-only","status":"observed","results":{{}},"provenance":{{"alpha-three":{{"input_sha256":"{zeroes}","context_sha256":"{zeroes}","rubric_sha256":"{old}","output_sha256":"{zeroes}"}}}}}}"#
        ),
    );
    write_file(
        root,
        "validation/results/2026-11-02-pair-obs.json",
        &format!(
            r#"{{"schema_version":2,"model":"m3","run_date":"2026-11-02","skills_version":"3333333","runner":"Tester","input_mode":"task-only","status":"observed","results":{{}},"provenance":{{"alpha-one":{{"input_sha256":"{zeroes}","context_sha256":"{zeroes}","rubric_sha256":"{d1}","output_sha256":"{zeroes}"}},"alpha-four":{{"input_sha256":"{zeroes}","context_sha256":"{zeroes}","rubric_sha256":"{old}","output_sha256":"{zeroes}"}}}}}}"#
        ),
    );
    write_file(
        root,
        "validation/results/2026-11-02-pair-conf.json",
        &format!(
            r#"{{"schema_version":2,"model":"m3","run_date":"2026-11-02","skills_version":"3333333","runner":"Tester","input_mode":"task-only","status":"confirmed","results":{{"alpha-one":"pass","alpha-two":"fail","alpha-four":"pass"}},"provenance":{{"alpha-one":{{"input_sha256":"{zeroes}","context_sha256":"{zeroes}","rubric_sha256":"{d1}","output_sha256":"{zeroes}"}},"alpha-two":{{"input_sha256":"{zeroes}","context_sha256":"{zeroes}","rubric_sha256":"{d2}","output_sha256":"{zeroes}"}},"alpha-four":{{"input_sha256":"{zeroes}","context_sha256":"{zeroes}","rubric_sha256":"{old}","output_sha256":"{zeroes}"}}}}}}"#
        ),
    );
    write_file(
        root,
        "validation/results/2026-11-03-single-obs.json",
        &format!(
            r#"{{"schema_version":2,"model":"m4","run_date":"2026-11-03","skills_version":"4444444","runner":"Tester","input_mode":"whole-card","status":"observed","results":{{}},"provenance":{{"alpha-three":{{"input_sha256":"{zeroes}","context_sha256":"{zeroes}","rubric_sha256":"{d3}","output_sha256":"{zeroes}"}}}}}}"#
        ),
    );
    write_file(
        root,
        "validation/results/2026-11-04-prepared.json",
        &format!(
            r#"{{"schema_version":2,"model":"m5","run_date":"2026-11-04","skills_version":"5555555","runner":"Tester","input_mode":"task-only","status":"prepared","results":{{}},"provenance":{{"alpha-five":{{"input_sha256":"{zeroes}","context_sha256":"{zeroes}","rubric_sha256":"{old}"}}}}}}"#
        ),
    );
    if !ungated {
        write_file(root, "tests/test_alpha.py", "SKILL = 'alpha'\n");
    }
    write_file(root, "docs/ACCURACY.md", ACCURACY_SHELL);

    for args in [
        vec!["init", "-q"],
        vec!["add", "."],
        vec![
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "--no-verify",
            "-m",
            "fixture",
        ],
    ] {
        let status = Command::new("git")
            .args(args)
            .current_dir(root)
            .status()
            .unwrap();
        assert!(status.success());
    }

    let build_cov = Command::new(env!("CARGO_BIN_EXE_accounting-skills"))
        .args(["build-coverage", "--write", "--root"])
        .arg(root)
        .output()
        .unwrap();
    assert!(build_cov.status.success(), "{build_cov:?}");
    dir
}

#[test]
fn accuracy_page_quotes_the_checks_of_this_commit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    accuracy::check(&root).unwrap();
}

#[test]
fn a_table_names_what_fails() {
    let report = citations::Report {
        rulings: 3,
        rulings_resolved: 2,
        sections: 4,
        sections_resolved: 4,
        sections_exist: 3,
        sections_absent: 1,
        ..Default::default()
    };
    let text = accuracy_table(&report, "1 fabricated card");
    assert!(text.contains("| 3 | 2 | 1 unresolved, listed by `check-citations` |"));
    assert!(text.contains("| 4 | 4 | none |"));
    assert!(text.contains(
        "| 4 | 3 | 0 listed exceptions, named below; 1 absent; 0 in an Act with no list |"
    ));
    let clean = citations::Report::default();
    assert!(accuracy_table(&clean, "").contains("| 0 | 0 | none | `check-citations` |"));
    assert_eq!(block("<!-- x -->\nbody\n", "x"), None);
    assert_eq!(listed_exceptions("# note\n\nA 1: why\n"), "- A 1: why\n");
}

#[test]
fn check_accuracy_writes_checks_and_detects_staleness_and_failures() {
    let dir = setup_repo(false);
    let root = dir.path();

    // Initially empty blocks fail check mode with exit 2.
    assert_eq!(run_cli(root, &["--check"]).unwrap(), 2);
    assert!(accuracy::check(root).is_err());

    // --write updates docs/ACCURACY.md and passes (citations fail on unused exception here -> exit 2).
    assert_eq!(run_cli(root, &["--write"]).unwrap(), 2);

    // Drop the unused exception so all gates pass cleanly.
    write_file(
        root,
        "tools/accounting-skills/section-index/exceptions.txt",
        "# Empty\n",
    );
    assert_eq!(run_cli(root, &["--write"]).unwrap(), 0);
    assert_eq!(run_cli(root, &[]).unwrap(), 0);
    assert_eq!(run_cli(root, &["--check"]).unwrap(), 0);
    accuracy::check(root).unwrap();

    let page = fs::read_to_string(root.join("docs/ACCURACY.md")).unwrap();
    assert!(!page.contains("`export-manifest-rounding`"));
    assert!(!page.contains("2026-11-04"));
    assert!(page.contains(
        "| 2026-11-02 | `m3` | `3333333` | task-only (observed+confirmed) | 3 | 2 | 1 | 1/2 obs; 2/3 conf | Fail: `alpha-two`; 1 observed digest later revised; 1 excluded from current pass count (superseded): `alpha-four` |"
    ));
    assert!(page.contains("1 current fail: `alpha-two`"));
    assert!(page.contains("Fail: `alpha-two`"));
    assert!(page.contains("1 unconfirmed cards |"));
    assert!(!page.contains("no current-digest observation"));
    assert!(page.contains("`alpha-two` (2026-09-08, `m1`)"));
    assert!(page.contains("`alpha-four`"));
    assert!(page.contains("Verdicts pending (`alpha-three`)"));
    assert!(page.contains("- none\n"));

    // Stale docs/ACCURACY.md exits 2.
    write_file(
        root,
        "docs/ACCURACY.md",
        &page.replace("`alpha-two`", "`alpha-stale`"),
    );
    assert_eq!(run_cli(root, &[]).unwrap(), 2);

    // Restoring, breaking or removing coverage.json exits 2; a directory raises Err.
    assert_eq!(run_cli(root, &["--write"]).unwrap(), 0);
    write_file(root, "coverage.json", "{}\n");
    assert_eq!(run_cli(root, &[]).unwrap(), 2);
    fs::remove_file(root.join("coverage.json")).unwrap();
    assert_eq!(run_cli(root, &[]).unwrap(), 2);
    fs::create_dir(root.join("coverage.json")).unwrap();
    assert!(run_cli(root, &[]).is_err());
    fs::remove_dir(root.join("coverage.json")).unwrap();

    // Missing start or end marker block returns Err.
    write_file(root, "docs/ACCURACY.md", "# Broken\n");
    assert!(run_cli(root, &["--write"]).is_err());
    write_file(root, "docs/ACCURACY.md", "<!-- accuracy table -->\nbody\n");
    assert!(run_cli(root, &["--write"]).is_err());
}

#[test]
fn check_accuracy_lists_ungated_skills_and_rejects_bad_cli_args() {
    let dir = setup_repo(true);
    let root = dir.path();
    write_file(
        root,
        "tools/accounting-skills/section-index/exceptions.txt",
        "",
    );
    assert_eq!(run_cli(root, &["--write"]).unwrap(), 0);
    let page = fs::read_to_string(root.join("docs/ACCURACY.md")).unwrap();
    assert!(page.contains("- `alpha`\n"));

    // Break validation pack (untracked stray file) -> exits 2 without rewriting docs/ACCURACY.md.
    write_file(root, "validation/stray.txt", "bad");
    assert_eq!(run_cli(root, &[]).unwrap(), 2);
    assert_eq!(run_cli(root, &["--write"]).unwrap(), 2);
    assert_eq!(
        fs::read_to_string(root.join("docs/ACCURACY.md")).unwrap(),
        page
    );

    // CLI argument errors.
    assert!(cli([OsString::from("--root")].into_iter()).is_err());
    assert!(cli([OsString::from("--unknown")].into_iter()).is_err());
    assert!(cli([OsString::from("--write"), OsString::from("--check")].into_iter()).is_err());
}

#[test]
fn same_day_rerun_observed_preserves_current_digest_and_covers_plural_branches() {
    let dir = setup_repo(false);
    let root = dir.path();
    write_file(
        root,
        "tools/accounting-skills/section-index/exceptions.txt",
        "# Empty\n",
    );
    let d1 = digest(&fs::read(root.join("validation/cases/alpha-one.md")).unwrap());
    let d3 = digest(&fs::read(root.join("validation/cases/alpha-three.md")).unwrap());
    let d4 = digest(&fs::read(root.join("validation/cases/alpha-four.md")).unwrap());
    let old = "0".repeat(64);
    let zeroes = "1".repeat(64);

    // Rerun file sorts lexicographically BEFORE the stale same-day file ('a' < 'z'),
    // plus a second observed-only card (`alpha-five`) with only a superseded digest.
    write_file(
        root,
        "validation/results/2026-11-03-a-rerun-obs.json",
        &format!(
            r#"{{"schema_version":2,"model":"m4","run_date":"2026-11-03","skills_version":"444444a","runner":"Tester","input_mode":"whole-card","status":"observed","results":{{}},"provenance":{{"alpha-three":{{"input_sha256":"{zeroes}","context_sha256":"{zeroes}","rubric_sha256":"{d3}","output_sha256":"{zeroes}"}}}}}}"#
        ),
    );
    write_file(
        root,
        "validation/results/2026-11-03-z-initial-obs.json",
        &format!(
            r#"{{"schema_version":2,"model":"m4","run_date":"2026-11-03","skills_version":"444444z","runner":"Tester","input_mode":"whole-card","status":"observed","results":{{}},"provenance":{{"alpha-three":{{"input_sha256":"{zeroes}","context_sha256":"{zeroes}","rubric_sha256":"{old}","output_sha256":"{zeroes}"}},"alpha-five":{{"input_sha256":"{zeroes}","context_sha256":"{zeroes}","rubric_sha256":"{old}","output_sha256":"{zeroes}"}}}}}}"#
        ),
    );
    // Confirmed-only group with a second current fail (`alpha-four`) exercises `(false, true)` and plural fails,
    // plus an observed+confirmed group with 2 reworked unconfirmed cards.
    write_file(
        root,
        "validation/results/2026-11-05-conf-only.json",
        &format!(
            r#"{{"schema_version":2,"model":"m6","run_date":"2026-11-05","skills_version":"6666666","runner":"Tester","input_mode":"whole-card","status":"confirmed","results":{{"alpha-four":"fail"}},"provenance":{{"alpha-four":{{"input_sha256":"{zeroes}","context_sha256":"{zeroes}","rubric_sha256":"{d4}","output_sha256":"{zeroes}"}}}}}}"#
        ),
    );
    write_file(
        root,
        "validation/results/2026-11-06-obs.json",
        &format!(
            r#"{{"schema_version":2,"model":"m7","run_date":"2026-11-06","skills_version":"7777777","runner":"Tester","input_mode":"task-only","status":"observed","results":{{}},"provenance":{{"alpha-one":{{"input_sha256":"{zeroes}","context_sha256":"{zeroes}","rubric_sha256":"{d1}","output_sha256":"{zeroes}"}},"alpha-three":{{"input_sha256":"{zeroes}","context_sha256":"{zeroes}","rubric_sha256":"{d3}","output_sha256":"{zeroes}"}},"alpha-five":{{"input_sha256":"{zeroes}","context_sha256":"{zeroes}","rubric_sha256":"{old}","output_sha256":"{zeroes}"}}}}}}"#
        ),
    );
    write_file(
        root,
        "validation/results/2026-11-06-conf.json",
        &format!(
            r#"{{"schema_version":2,"model":"m7","run_date":"2026-11-06","skills_version":"7777777","runner":"Tester","input_mode":"task-only","status":"confirmed","results":{{"alpha-one":"pass"}},"provenance":{{"alpha-one":{{"input_sha256":"{zeroes}","context_sha256":"{zeroes}","rubric_sha256":"{d1}","output_sha256":"{zeroes}"}}}}}}"#
        ),
    );

    fs::remove_file(root.join("validation/results/2026-11-03-single-obs.json")).unwrap();
    for args in [&["add", "-A"][..], &["commit", "-q", "-m", "extra"][..]] {
        let mut cmd = Command::new("git");
        if args[0] == "commit" {
            cmd.args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "commit.gpgsign=false",
            ]);
        }
        assert!(cmd.args(args).current_dir(root).status().unwrap().success());
    }
    let build_cov = Command::new(env!("CARGO_BIN_EXE_accounting-skills"))
        .args(["build-coverage", "--write", "--root"])
        .arg(root)
        .output()
        .unwrap();
    assert!(build_cov.status.success(), "{build_cov:?}");

    assert_eq!(run_cli(root, &["--write"]).unwrap(), 0);
    let page = fs::read_to_string(root.join("docs/ACCURACY.md")).unwrap();
    assert!(
        page.contains("2 unconfirmed cards (1 with no current-digest observation: `alpha-five`)")
    );
    assert!(!page.contains("no current-digest observation: `alpha-three`"));
    assert!(page.contains("2 current fails: `alpha-four`, `alpha-two`"));
    assert!(page.contains("| 2026-11-05 | `m6` | `6666666` | whole-card (confirmed) | 1 | 0 | 1 | 1/1 | Fail: `alpha-four` |"));
    assert!(page.contains("2 unconfirmed at this commit (reworked)"));
}

#[test]
fn render_blocks_handles_non_data_files_all_pass_legacy_empty_obs_and_bad_routing() {
    let dir = setup_repo(false);
    let root = dir.path();
    write_file(
        root,
        "tools/accounting-skills/section-index/exceptions.txt",
        "# Empty\n",
    );
    for entry in fs::read_dir(root.join("validation/results")).unwrap() {
        fs::remove_file(entry.unwrap().path()).unwrap();
    }
    write_file(root, "validation/cases/notes.txt", "ignored\n");
    write_file(root, "validation/results/notes.txt", "ignored\n");
    write_file(
        root,
        "validation/results/2026-09-08-legacy-pass.json",
        r#"{"model":"m1","run_date":"2026-09-08","skills_version":"1111111","runner":"Tester","results":{"alpha-one":"pass"}}"#,
    );
    write_file(
        root,
        "validation/results/2026-10-01-obs-no-prov.json",
        r#"{"schema_version":2,"model":"m2","run_date":"2026-10-01","skills_version":"2222222","runner":"Tester","input_mode":"task-only","status":"observed","results":{}}"#,
    );

    let report = citations::check(root).unwrap();
    let matrix = build(root).unwrap();
    let rendered = render_blocks(root, &report, "5 cards", &matrix).unwrap();
    assert!(
        rendered
            .validation_accuracy_table
            .contains("| 1 legacy record (1 cards) | 1 of 1 verdicts | none |")
    );
    assert!(
        rendered.validation_accuracy_table.contains(
            "| Validation cards: superseded rubric digests | 5 cards | 0 current | none |"
        )
    );
    assert!(
        rendered
            .dated_runs_table
            .contains("Legacy record (no rubric digests)")
    );
    assert!(rendered.dated_runs_table.contains("2026-10-01"));

    write_file(root, "validation/routing-cases.yaml", "key: value\n");
    assert!(render_blocks(root, &report, "5 cards", &matrix).is_err());

    #[cfg(unix)]
    {
        write_file(
            root,
            "validation/routing-cases.yaml",
            "- id: alpha-route\n  skill: alpha\n  not: []\n  prompt: Check alpha workflow.\n",
        );
        assert!(render_blocks(root, &report, "5 cards", &matrix).is_ok());

        let outside = tempfile::tempdir().unwrap();
        let escaped = outside.path().join("escape.txt");
        fs::write(&escaped, "# Outside\n").unwrap();
        let exceptions = root.join("tools/accounting-skills/section-index/exceptions.txt");
        fs::remove_file(&exceptions).unwrap();
        std::os::unix::fs::symlink(&escaped, &exceptions).unwrap();
        let Err(err) = render_blocks(root, &report, "5 cards", &matrix) else {
            panic!("expected render_blocks to reject escaping symlink");
        };
        assert!(
            err.to_string().contains("escapes the repository root"),
            "{err}"
        );
    }
}
