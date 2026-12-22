// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use crate::{
    docx::{paragraph, render_docx},
    markdown::parse_markdown,
    model::{CellSpec, ExceptionItem, Section, Sheet, TextTable, Workpaper},
    pdf::{PdfBuilder, render_pdf},
    xlsx::{render_cell_xml, render_xlsx, xml_escape},
};
use std::collections::BTreeMap;

#[test]
fn model_exception_rows_generates_default_id_when_empty() {
    let wp = Workpaper {
        title: "Exceptions".to_owned(),
        exceptions: vec![ExceptionItem {
            id: String::new(),
            item: "Check invoice".to_owned(),
            status: "OPEN".to_owned(),
            evidence_needed: "Tax invoice".to_owned(),
            owner: "Reviewer".to_owned(),
        }],
        ..Default::default()
    };
    let rows = wp.exception_rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0][0], "EXC-1");
}

#[test]
fn docx_covers_paragraph_variants_headerless_table_and_clean_cover() {
    let coloured = paragraph("Coloured only", None, false, Some("1B365D"));
    assert!(coloured.contains("<w:color w:val=\"1B365D\"/>"));
    assert!(!coloured.contains("<w:b/>"));

    let bold_only = paragraph("Bold only", None, true, None);
    assert!(bold_only.contains("<w:b/>"));
    assert!(!bold_only.contains("<w:color"));

    let wp = Workpaper {
        title: "Clean Workpaper".to_owned(),
        sections: vec![Section {
            heading: "Notes".to_owned(),
            table: Some(TextTable {
                headers: Vec::new(),
                rows: vec![vec!["Row1".to_owned(), "Val1".to_owned()]],
            }),
            ..Default::default()
        }],
        ..Default::default()
    };
    let bytes = render_docx(&wp).expect("render clean docx");
    let text = String::from_utf8_lossy(&bytes);
    assert!(!text.contains("OPEN REVIEW ITEMS PRESENT"));
    assert!(!text.contains("Reviewer exception register"));
    assert!(text.contains("Row1"));
}

#[test]
fn pdf_covers_winansi_punctuation_backslash_headerless_table_and_empty_tail() {
    let wp = Workpaper {
        title: "Punct \u{2018}a\u{2019} \u{201C}b\u{201D} \u{2022} c \u{2013} d \\ \t\n\r"
            .to_owned(),
        sections: vec![Section {
            heading: "Data".to_owned(),
            table: Some(TextTable {
                headers: Vec::new(),
                rows: vec![vec!["ColA".to_owned(), "ColB".to_owned()]],
            }),
            ..Default::default()
        }],
        ..Default::default()
    };
    let bytes = render_pdf(&wp).expect("render pdf");
    let text = String::from_utf8_lossy(&bytes);
    for token in ["\\221", "\\222", "\\223", "\\224", "\\225", "\\226", "\\\\"] {
        assert!(text.contains(token), "missing {token} in PDF");
    }

    assert!(text.contains("Punct"), "missing wrapped title in PDF");
    assert!(text.contains("Data"), "missing heading in PDF");
    assert!(text.contains("ColA | ColB"), "missing wrapped row in PDF");

    let mut builder = PdfBuilder::new();
    builder
        .write_line("First page", "F1", 10.0, (0.0, 0.0, 0.0))
        .expect("write line");
    builder.ensure_space(800.0);
    let built = builder.finish("Builder Test").expect("finish pdf");
    assert!(built.starts_with(b"%PDF-1.4\n"));
    let built_text = String::from_utf8_lossy(&built);
    assert!(built_text.contains("First page"));
    assert!(built_text.contains("Page 1 of 1"));
}

#[test]
fn xlsx_covers_xml_escape_and_missing_eval_fallback() {
    assert_eq!(
        xml_escape("a&b<c>d\"e'f\t\n\r\x01"),
        "a&amp;b&lt;c&gt;d&quot;e&apos;f\t\n\r"
    );
    let empty = render_cell_xml(
        "S",
        1,
        0,
        false,
        &CellSpec::Formula {
            formula: "=1+1".to_owned(),
            format: None,
        },
        &BTreeMap::new(),
    );
    assert!(empty.is_empty());
}

#[test]
fn xlsx_covers_sheet_sanitization_duplicates_headerless_and_percent() {
    let long_name = "VeryLongWorksheetNameExceedingThirtyOneChars".to_owned();
    let wp = Workpaper {
        title: "A&B <C>".to_owned(),
        sheets: vec![
            Sheet {
                name: "Bad:Name/With?Chars*[1]\x01".to_owned(),
                headers: Vec::new(),
                rows: vec![vec![CellSpec::Formula {
                    formula: "=0.1".to_owned(),
                    format: Some("percent".to_owned()),
                }]],
            },
            Sheet {
                name: "   '''   ".to_owned(),
                headers: vec!["H".to_owned()],
                rows: vec![vec![CellSpec::Text("x\t\n\r".to_owned())]],
            },
            Sheet {
                name: "Summary".to_owned(),
                ..Default::default()
            },
            Sheet {
                name: long_name.clone(),
                ..Default::default()
            },
            Sheet {
                name: long_name,
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    let (archive, report) = render_xlsx(&wp).expect("render xlsx");
    assert!(report.ok);
    let text = String::from_utf8_lossy(&archive);
    assert!(text.contains("Summary (2)"));
    assert!(text.contains("Sheet3"));
    assert!(text.contains("s=\"4\""));
}

#[test]
fn markdown_covers_front_matter_edge_cases_sections_and_open_exceptions() {
    let md = "\
---
title: 'Single Quoted'
reviewer: Unquoted Reviewer
summary: Front summary.
extra_field: ignored
line without colon
---

Second summary paragraph.

# Ignored H1 After Title

## Analysis

Paragraph inside analysis section.

## Exceptions

- Open follow-up item without tag.
";
    let wp = parse_markdown(md);
    assert_eq!(wp.title, "Single Quoted");
    assert_eq!(wp.reviewer, "Unquoted Reviewer");
    assert_eq!(
        wp.summary,
        "Front summary. Second summary paragraph. # Ignored H1 After Title"
    );
    assert_eq!(
        wp.sections[0].paragraphs,
        ["Paragraph inside analysis section."]
    );
    assert_eq!(wp.exceptions.len(), 1);
    assert_eq!(wp.exceptions[0].status, "OPEN");
}

#[test]
fn markdown_covers_missing_and_unclosed_front_matter_h1_and_default_title() {
    let h1_and_bullet = parse_markdown("# Heading Title\n\n- Early bullet item\n");
    assert_eq!(h1_and_bullet.title, "Heading Title");
    assert_eq!(h1_and_bullet.sections[0].heading, "Notes");

    let unclosed = parse_markdown("---\ntitle: Unclosed\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n");
    assert_eq!(unclosed.title, "Workpaper draft");
    assert_eq!(unclosed.sections[0].heading, "Schedule");

    let plain = parse_markdown("Plain summary only with no sections.\n");
    assert_eq!(plain.title, "Workpaper draft");
    assert_eq!(plain.status, "DRAFT_FOR_REVIEW");
    assert!(plain.sections.is_empty());
    assert_eq!(plain.summary, "Plain summary only with no sections.");
}
