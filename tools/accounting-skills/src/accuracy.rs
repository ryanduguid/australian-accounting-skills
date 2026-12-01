// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Builds and checks the dated Australian accuracy tables in `docs/ACCURACY.md`.

use crate::{
    Matrix, Result, VERIFICATION_PAGE, build, canonical_root, citations, entries, read_text,
    replace_file, strict_yaml, trial, validation, verification_page, within_root,
};
use serde_json::{Map, Value};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    fmt::Write as _,
    fs,
    io::{self, Write as _},
    path::{Path, PathBuf},
};

pub const ACCURACY_PAGE: &str = "docs/ACCURACY.md";
const EXCEPTIONS_FILE: &str = "tools/accounting-skills/section-index/exceptions.txt";
const ROUTING_CASES: &str = "validation/routing-cases.yaml";

#[derive(Default)]
struct RunGroup {
    run_date: String,
    model: String,
    short_commit: String,
    input_mode: String,
    has_legacy: bool,
    has_observed: bool,
    has_confirmed: bool,
    legacy_cards: usize,
    legacy_pass: usize,
    legacy_fails: Vec<String>,
    observed_cases: BTreeSet<String>,
    observed_noncurrent: BTreeSet<String>,
    confirmed_pass: BTreeSet<String>,
    confirmed_fail: BTreeSet<String>,
    confirmed_noncurrent: BTreeSet<String>,
}

struct ResultsSummary {
    total_cards: usize,
    confirmed_current_pass: BTreeSet<String>,
    confirmed_current_fail: BTreeSet<String>,
    confirmed_noncurrent_only: BTreeSet<String>,
    observed_only: BTreeSet<String>,
    observed_latest_noncurrent: BTreeSet<String>,
    never_run: usize,
    legacy_records: usize,
    legacy_cards: usize,
    legacy_total_verdicts: usize,
    legacy_pass_verdicts: usize,
    legacy_fails: Vec<(String, String, String)>,
    runs: Vec<RunGroup>,
}

#[derive(Default)]
struct ResultAccumulator {
    confirmed_current_pass: BTreeSet<String>,
    confirmed_current_fail: BTreeSet<String>,
    confirmed_noncurrent_all: BTreeSet<String>,
    observed_all: BTreeSet<String>,
    observed_latest_current: BTreeMap<String, bool>,
    legacy_all: BTreeSet<String>,
    legacy_records: usize,
    legacy_total_verdicts: usize,
    legacy_pass_verdicts: usize,
    legacy_fails: Vec<(String, String, String)>,
    groups: BTreeMap<(String, String, String, String), RunGroup>,
}

pub struct RenderedBlocks {
    pub accuracy_table: String,
    pub listed_exceptions: String,
    pub validation_accuracy_table: String,
    pub dated_runs_table: String,
    pub ungated_skills: String,
    pub summary_line: String,
}

/// Extracts the body between `<!-- {name} -->` and `<!-- end {name} -->`.
pub fn block<'a>(page: &'a str, name: &str) -> Option<&'a str> {
    page.split_once(&format!("<!-- {name} -->\n"))
        .and_then(|(_, rest)| rest.split_once(&format!("<!-- end {name} -->\n")))
        .map(|(section, _)| section)
}

fn replace_block(page: &str, name: &str, replacement: &str) -> Result<String> {
    let start_tag = format!("<!-- {name} -->\n");
    let end_tag = format!("<!-- end {name} -->\n");
    let (before, rest) = page
        .split_once(&start_tag)
        .ok_or_else(|| format!("{ACCURACY_PAGE} is missing <!-- {name} -->"))?;
    let (_, after) = rest
        .split_once(&end_tag)
        .ok_or_else(|| format!("{ACCURACY_PAGE} is missing <!-- end {name} -->"))?;
    Ok(format!("{before}{start_tag}{replacement}{end_tag}{after}"))
}

fn unresolved(count: usize) -> String {
    match count {
        0 => "none".to_owned(),
        count => format!("{count} unresolved, listed by `check-citations`"),
    }
}

