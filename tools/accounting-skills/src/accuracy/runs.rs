// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Collects validation card hashes and summarizes dated result records.

use crate::{Result, entries, read_text, trial, validation};
use serde_json::{Map, Value};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

#[derive(Default)]
pub(super) struct RunGroup {
    pub run_date: String,
    pub model: String,
    pub short_commit: String,
    pub input_mode: String,
    pub has_legacy: bool,
    pub has_observed: bool,
    pub has_confirmed: bool,
    pub legacy_cards: usize,
    pub legacy_pass: usize,
    pub legacy_fails: Vec<String>,
    pub observed_cases: BTreeSet<String>,
    pub observed_noncurrent: BTreeSet<String>,
    pub confirmed_pass: BTreeSet<String>,
    pub confirmed_fail: BTreeSet<String>,
    pub confirmed_noncurrent: BTreeSet<String>,
}

pub(super) struct ResultsSummary {
    pub total_cards: usize,
    pub confirmed_current_pass: BTreeSet<String>,
    pub confirmed_current_fail: BTreeSet<String>,
    pub confirmed_noncurrent_only: BTreeSet<String>,
    pub observed_only: BTreeSet<String>,
    pub observed_noncurrent_only: BTreeSet<String>,
    pub never_run: usize,
    pub legacy_records: usize,
    pub legacy_cards: usize,
    pub legacy_total_verdicts: usize,
    pub legacy_pass_verdicts: usize,
    pub legacy_fails: Vec<(String, String, String)>,
    pub runs: Vec<RunGroup>,
}

#[derive(Default)]
struct ResultAccumulator {
    confirmed_current_pass: BTreeSet<String>,
    confirmed_current_fail: BTreeSet<String>,
    confirmed_noncurrent_all: BTreeSet<String>,
    observed_all: BTreeSet<String>,
    observed_has_current: BTreeMap<String, bool>,
    legacy_all: BTreeSet<String>,
    legacy_records: usize,
    legacy_total_verdicts: usize,
    legacy_pass_verdicts: usize,
    legacy_fails: Vec<(String, String, String)>,
    groups: BTreeMap<(String, String, String, String), RunGroup>,
}

fn short_commit(version: &str) -> String {
    version.chars().take(7).collect()
}

pub(super) fn card_hashes(root: &Path) -> Result<BTreeMap<String, String>> {
    let mut hashes = BTreeMap::new();
    for path in entries(&crate::within_root(root, Path::new("validation/cases"))?)? {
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
    group.legacy_cards = group.legacy_cards.max(results.map_or(0, Map::len));
    for (card, verdict) in results.into_iter().flatten() {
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
    for card in provenance.into_iter().flat_map(Map::keys) {
        acc.observed_all.insert(card.clone());
        group.observed_cases.insert(card.clone());
        let matches = matches_current_digest(provenance, card, hashes);
        acc.observed_has_current
            .entry(card.clone())
            .and_modify(|cur| *cur |= matches)
            .or_insert(matches);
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
    for (card, verdict) in results.into_iter().flatten() {
        let passed = verdict.as_str() == Some("pass");
        if matches_current_digest(provenance, card, hashes) {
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

enum RecordKind {
    Legacy,
    Observed,
    Confirmed,
}

fn ensure_group(acc: &mut ResultAccumulator, data: &Value) -> (String, String, String, String) {
    let run_date = data["run_date"].as_str().unwrap_or_default().to_owned();
    let model = data["model"].as_str().unwrap_or_default().to_owned();
    let commit = short_commit(data["skills_version"].as_str().unwrap_or_default());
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
    key
}

fn ingest_result_file(
    acc: &mut ResultAccumulator,
    path: &Path,
    hashes: &BTreeMap<String, String>,
) -> Result<()> {
    let label = path.file_name().unwrap().to_string_lossy().into_owned();
    let data = validation::strict_json(&read_text(path)?, &label)?;
    let status = data
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("legacy");
    let kind = match status {
        "legacy" => RecordKind::Legacy,
        "observed" => RecordKind::Observed,
        "confirmed" => RecordKind::Confirmed,
        _ => return Ok(()),
    };
    let key = ensure_group(acc, &data);
    let results = data["results"].as_object();
    let provenance = data.get("provenance").and_then(Value::as_object);
    match kind {
        RecordKind::Legacy => record_legacy(acc, &key, results),
        RecordKind::Observed => record_observed(acc, &key, provenance, hashes),
        RecordKind::Confirmed => record_confirmed(acc, &key, results, provenance, hashes),
    }
    Ok(())
}

fn sort_runs(groups: BTreeMap<(String, String, String, String), RunGroup>) -> Vec<RunGroup> {
    let mut runs: Vec<RunGroup> = groups.into_values().collect();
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
    runs
}

fn card_buckets(
    acc: &ResultAccumulator,
    total_cards: usize,
) -> (BTreeSet<String>, BTreeSet<String>, usize) {
    let noncurrent_only: BTreeSet<String> = acc
        .confirmed_noncurrent_all
        .difference(&acc.confirmed_current_pass)
        .filter(|card| !acc.confirmed_current_fail.contains(*card))
        .cloned()
        .collect();
    let all_confirmed: BTreeSet<String> = acc
        .confirmed_current_pass
        .iter()
        .chain(&acc.confirmed_current_fail)
        .chain(&noncurrent_only)
        .cloned()
        .collect();
    let observed_only: BTreeSet<String> = acc
        .observed_all
        .difference(&all_confirmed)
        .cloned()
        .collect();
    let covered = all_confirmed
        .union(&observed_only)
        .cloned()
        .collect::<BTreeSet<_>>();
    let never_run = total_cards.saturating_sub(covered.union(&acc.legacy_all).count());
    (noncurrent_only, observed_only, never_run)
}

fn summarize_results(acc: ResultAccumulator, total_cards: usize) -> ResultsSummary {
    let (confirmed_noncurrent_only, observed_only, never_run) = card_buckets(&acc, total_cards);
    let observed_noncurrent_only: BTreeSet<String> = observed_only
        .iter()
        .filter(|card| acc.observed_has_current.get(*card) == Some(&false))
        .cloned()
        .collect();

    ResultsSummary {
        total_cards,
        confirmed_current_pass: acc.confirmed_current_pass,
        confirmed_current_fail: acc.confirmed_current_fail,
        confirmed_noncurrent_only,
        observed_only,
        observed_noncurrent_only,
        never_run,
        legacy_records: acc.legacy_records,
        legacy_cards: acc.legacy_all.len(),
        legacy_total_verdicts: acc.legacy_total_verdicts,
        legacy_pass_verdicts: acc.legacy_pass_verdicts,
        legacy_fails: acc.legacy_fails,
        runs: sort_runs(acc.groups),
    }
}

pub(super) fn analyze_results(
    root: &Path,
    hashes: &BTreeMap<String, String>,
) -> Result<ResultsSummary> {
    let mut acc = ResultAccumulator::default();
    for path in entries(&crate::within_root(root, Path::new("validation/results"))?)? {
        if path.extension().and_then(|ext| ext.to_str()) == Some("json") {
            ingest_result_file(&mut acc, &path, hashes)?;
        }
    }
    Ok(summarize_results(acc, hashes.len()))
}

pub(super) fn run_case_count(run: &RunGroup) -> usize {
    if run.has_legacy {
        run.legacy_cards
    } else {
        run.observed_cases
            .iter()
            .chain(&run.confirmed_pass)
            .chain(&run.confirmed_fail)
            .collect::<BTreeSet<_>>()
            .len()
    }
}
