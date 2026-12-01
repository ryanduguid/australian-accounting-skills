// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Builds and checks the dated Australian accuracy tables in `docs/ACCURACY.md`.

mod runs;
mod tables;

use crate::{
    Matrix, Result, VERIFICATION_PAGE, build, canonical_root, citations, read_text, replace_file,
    strict_yaml, validation, verification_page, within_root,
};
use runs::{ResultsSummary, analyze_results, card_hashes};
use std::{
    ffi::OsString,
    io::{self, Write as _},
    path::{Path, PathBuf},
};
use tables::{render_dated_runs_table, render_ungated_skills, render_validation_table};

pub use tables::{accuracy_table, listed_exceptions};

pub const ACCURACY_PAGE: &str = "docs/ACCURACY.md";
const EXCEPTIONS_FILE: &str = "tools/accounting-skills/section-index/exceptions.txt";
const ROUTING_CASES: &str = "validation/routing-cases.yaml";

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

fn summary_line(
    report: &citations::Report,
    summary: &ResultsSummary,
    routing_count: usize,
    figures: (usize, usize),
    matrix: &Matrix,
) -> String {
    format!(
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
    )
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
        summary_line: summary_line(report, &summary, routing_count, figures, matrix),
    })
}

fn check_coverage_files(root: &Path, matrix: &Matrix) -> Result<Vec<String>> {
    let root = canonical_root(root)?;
    let matrix_json = serde_json::to_string_pretty(matrix)? + "\n";
    let page_md = verification_page(matrix);
    let mut stale = Vec::new();
    for (rel, expected) in [("coverage.json", matrix_json), (VERIFICATION_PAGE, page_md)] {
        let path = within_root(&root, Path::new(rel))?;
        if !path.starts_with(&root) {
            return Err("path escapes the repository root".into());
        }
        let current = match read_text(&path) {
            Ok(text) => text,
            Err(error)
                if error
                    .downcast_ref::<io::Error>()
                    .is_some_and(|io_err| io_err.kind() == io::ErrorKind::NotFound) =>
            {
                String::new()
            }
            Err(error) => return Err(error),
        };
        if current != expected {
            stale.push(format!(
                "{rel} is out of date. Run: cargo run --locked --manifest-path tools/accounting-skills/Cargo.toml -- build-coverage --write"
            ));
        }
    }
    Ok(stale)
}

fn collect_failures(
    root: &Path,
    report: &citations::Report,
    val_status: u8,
    val_output: &str,
    matrix: &Matrix,
) -> Result<Vec<String>> {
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
    failures.extend(check_coverage_files(root, matrix)?);
    Ok(failures)
}

fn block_targets(rendered: &RenderedBlocks) -> [(&'static str, &str); 5] {
    [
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
    ]
}

fn apply_blocks(
    page_path: &Path,
    page_text: &str,
    write: bool,
    rendered: &RenderedBlocks,
    mut failures: Vec<String>,
) -> Result<(u8, String, String)> {
    let targets = block_targets(rendered);
    if write {
        let mut updated = page_text.to_owned();
        for (name, expected) in targets {
            updated = replace_block(&updated, name, expected)?;
        }
        replace_file(page_path, &updated)?;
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
        if block(page_text, name) != Some(expected) {
            failures.push(format!(
                "{ACCURACY_PAGE} block '{name}' is out of date. Run: cargo run --locked --manifest-path tools/accounting-skills/Cargo.toml -- check-accuracy --write"
            ));
        }
    }
    if failures.is_empty() {
        Ok((0, rendered.summary_line.clone(), String::new()))
    } else {
        Ok((2, String::new(), failures.join("\n") + "\n"))
    }
}

fn run_command(root: &Path, write: bool) -> Result<(u8, String, String)> {
    let root = canonical_root(root)?;
    let report = citations::check(&root)?;
    let (val_status, val_output) = validation::main(&root)?;
    let validated = val_output
        .strip_prefix("Validation pack checks passed: ")
        .and_then(|rest| rest.strip_suffix(", exact tracked inventory.\n"));
    let matrix = build(&root)?;
    let failures = collect_failures(&root, &report, val_status, &val_output, &matrix)?;
    let Some(validated) = validated.filter(|_| val_status == 0) else {
        return Ok((2, String::new(), failures.join("\n") + "\n"));
    };
    let rendered = render_blocks(&root, &report, validated, &matrix)?;
    let page_path = within_root(&root, Path::new(ACCURACY_PAGE))?;
    if !page_path.starts_with(&root) {
        return Err("path escapes the repository root".into());
    }
    let page_text = read_text(&page_path)?;
    apply_blocks(&page_path, &page_text, write, &rendered, failures)
}

pub fn check(root: &Path) -> Result<()> {
    let (status, _, stderr) = run_command(root, false)?;
    if status == 0 {
        Ok(())
    } else {
        Err(stderr.trim_end().into())
    }
}

fn parse_args(args: impl Iterator<Item = OsString>) -> Result<(PathBuf, bool)> {
    let mut root = std::env::current_dir()?;
    let mut write = false;
    let mut check_flag = false;
    let usage = "usage: accounting-skills check-accuracy [--root PATH] [--write | --check]";
    let mut args = args;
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
    Ok((root, write))
}

pub fn cli(args: impl Iterator<Item = OsString>) -> Result<u8> {
    let (root, write) = parse_args(args)?;
    let (status, stdout, stderr) = run_command(&root, write)?;
    if !stdout.is_empty() {
        io::stdout().write_all(stdout.as_bytes())?;
    }
    if !stderr.is_empty() {
        io::stderr().write_all(stderr.as_bytes())?;
    }
    Ok(status)
}