pub fn accuracy_table(report: &citations::Report, validated: &str) -> String {
    let exceptions = match (
        report.sections_excepted,
        report.sections_absent,
        report.sections_not_indexed,
    ) {
        (0, 0, 0) => "none".to_owned(),
        (excepted, absent, not_indexed) => format!(
            "{excepted} listed exceptions, named below; {absent} absent; {not_indexed} in an Act with no list"
        ),
    };
    format!(
        "| Check | Counted | Passed | Failing or listed exceptions | Reproduce |\n\
         | --- | --- | --- | --- | --- |\n\
         | Rulings and guidance cited in a skill name a record in its `sources.json` | {} | {} | {} | `check-citations` |\n\
         | Legislative sections cited in a skill name a record in its `sources.json` | {} | {} | {} | `check-citations` |\n\
         | Resolved sections appear in their Act's section list | {} | {} | {exceptions} | `check-citations` |\n\
         | Validation pack: fabricated cards, skills, result records and figures cards match their schemas and the tracked inventory | {validated} | all | none | `validate-validation` |\n",
        report.rulings,
        report.rulings_resolved,
        unresolved(report.rulings - report.rulings_resolved),
        report.sections,
        report.sections_resolved,
        unresolved(report.sections - report.sections_resolved),
        report.sections_resolved,
        report.sections_exist,
    )
}

pub fn listed_exceptions(text: &str) -> String {
    text.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| format!("- {line}\n"))
        .collect()
}

fn short_commit(version: &str) -> String {
    version.chars().take(7).collect()
}

fn card_hashes(root: &Path) -> Result<BTreeMap<String, String>> {
    let mut hashes = BTreeMap::new();
    for path in entries(&root.join("validation/cases"))? {
        if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or("card filename is not Unicode")?;
            hashes.insert(stem.to_owned(), trial::digest(&fs::read(&path)?));
        }
    }
    Ok(hashes)
}

fn routing_case_count(root: &Path) -> Result<usize> {
    let parsed = strict_yaml::card_mapping(&read_text(&root.join(ROUTING_CASES))?)?;
    Ok(parsed
        .as_array()
        .ok_or("routing cases must be a YAML list")?
        .len())
}

fn figure_counts(root: &Path) -> Result<(usize, usize)> {
    let inventory = validation::inventory_validation_tree(root)?;
    let (_, figures) = validation::split_figure_cards(&inventory);
    let mut fields = 0usize;
    for rel in &figures {
        let data = validation::strict_json(&read_text(&root.join(rel))?, rel)?;
        fields += data["fields"].as_array().map_or(0, Vec::len);
    }
    Ok((figures.len(), fields))
}

