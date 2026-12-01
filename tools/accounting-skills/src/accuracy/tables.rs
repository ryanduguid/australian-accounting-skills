// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Formats the accuracy, validation-coverage, dated-runs and gap tables.

use super::runs::{ResultsSummary, RunGroup, run_case_count};
use crate::{Matrix, citations};
use std::{collections::BTreeSet, fmt::Write as _};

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

fn current_fail_note(summary: &ResultsSummary) -> String {
    let count = summary.confirmed_current_fail.len();
    if count == 0 {
        "0 current fails".to_owned()
    } else {
        format!(
            "{}: {}",
            count_noun(count, "current fail", "current fails"),
            backtick_list(&summary.confirmed_current_fail)
        )
    }
}

fn legacy_fail_note(summary: &ResultsSummary) -> String {
    if summary.legacy_fails.is_empty() {
        return "none".to_owned();
    }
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
}

fn superseded_note(summary: &ResultsSummary) -> String {
    let count = summary.confirmed_noncurrent_only.len();
    if count == 0 {
        "none".to_owned()
    } else {
        format!(
            "{count} excluded until rerun: {}",
            backtick_list(&summary.confirmed_noncurrent_only)
        )
    }
}

fn observed_note(summary: &ResultsSummary) -> String {
    let observed_only = summary.observed_only.len();
    if summary.observed_latest_noncurrent.is_empty() {
        format!("{observed_only} unconfirmed cards")
    } else {
        format!(
            "{observed_only} unconfirmed cards ({} with superseded digest: {})",
            summary.observed_latest_noncurrent.len(),
            backtick_list(&summary.observed_latest_noncurrent)
        )
    }
}

fn card_validation_rows(summary: &ResultsSummary) -> String {
    let total = summary.total_cards;
    let pass = summary.confirmed_current_pass.len();
    let noncurrent = summary.confirmed_noncurrent_only.len();
    let observed = summary.observed_only.len();
    let never_run = summary.never_run;
    let legacy = count_noun(summary.legacy_records, "legacy record", "legacy records");
    format!(
        "| Validation cards: current confirmed verdicts | {total} cards | {pass} pass | {}; {noncurrent} superseded-digest cards excluded, {observed} observed only, {never_run} not run |\n\
         | Validation cards: historical model fails | {legacy} ({} cards) | {} of {} verdicts | {} |\n\
         | Validation cards: superseded rubric digests | {total} cards | {pass} current | {} |\n\
         | Validation cards: observed-only (unconfirmed) | {total} cards | 0 confirmed | {} |\n\
         | Validation cards: no recorded model run | {total} cards | 0 | {never_run} cards not run |\n",
        current_fail_note(summary),
        summary.legacy_cards,
        summary.legacy_pass_verdicts,
        summary.legacy_total_verdicts,
        legacy_fail_note(summary),
        superseded_note(summary),
        observed_note(summary),
    )
}

fn skill_coverage_rows(matrix: &Matrix, routing_count: usize, figures: (usize, usize)) -> String {
    let totals = &matrix.totals;
    let indexed_skills = totals.skills - totals.skills_source_exempt;
    let unreviewed = totals.sources_indexed - totals.sources_reviewed;
    let unreachable: usize = matrix.skills.iter().map(|r| r.sources.unreachable).sum();
    let moved: usize = matrix
        .skills
        .iter()
        .map(|r| r.sources.moved_since_review.len())
        .sum();
    let unconfirmed = totals.skills - totals.skills_with_confirmed_pass;
    let ungated = totals.skills - totals.skills_with_behavioural_gate;
    let fig_cards = count_noun(figures.0, "card", "cards");
    let fig_fields = count_noun(figures.1, "field", "fields");
    format!(
        "| Routing cases (skill selection) | {routing_count} prompts ({} skills) | 0 JSON result records | All {routing_count} prompts checked structurally; 0 records in `validation/results/` |\n\
         | Figures cards (lodged return fields) | {fig_cards} ({fig_fields}) | 0 | {fig_cards} ({fig_fields}) not run |\n\
         | Skills: current confirmed card passes | {} skills | {} | {unconfirmed} skills have 0 current confirmed passes; {} skills have only a seeded missing-evidence card |\n\
         | Skills: Python behavioural test gates | {} skills | {} | {ungated} skills have no test in `tests/`, named below |\n\
         | Primary sources: human review and availability | {} sources ({indexed_skills} skills; {} exempt) | {} reviewed | {unreviewed} unreviewed; {unreachable} unreachable across {} skills; {moved} changed since review across {} skills |\n",
        totals.skills,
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

pub(super) fn render_validation_table(
    summary: &ResultsSummary,
    matrix: &Matrix,
    routing_count: usize,
    figures: (usize, usize),
) -> String {
    format!(
        "| Australian question set or gate | Inventory | Passed | Failing, excluded or not run |\n\
         | --- | --- | --- | --- |\n{}{}",
        card_validation_rows(summary),
        skill_coverage_rows(matrix, routing_count, figures),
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

fn append_confirmed_run_notes(run: &RunGroup, notes: &mut Vec<String>) {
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
        let count = count_noun(
            run.observed_noncurrent.len(),
            "observed digest",
            "observed digests",
        );
        notes.push(format!("{count} later revised"));
    }
}

fn append_pending_run_notes(run: &RunGroup, notes: &mut Vec<String>) {
    if run.observed_cases.len() == 1 && run.observed_noncurrent.is_empty() {
        let only = run.observed_cases.iter().next().unwrap();
        notes.push(format!("Verdicts pending (`{only}`)"));
    } else {
        notes.push("Verdicts pending".to_owned());
    }
    if !run.observed_noncurrent.is_empty() {
        let count = count_noun(
            run.observed_noncurrent.len(),
            "superseded digest",
            "superseded digests",
        );
        notes.push(format!(
            "{count}: {}",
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
        if run.has_confirmed {
            append_confirmed_run_notes(run, &mut notes);
        } else {
            append_pending_run_notes(run, &mut notes);
        }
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

pub(super) fn render_dated_runs_table(runs: &[RunGroup]) -> String {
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

pub(super) fn render_ungated_skills(matrix: &Matrix) -> String {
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
