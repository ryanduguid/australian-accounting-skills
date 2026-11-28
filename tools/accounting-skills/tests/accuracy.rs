// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! docs/ACCURACY.md quotes the figures `check-citations` and
//! `validate-validation` produce for this tree, so a figure cannot drift from
//! its check.
use accounting_skills::{citations, validation};
use std::{fs, path::Path};

fn block<'a>(page: &'a str, name: &str) -> Option<&'a str> {
    page.split_once(&format!("<!-- {name} -->\n"))
        .and_then(|(_, rest)| rest.split_once(&format!("<!-- end {name} -->\n")))
        .map(|(block, _)| block)
}

fn table(report: &citations::Report, validated: &str) -> String {
    let exceptions = match (
        report.sections_excepted,
        report.sections_absent,
        report.sections_not_indexed,
    ) {
        (0, 0, 0) => "none".to_string(),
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

fn unresolved(count: usize) -> String {
    match count {
        0 => "none".to_string(),
        count => format!("{count} unresolved, listed by `check-citations`"),
    }
}

fn listed_exceptions(text: &str) -> String {
    text.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| format!("- {line}\n"))
        .collect()
}

#[test]
fn accuracy_page_quotes_the_checks_of_this_commit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let report = citations::check(&root).unwrap();
    let (status, output) = validation::main(&root).unwrap();
    assert_eq!(status, 0, "{output}");
    let validated = output
        .strip_prefix("Validation pack checks passed: ")
        .and_then(|rest| rest.strip_suffix(", exact tracked inventory.\n"))
        .expect("validate-validation's success line");
    let exceptions =
        fs::read_to_string(root.join("tools/accounting-skills/section-index/exceptions.txt"))
            .unwrap();
    let page = fs::read_to_string(root.join("docs/ACCURACY.md")).unwrap();
    assert_eq!(
        block(&page, "accuracy table"),
        Some(table(&report, validated).as_str()),
        "copy the figures `check-citations` and `validate-validation` print into docs/ACCURACY.md"
    );
    assert_eq!(
        block(&page, "listed exceptions"),
        Some(listed_exceptions(&exceptions).as_str()),
        "list each entry of section-index/exceptions.txt in docs/ACCURACY.md"
    );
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
    let text = table(&report, "1 fabricated card");
    assert!(text.contains("| 3 | 2 | 1 unresolved, listed by `check-citations` |"));
    assert!(text.contains("| 4 | 4 | none |"));
    assert!(text.contains(
        "| 4 | 3 | 0 listed exceptions, named below; 1 absent; 0 in an Act with no list |"
    ));
    let clean = citations::Report::default();
    assert!(table(&clean, "").contains("| 0 | 0 | none | `check-citations` |"));
    assert_eq!(block("<!-- x -->\nbody\n", "x"), None);
    assert_eq!(listed_exceptions("# note\n\nA 1: why\n"), "- A 1: why\n");
}