fn backtick_list<'a>(items: impl IntoIterator<Item = &'a String>) -> String {
    items
        .into_iter()
        .map(|item| format!("`{item}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn count_noun(count: usize, singular: &str, plural: &str) -> String {
    format!("{count} {}", if count == 1 { singular } else { plural })
}

fn matches_current_digest(
    provenance: Option<&Map<String, Value>>,
    card: &str,
    hashes: &BTreeMap<String, String>,
) -> bool {
    provenance
        .and_then(|map| map.get(card))
        .and_then(|entry| entry.get("rubric_sha256"))
        .and_then(Value::as_str)
        .is_some_and(|digest| hashes.get(card).is_some_and(|cur| cur == digest))
}

fn record_legacy(
    acc: &mut ResultAccumulator,
    key: &(String, String, String, String),
    results: Option<&Map<String, Value>>,
) {
    acc.legacy_records += 1;
    let group = acc.groups.get_mut(key).unwrap();
    group.has_legacy = true;
    let Some(map) = results else {
        return;
    };
    group.legacy_cards = group.legacy_cards.max(map.len());
    for (card, verdict) in map {
        acc.legacy_all.insert(card.clone());
        acc.legacy_total_verdicts += 1;
        if verdict.as_str() == Some("pass") {
            acc.legacy_pass_verdicts += 1;
            group.legacy_pass += 1;
        } else {
            group.legacy_fails.push(card.clone());
            acc.legacy_fails
                .push((card.clone(), key.0.clone(), key.1.clone()));
        }
    }
}

fn record_observed(
    acc: &mut ResultAccumulator,
    key: &(String, String, String, String),
    provenance: Option<&Map<String, Value>>,
    hashes: &BTreeMap<String, String>,
) {
    let group = acc.groups.get_mut(key).unwrap();
    group.has_observed = true;
    let Some(prov) = provenance else {
        return;
    };
    for card in prov.keys() {
        acc.observed_all.insert(card.clone());
        group.observed_cases.insert(card.clone());
        let matches = matches_current_digest(Some(prov), card, hashes);
        acc.observed_latest_current.insert(card.clone(), matches);
        if !matches {
            group.observed_noncurrent.insert(card.clone());
        }
    }
}

fn record_confirmed(
    acc: &mut ResultAccumulator,
    key: &(String, String, String, String),
    results: Option<&Map<String, Value>>,
    provenance: Option<&Map<String, Value>>,
    hashes: &BTreeMap<String, String>,
) {
    let group = acc.groups.get_mut(key).unwrap();
    group.has_confirmed = true;
    let Some(map) = results else {
        return;
    };
    for (card, verdict) in map {
        let passed = verdict.as_str() == Some("pass");
        let current = matches_current_digest(provenance, card, hashes);
        if current {
            let set = if passed {
                &mut acc.confirmed_current_pass
            } else {
                &mut acc.confirmed_current_fail
            };
            set.insert(card.clone());
        } else {
            acc.confirmed_noncurrent_all.insert(card.clone());
            group.confirmed_noncurrent.insert(card.clone());
        }
        let group_set = if passed {
            &mut group.confirmed_pass
        } else {
            &mut group.confirmed_fail
        };
        group_set.insert(card.clone());
    }
}

fn analyze_results(root: &Path, hashes: &BTreeMap<String, String>) -> Result<ResultsSummary> {
    let mut acc = ResultAccumulator::default();
    for path in entries(&root.join("validation/results"))? {
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        let label = path.file_name().unwrap().to_string_lossy().into_owned();
        let data = validation::strict_json(&read_text(&path)?, &label)?;
        let run_date = data["run_date"].as_str().unwrap_or_default().to_owned();
        let model = data["model"].as_str().unwrap_or_default().to_owned();
        let commit = short_commit(data["skills_version"].as_str().unwrap_or_default());
        let status = data
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("legacy");
        let input_mode = data
            .get("input_mode")
            .and_then(Value::as_str)
            .unwrap_or("legacy")
            .to_owned();
        let key = (
            run_date.clone(),
            model.clone(),
            input_mode.clone(),
            commit.clone(),
        );
        acc.groups.entry(key.clone()).or_insert_with(|| RunGroup {
            run_date,
            model,
            short_commit: commit,
            input_mode,
            ..Default::default()
        });
        let results = data["results"].as_object();
        let provenance = data.get("provenance").and_then(Value::as_object);
        match status {
            "legacy" => record_legacy(&mut acc, &key, results),
            "observed" => record_observed(&mut acc, &key, provenance, hashes),
            "confirmed" => record_confirmed(&mut acc, &key, results, provenance, hashes),
            _ => {}
        }
    }

    let confirmed_noncurrent_only: BTreeSet<String> = acc
        .confirmed_noncurrent_all
        .difference(&acc.confirmed_current_pass)
        .filter(|card| !acc.confirmed_current_fail.contains(*card))
        .cloned()
        .collect();
    let all_confirmed: BTreeSet<String> = acc
        .confirmed_current_pass
        .iter()
        .chain(&acc.confirmed_current_fail)
        .chain(&confirmed_noncurrent_only)
        .cloned()
        .collect();
    let observed_only: BTreeSet<String> = acc
        .observed_all
        .difference(&all_confirmed)
        .cloned()
        .collect();
    let observed_latest_noncurrent: BTreeSet<String> = observed_only
        .iter()
        .filter(|card| acc.observed_latest_current.get(*card) == Some(&false))
        .cloned()
        .collect();
    let covered_any: BTreeSet<String> = all_confirmed
        .iter()
        .chain(&observed_only)
        .chain(&acc.legacy_all)
        .cloned()
        .collect();
    let never_run = hashes.len().saturating_sub(covered_any.len());

    let mut runs: Vec<RunGroup> = acc.groups.into_values().collect();
    runs.sort_by_key(|run| {
        (
            run.run_date.clone(),
            Reverse(run_case_count(run)),
            run.confirmed_pass.len(),
            run.model.clone(),
            run.input_mode.clone(),
            run.short_commit.clone(),
        )
    });

    Ok(ResultsSummary {
        total_cards: hashes.len(),
        confirmed_current_pass: acc.confirmed_current_pass,
        confirmed_current_fail: acc.confirmed_current_fail,
        confirmed_noncurrent_only,
        observed_only,
        observed_latest_noncurrent,
        never_run,
        legacy_records: acc.legacy_records,
        legacy_cards: acc.legacy_all.len(),
        legacy_total_verdicts: acc.legacy_total_verdicts,
        legacy_pass_verdicts: acc.legacy_pass_verdicts,
        legacy_fails: acc.legacy_fails,
        runs,
    })
}

fn run_case_count(run: &RunGroup) -> usize {
    if run.has_legacy {
        run.legacy_cards
    } else if run.has_observed {
        run.observed_cases.len()
    } else {
        run.confirmed_pass.len() + run.confirmed_fail.len()
    }
}

fn render_validation_table(
    summary: &ResultsSummary,
    matrix: &Matrix,
    routing_count: usize,
    figures: (usize, usize),
) -> String {
    let totals = &matrix.totals;
    let current_pass = summary.confirmed_current_pass.len();
    let current_fail = summary.confirmed_current_fail.len();
    let noncurrent = summary.confirmed_noncurrent_only.len();
    let observed_only = summary.observed_only.len();

    let current_fail_note = if current_fail == 0 {
        "0 current fails".to_owned()
    } else {
        format!(
            "{}: {}",
            count_noun(current_fail, "current fail", "current fails"),
            backtick_list(&summary.confirmed_current_fail)
        )
    };
    let legacy_fail_note = if summary.legacy_fails.is_empty() {
        "none".to_owned()
    } else {
        let items: Vec<String> = summary
            .legacy_fails
            .iter()
            .map(|(card, date, model)| format!("`{card}` ({date}, `{model}`)"))
            .collect();
        format!(
            "{}: {}",
            count_noun(summary.legacy_fails.len(), "fail", "fails"),
            items.join(", ")
        )
    };
    let superseded_note = if noncurrent == 0 {
        "none".to_owned()
    } else {
        format!(
            "{noncurrent} excluded until rerun: {}",
            backtick_list(&summary.confirmed_noncurrent_only)
        )
    };
    let observed_note = if summary.observed_latest_noncurrent.is_empty() {
        format!("{observed_only} unconfirmed cards")
    } else {
        format!(
            "{observed_only} unconfirmed cards ({} with superseded digest: {})",
            summary.observed_latest_noncurrent.len(),
            backtick_list(&summary.observed_latest_noncurrent)
        )
    };

    let indexed_skills = totals.skills - totals.skills_source_exempt;
    let unreviewed_sources = totals.sources_indexed - totals.sources_reviewed;
    let unreachable_sources: usize = matrix
        .skills
        .iter()
        .map(|row| row.sources.unreachable)
        .sum();
    let moved_sources: usize = matrix
        .skills
        .iter()
        .map(|row| row.sources.moved_since_review.len())
        .sum();
    let unconfirmed_skills = totals.skills - totals.skills_with_confirmed_pass;
    let ungated_skills = totals.skills - totals.skills_with_behavioural_gate;

    format!(
        "| Australian question set or gate | Inventory | Passed | Failing, excluded or not run |\n\
         | --- | --- | --- | --- |\n\
         | Validation cards: current confirmed verdicts | {} cards | {current_pass} pass | {current_fail_note}; {noncurrent} superseded-digest cards excluded, {observed_only} observed only, {} not run |\n\
         | Validation cards: historical model fails | {} ({} cards) | {} of {} verdicts | {legacy_fail_note} |\n\
         | Validation cards: superseded rubric digests | {} cards | {current_pass} current | {superseded_note} |\n\
         | Validation cards: observed-only (unconfirmed) | {} cards | 0 confirmed | {observed_note} |\n\
         | Validation cards: no recorded model run | {} cards | 0 | {} cards not run |\n\
         | Routing cases (skill selection) | {routing_count} prompts ({} skills) | 0 JSON result records | All {routing_count} prompts checked structurally; 0 records in `validation/results/` |\n\
         | Figures cards (lodged return fields) | {} ({}) | 0 | {} ({}) not run |\n\
         | Skills: current confirmed card passes | {} skills | {} | {unconfirmed_skills} skills have 0 current confirmed passes; {} skills have only a seeded missing-evidence card |\n\
         | Skills: Python behavioural test gates | {} skills | {} | {ungated_skills} skills have no test in `tests/`, named below |\n\
         | Primary sources: human review and availability | {} sources ({indexed_skills} skills; {} exempt) | {} reviewed | {unreviewed_sources} unreviewed; {unreachable_sources} unreachable across {} skills; {moved_sources} changed since review across {} skills |\n",
        summary.total_cards,
        summary.never_run,
        count_noun(summary.legacy_records, "legacy record", "legacy records"),
        summary.legacy_cards,
        summary.legacy_pass_verdicts,
        summary.legacy_total_verdicts,
        summary.total_cards,
        summary.total_cards,
        summary.total_cards,
        summary.never_run,
        totals.skills,
        count_noun(figures.0, "card", "cards"),
        count_noun(figures.1, "field", "fields"),
        count_noun(figures.0, "card", "cards"),
        count_noun(figures.1, "field", "fields"),
        totals.skills,
        totals.skills_with_confirmed_pass,
        totals.skills_with_only_the_seeded_case,
        totals.skills,
        totals.skills_with_behavioural_gate,
        totals.sources_indexed,
        totals.skills_source_exempt,
        totals.sources_reviewed,
        totals.skills_with_unreachable_sources,
        totals.skills_with_sources_moved_since_review,
    )
}

fn run_mode_label(run: &RunGroup) -> String {
    if run.has_legacy {
        return "legacy".to_owned();
    }
    match (run.has_observed, run.has_confirmed) {
        (true, true) => format!("{} (observed+confirmed)", run.input_mode),
        (true, false) => format!("{} (observed)", run.input_mode),
        (false, true) => format!("{} (confirmed)", run.input_mode),
        (false, false) => run.input_mode.clone(),
    }
}

fn run_digests_cell(run: &RunGroup) -> String {
    if run.has_legacy {
        return "n/a".to_owned();
    }
    let obs_total = run.observed_cases.len();
    let obs_cur = obs_total - run.observed_noncurrent.len();
    let conf_total = run.confirmed_pass.len() + run.confirmed_fail.len();
    let conf_cur = conf_total - run.confirmed_noncurrent.len();
    match (run.has_observed, run.has_confirmed) {
        (true, false) => format!("{obs_cur}/{obs_total}"),
        (false, true) => format!("{conf_cur}/{conf_total}"),
        (true, true)
            if obs_cur == obs_total && conf_cur == conf_total && obs_total == conf_total =>
        {
            format!("{conf_cur}/{conf_total}")
        }
        (true, true) => format!("{obs_cur}/{obs_total} obs; {conf_cur}/{conf_total} conf"),
        (false, false) => "n/a".to_owned(),
    }
}

fn append_observed_notes(run: &RunGroup, notes: &mut Vec<String>) {
    if run.has_confirmed {
        let confirmed: BTreeSet<&String> = run
            .confirmed_pass
            .iter()
            .chain(&run.confirmed_fail)
            .collect();
        let unconfirmed: Vec<&String> = run
            .observed_cases
            .iter()
            .filter(|card| !confirmed.contains(card))
            .collect();
        if unconfirmed.len() == 1 {
            notes.push(format!(
                "1 unconfirmed at this commit (reworked): `{}`",
                unconfirmed[0]
            ));
        } else if !unconfirmed.is_empty() {
            notes.push(format!(
                "{} unconfirmed at this commit (reworked)",
                unconfirmed.len()
            ));
        }
        if !run.observed_noncurrent.is_empty() {
            notes.push(format!(
                "{} later revised",
                count_noun(
                    run.observed_noncurrent.len(),
                    "observed digest",
                    "observed digests"
                )
            ));
        }
        return;
    }
    if run.observed_cases.len() == 1 && run.observed_noncurrent.is_empty() {
        let only = run.observed_cases.iter().next().unwrap();
        notes.push(format!("Verdicts pending (`{only}`)"));
    } else {
        notes.push("Verdicts pending".to_owned());
    }
    if !run.observed_noncurrent.is_empty() {
        notes.push(format!(
            "{}: {}",
            count_noun(
                run.observed_noncurrent.len(),
                "superseded digest",
                "superseded digests"
            ),
            backtick_list(&run.observed_noncurrent)
        ));
    }
}

fn run_notes_cell(run: &RunGroup) -> String {
    if run.has_legacy {
        return if run.legacy_fails.is_empty() {
            "Legacy record (no rubric digests)".to_owned()
        } else {
            format!("Fail: {}", backtick_list(&run.legacy_fails))
        };
    }
    let mut notes = Vec::new();
    if !run.confirmed_fail.is_empty() {
        notes.push(format!("Fail: {}", backtick_list(&run.confirmed_fail)));
    }
    if run.has_observed {
        append_observed_notes(run, &mut notes);
    }
    if !run.confirmed_noncurrent.is_empty() {
        notes.push(format!(
            "{} excluded from current pass count (superseded): {}",
            run.confirmed_noncurrent.len(),
            backtick_list(&run.confirmed_noncurrent)
        ));
    }
    if notes.is_empty() {
        "none".to_owned()
    } else {
        notes.join("; ")
    }
}

fn render_dated_runs_table(runs: &[RunGroup]) -> String {
    let mut out = String::from(
        "| Date | Model | Commit | Mode | Cases | Pass | Fail | Current digests | Notes |\n\
         | --- | --- | --- | --- | --- | --- | --- | --- | --- |\n",
    );
    for run in runs {
        let cases = run_case_count(run);
        let (pass, fail) = if run.has_legacy {
            (run.legacy_pass, run.legacy_fails.len())
        } else {
            (run.confirmed_pass.len(), run.confirmed_fail.len())
        };
        let _ = writeln!(
            out,
            "| {} | `{}` | `{}` | {} | {cases} | {pass} | {fail} | {} | {} |",
            run.run_date,
            run.model,
            run.short_commit,
            run_mode_label(run),
            run_digests_cell(run),
            run_notes_cell(run),
        );
    }
    out
}

fn render_ungated_skills(matrix: &Matrix) -> String {
    let missing: Vec<&str> = matrix
        .skills
        .iter()
        .filter(|row| row.gates.behavioural.is_empty())
        .map(|row| row.skill.as_str())
        .collect();
    if missing.is_empty() {
        return "- none\n".to_owned();
    }
    let mut out = String::new();
    for skill in missing {
        let _ = writeln!(out, "- `{skill}`");
    }
    out
}

pub fn render_blocks(
    root: &Path,
    report: &citations::Report,
    validated: &str,
    matrix: &Matrix,
) -> Result<RenderedBlocks> {
    let exceptions_text = read_text(&root.join(EXCEPTIONS_FILE))?;
    let hashes = card_hashes(root)?;
    let summary = analyze_results(root, &hashes)?;
    let routing_count = routing_case_count(root)?;
    let figures = figure_counts(root)?;

    let summary_line = format!(
        "Accuracy checks passed: {}/{} rulings, {}/{} sections ({} indexed, {} exceptions, {} unindexed); {} cards ({} current confirmed pass, {} current fail, {} superseded, {} observed-only, {} not run); {} routing prompts; {} figures cards ({} lodged fields); {} skills ({} confirmed, {} gated, {}/{} sources reviewed).\n",
        report.rulings_resolved,
        report.rulings,
        report.sections_resolved,
        report.sections,
        report.sections_exist,
        report.sections_excepted,
        report.sections_not_indexed,
        summary.total_cards,
        summary.confirmed_current_pass.len(),
        summary.confirmed_current_fail.len(),
        summary.confirmed_noncurrent_only.len(),
        summary.observed_only.len(),
        summary.never_run,
        routing_count,
        figures.0,
        figures.1,
        matrix.totals.skills,
        matrix.totals.skills_with_confirmed_pass,
        matrix.totals.skills_with_behavioural_gate,
        matrix.totals.sources_reviewed,
        matrix.totals.sources_indexed,
    );
    Ok(RenderedBlocks {
        accuracy_table: accuracy_table(report, validated),
        listed_exceptions: listed_exceptions(&exceptions_text),
        validation_accuracy_table: render_validation_table(
            &summary,
            matrix,
            routing_count,
            figures,
        ),
        dated_runs_table: render_dated_runs_table(&summary.runs),
        ungated_skills: render_ungated_skills(matrix),
        summary_line,
    })
}

fn check_coverage_files(root: &Path, matrix: &Matrix) -> Result<Vec<String>> {
    let matrix_json = serde_json::to_string_pretty(matrix)? + "\n";
    let page_md = verification_page(matrix);
    let mut stale = Vec::new();
    for (rel, expected) in [("coverage.json", matrix_json), (VERIFICATION_PAGE, page_md)] {
        let path = within_root(root, Path::new(rel))?;
        let current = if path.is_file() {
            read_text(&path)?
        } else {
            String::new()
        };
        if current != expected {
            stale.push(format!(
                "{rel} is out of date. Run: cargo run --locked --manifest-path tools/accounting-skills/Cargo.toml -- build-coverage --write"
            ));
        }
    }
    Ok(stale)
}

fn run_command(root: &Path, write: bool) -> Result<(u8, String, String)> {
    let root = canonical_root(root)?;
    let report = citations::check(&root)?;
    let (val_status, val_output) = validation::main(&root)?;
    let validated = val_output
        .strip_prefix("Validation pack checks passed: ")
        .and_then(|rest| rest.strip_suffix(", exact tracked inventory.\n"));
    let matrix = build(&root)?;

    let mut failures: Vec<String> = report
        .unmatched
        .iter()
        .map(|item| {
            format!(
                "{}:{}: {}: {}",
                item.file, item.line, item.citation, item.reason
            )
        })
        .collect();
    if val_status != 0 {
        failures.push(val_output.trim_end().to_owned());
    }
    failures.extend(check_coverage_files(&root, &matrix)?);

    let rendered = render_blocks(
        &root,
        &report,
        validated.unwrap_or("validation failed"),
        &matrix,
    )?;
    let page_path = within_root(&root, Path::new(ACCURACY_PAGE))?;
    let page_text = read_text(&page_path)?;

    let targets = [
        ("accuracy table", rendered.accuracy_table.as_str()),
        ("listed exceptions", rendered.listed_exceptions.as_str()),
        (
            "validation accuracy table",
            rendered.validation_accuracy_table.as_str(),
        ),
        ("dated runs table", rendered.dated_runs_table.as_str()),
        (
            "skills without behavioural tests",
            rendered.ungated_skills.as_str(),
        ),
    ];

    if write {
        let mut updated = page_text;
        for (name, expected) in targets {
            updated = replace_block(&updated, name, expected)?;
        }
        replace_file(&page_path, &updated)?;
        if failures.is_empty() {
            return Ok((
                0,
                format!("wrote {ACCURACY_PAGE}\n{}", rendered.summary_line),
                String::new(),
            ));
        }
        return Ok((2, String::new(), failures.join("\n") + "\n"));
    }

    for (name, expected) in targets {
        if block(&page_text, name) != Some(expected) {
            failures.push(format!(
                "{ACCURACY_PAGE} block '{name}' is out of date. Run: cargo run --locked --manifest-path tools/accounting-skills/Cargo.toml -- check-accuracy --write"
            ));
        }
    }
    if failures.is_empty() {
        Ok((0, rendered.summary_line, String::new()))
    } else {
        Ok((2, String::new(), failures.join("\n") + "\n"))
    }
}

pub fn check(root: &Path) -> Result<()> {
    let (status, _, stderr) = run_command(root, false)?;
    if status == 0 {
        Ok(())
    } else {
        Err(stderr.trim_end().into())
    }
}

pub fn cli(args: impl Iterator<Item = OsString>) -> Result<u8> {
    let mut args = args;
    let mut root = std::env::current_dir()?;
    let mut write = false;
    let mut check_flag = false;
    let usage = "usage: accounting-skills check-accuracy [--root PATH] [--write | --check]";
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--root") => {
                let Some(path) = args
                    .next()
                    .filter(|value| !value.as_encoded_bytes().starts_with(b"-"))
                else {
                    return Err("--root requires a path".into());
                };
                root = PathBuf::from(path);
            }
            Some("--write") => write = true,
            Some("--check") => check_flag = true,
            _ => return Err(usage.into()),
        }
    }
    if write && check_flag {
        return Err("--write and --check are mutually exclusive".into());
    }
    let (status, stdout, stderr) = run_command(&root, write)?;
    if !stdout.is_empty() {
        io::stdout().write_all(stdout.as_bytes())?;
    }
    if !stderr.is_empty() {
        io::stderr().write_all(stderr.as_bytes())?;
    }
    Ok(status)
}
