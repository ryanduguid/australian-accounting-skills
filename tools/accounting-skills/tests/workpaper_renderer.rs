// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use serde_json::{Value, json};
use std::{fs, process::Command};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_workpaper-renderer")
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Replace an equal-length byte slice inside a stored ZIP archive and fix the
/// entry's CRC-32 in both its local header and central directory record.
fn patch_stored_zip_equal_len(archive: &[u8], needle: &[u8], replacement: &[u8]) -> Vec<u8> {
    assert_eq!(needle.len(), replacement.len());
    let mut out = archive.to_vec();
    let pos = out
        .windows(needle.len())
        .position(|w| w == needle)
        .expect("needle not found in archive");
    out[pos..pos + needle.len()].copy_from_slice(replacement);

    // Find the enclosing local header (0x04034b50) before `pos`
    let local_sig = 0x0403_4b50u32.to_le_bytes();
    let local_off = (0..=pos)
        .rev()
        .find(|&i| out[i..i + 4] == local_sig)
        .expect("local header not found");
    let size = u32::from_le_bytes(out[local_off + 18..local_off + 22].try_into().unwrap()) as usize;
    let name_len =
        u16::from_le_bytes(out[local_off + 26..local_off + 28].try_into().unwrap()) as usize;
    let extra_len =
        u16::from_le_bytes(out[local_off + 28..local_off + 30].try_into().unwrap()) as usize;
    let data_start = local_off + 30 + name_len + extra_len;
    let new_crc = crc32(&out[data_start..data_start + size]).to_le_bytes();
    let old_crc = out[local_off + 14..local_off + 18].to_vec();
    out[local_off + 14..local_off + 18].copy_from_slice(&new_crc);

    // Update the matching central directory header (0x02014b50) with matching offset
    let cd_sig = 0x0201_4b50u32.to_le_bytes();
    let off_bytes = (local_off as u32).to_le_bytes();
    let mut i = data_start + size;
    while i + 46 <= out.len() {
        if out[i..i + 4] == cd_sig && out[i + 42..i + 46] == off_bytes {
            assert_eq!(&out[i + 16..i + 20], old_crc.as_slice());
            out[i + 16..i + 20].copy_from_slice(&new_crc);
            return out;
        }
        i += 1;
    }
    panic!("matching central directory record not found");
}

#[test]
fn cli_help_schema_and_bad_args() {
    let help = Command::new(bin()).arg("--help").output().unwrap();
    assert_eq!(help.status.code(), Some(0));
    assert!(
        String::from_utf8(help.stdout)
            .unwrap()
            .contains("workpaper-renderer render")
    );

    let schema = Command::new(bin()).arg("schema").output().unwrap();
    assert_eq!(schema.status.code(), Some(0));
    let parsed: Value = serde_json::from_slice(&schema.stdout).unwrap();
    assert_eq!(parsed["title"], "Australian Accounting Workpaper");

    let bad = Command::new(bin()).arg("unknown-subcmd").output().unwrap();
    assert_eq!(bad.status.code(), Some(2));

    let missing_out = Command::new(bin())
        .args(["render", "--input", "nonexistent.json"])
        .output()
        .unwrap();
    assert_eq!(missing_out.status.code(), Some(1));
    assert!(
        String::from_utf8(missing_out.stderr)
            .unwrap()
            .contains("at least one of --xlsx, --docx or --pdf")
    );
}

#[test]
fn renders_json_workpaper_to_xlsx_docx_pdf_and_verifies_formulas() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("bas.json");
    let xlsx_path = dir.path().join("bas.xlsx");
    let docx_path = dir.path().join("bas.docx");
    let pdf_path = dir.path().join("bas.pdf");
    let report_path = dir.path().join("report.json");

    let workpaper = json!({
        "title": "Q3 BAS Workpaper (Fabricated Fixture)",
        "entity_code": "ENT-001",
        "period": "2026-01-01 to 2026-03-31",
        "prepared_on": "2026-04-10",
        "reviewer": "Manager",
        "status": "DRAFT_FOR_REVIEW",
        "summary": "Quarterly GST and PAYG reconciliation prepared for human review. Contains 1 UNVERIFIED item.",
        "sections": [
            {
                "heading": "GST Control Tie-Out",
                "paragraphs": ["Collected GST less input tax credits agrees to the GST clearing movement within $0.00."],
                "bullets": ["Cash basis confirmed against prior BAS.", "Missing tax invoice flagged as UNVERIFIED."],
                "table": {
                    "headers": ["Label", "Description", "Amount"],
                    "rows": [
                        ["1A", "GST on sales", "$12,500.00"],
                        ["1B", "GST on purchases", "$4,200.00"],
                        ["Net", "1A less 1B", "$8,300.00"]
                    ]
                }
            }
        ],
        "sheets": [
            {
                "name": "BAS Schedule",
                "headers": ["Code", "Category", "Amount", "Taxable"],
                "rows": [
                    ["1A", "Sales GST", 12500.0, true],
                    ["1B", "Purchase GST", 4200.0, true],
                    ["ADJ", "Prior adjustment", -300.0, false],
                    ["NET", "Net GST", {"formula": "=C2-C3+C4", "format": "currency"}, false],
                    ["SUM", "Gross absolute", {"formula": "=SUM(C2:C3)+ABS(C4)", "format": "number"}, false],
                    ["AVG", "Mean 1A/1B", {"formula": "=ROUND(AVERAGE(C2:C3), 2)", "format": "number"}, false],
                    ["MINMAX", "Spread", {"formula": "=MAX(C2:C3)-MIN(C2:C3)", "format": "number"}, false],
                    ["CNT", "Numeric count", {"formula": "=COUNT(C2:C4)", "format": "number"}, false],
                    ["COND", "Payable flag", {"formula": "=IF(C5>0, 1, 0)", "format": "number"}, false],
                    ["SAFE", "Div guard", {"formula": "=IFERROR(C2/0, 99)", "format": "number"}, false],
                    ["SIF", "Sales only", {"formula": "=SUMIF(A2:A4, \"1A\", C2:C4)", "format": "currency"}, false],
                    ["INJ", "=SUM(C2:C4)", 0.0, false]
                ]
            },
            {
                "name": "Cross Check",
                "headers": ["Check", "Result"],
                "rows": [
                    ["Tie to BAS Schedule", {"formula": "='BAS Schedule'!C5", "format": "currency"}],
                    ["Variance", {"formula": "=B2-8000", "format": "currency"}]
                ]
            }
        ],
        "exceptions": [
            {
                "id": "EXC-1",
                "item": "Missing tax invoice for $440 supply (UNVERIFIED)",
                "status": "UNVERIFIED",
                "evidence_needed": "Supplier tax invoice showing ABN and GST",
                "owner": "Client"
            }
        ],
        "sources": [
            {
                "title": "A New Tax System (Goods and Services Tax) Act 1999",
                "reference": "s 11-5, s 29-10",
                "checked_at": "2026-04-10",
                "status": "CONFIRMED"
            }
        ]
    });
    fs::write(&input, serde_json::to_vec_pretty(&workpaper).unwrap()).unwrap();

    let output = render_cmd(
        &input,
        &[
            ("--xlsx", &xlsx_path),
            ("--docx", &docx_path),
            ("--pdf", &pdf_path),
            ("--report", &report_path),
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let report: Value = serde_json::from_slice(&fs::read(&report_path).unwrap()).unwrap();
    assert_eq!(report["ok"], true);
    assert_eq!(report["formula_count"], 10);
    assert_eq!(report["error_count"], 0);
    assert_eq!(report["open_exception_count"], 1);
    assert!(report["unverified_mentions"].as_u64().unwrap() >= 3);

    let formulas = report["formulas"].as_array().unwrap();
    let find_val = |sheet: &str, cell: &str| {
        formulas
            .iter()
            .find(|f| f["sheet"] == sheet && f["cell"] == cell)
            .unwrap()["value"]
            .as_f64()
            .unwrap()
    };
    assert!((find_val("BAS Schedule", "C5") - 8000.0).abs() < 1e-6);
    assert!((find_val("BAS Schedule", "C6") - 17000.0).abs() < 1e-6);
    assert!((find_val("BAS Schedule", "C7") - 8350.0).abs() < 1e-6);
    assert!((find_val("BAS Schedule", "C8") - 8300.0).abs() < 1e-6);
    assert!((find_val("BAS Schedule", "C9") - 3.0).abs() < 1e-6);
    assert!((find_val("BAS Schedule", "C10") - 1.0).abs() < 1e-6);
    assert!((find_val("BAS Schedule", "C11") - 99.0).abs() < 1e-6);
    assert!((find_val("BAS Schedule", "C12") - 12500.0).abs() < 1e-6);
    assert!((find_val("Cross Check", "B2") - 8000.0).abs() < 1e-6);
    assert!((find_val("Cross Check", "B3") - 0.0).abs() < 1e-6);

    let verify = verify_xlsx(&xlsx_path);
    assert_eq!(
        verify.status.code(),
        Some(0),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&verify.stdout),
        String::from_utf8_lossy(&verify.stderr)
    );
    let verify_report: Value = serde_json::from_slice(&verify.stdout).unwrap();
    assert_eq!(verify_report["ok"], true);
    assert_eq!(verify_report["formula_count"], 10);

    let xlsx_bytes = fs::read(&xlsx_path).unwrap();
    let xlsx_str = String::from_utf8_lossy(&xlsx_bytes);
    assert!(xlsx_str.contains("DRAFT FOR HUMAN REVIEW"));
    assert!(xlsx_str.contains(r#"<c r="C6" s="5"><f>SUM(C2:C3)+ABS(C4)</f>"#));
    assert!(xlsx_str.contains(r#"t="inlineStr"><is><t xml:space="preserve">=SUM(C2:C4)</t></is>"#));

    let docx_bytes = fs::read(&docx_path).unwrap();
    let docx_str = String::from_utf8_lossy(&docx_bytes);
    assert!(docx_bytes.starts_with(b"PK\x03\x04"));
    assert!(docx_str.contains("word/document.xml"));
    assert!(docx_str.contains("DRAFT FOR HUMAN REVIEW"));
    assert!(docx_str.contains("OPEN REVIEW ITEMS PRESENT"));
    assert!(docx_str.contains("Reviewer exception register"));
    assert!(docx_str.contains("Primary sources checked"));

    let pdf_bytes = fs::read(&pdf_path).unwrap();
    let pdf_str = String::from_utf8_lossy(&pdf_bytes);
    assert!(pdf_bytes.starts_with(b"%PDF-1.4\n"));
    assert!(pdf_str.contains("DRAFT FOR HUMAN REVIEW"));
    assert!(pdf_str.contains("Quarterly GST and PAYG reconciliation"));
    assert!(pdf_str.contains("Label | Description | Amount"));
    assert!(pdf_str.contains("Reviewer exception register"));
    assert!(pdf_str.contains("Primary sources checked"));
    assert!(pdf_str.contains("Page 1 of 1"));
    assert!(pdf_str.contains("%%EOF"));
}

#[test]
fn detects_div_zero_cycles_disallowed_functions_and_iferror_bypass() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("bad.json");
    let xlsx_path = dir.path().join("bad.xlsx");
    let report_path = dir.path().join("bad-report.json");

    let workpaper = json!({
        "title": "Faulty Formula Fixture",
        "sheets": [
            {
                "name": "Faults",
                "headers": ["Case", "Formula"],
                "rows": [
                    ["DivZero", {"formula": "=10/0"}],
                    ["RefFailed", {"formula": "=B2+1"}],
                    ["CycleA", {"formula": "=B5+1"}],
                    ["CycleB", {"formula": "=B4+1"}],
                    ["Webservice", {"formula": "=WEBSERVICE(\"https://example.invalid\")"}],
                    ["IfErrorDirect", {"formula": "=IFERROR(WEBSERVICE(\"https://example.invalid\"), 0)"}],
                    ["IfErrorNested", {"formula": "=IFERROR(IFERROR(WEBSERVICE(\"https://example.invalid\"), 1), 0)"}],
                    ["IfErrorIndirect", {"formula": "=IFERROR(B6, 0)"}],
                    ["ExternalRef", {"formula": "=[other.xlsx]Sheet1!A1"}],
                    ["IfErrorUnsupported", {"formula": "=IFERROR(VLOOKUP(1, 2), 0)"}],
                    ["MissingSheet", {"formula": "=Missing!A1"}]
                ]
            }
        ]
    });
    fs::write(&input, serde_json::to_vec_pretty(&workpaper).unwrap()).unwrap();

    let output = render_cmd(
        &input,
        &[("--xlsx", &xlsx_path), ("--report", &report_path)],
    );
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&fs::read(&report_path).unwrap()).unwrap();
    assert_eq!(report["ok"], false);
    assert_eq!(report["error_count"], 11);

    // I1: referencing failed cell B2 must report #DIV/0!, never a stale circular reference.
    let ref_failed = report["formulas"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["cell"] == "B3")
        .unwrap();
    assert!(ref_failed["error"].as_str().unwrap().contains("#DIV/0!"));

    // S1: verify-xlsx must also reject the workbook, including IFERROR-wrapped disallowed calls.
    let verify = verify_xlsx(&xlsx_path);
    assert_eq!(verify.status.code(), Some(1));
}

#[test]
fn verify_xlsx_rejects_nan_cached_value_with_valid_crc() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("nan.json");
    let xlsx_path = dir.path().join("nan.xlsx");
    let tampered_path = dir.path().join("nan-tampered.xlsx");

    let workpaper = json!({
        "title": "NaN Cache Fixture",
        "sheets": [
            {
                "name": "Calc",
                "headers": ["Item", "Amount"],
                "rows": [
                    ["Base", 123.0],
                    ["Total", {"formula": "=B2+0"}]
                ]
            }
        ]
    });
    fs::write(&input, serde_json::to_vec_pretty(&workpaper).unwrap()).unwrap();

    let render = render_cmd(&input, &[("--xlsx", &xlsx_path)]);
    assert_eq!(render.status.code(), Some(0));

    let original = fs::read(&xlsx_path).unwrap();
    let tampered = patch_stored_zip_equal_len(&original, b"<v>123</v>", b"<v>NaN</v>");
    fs::write(&tampered_path, tampered).unwrap();

    let verify = verify_xlsx(&tampered_path);
    assert_eq!(verify.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&verify.stdout).unwrap();
    assert_eq!(report["ok"], false);
    assert!(
        report["errors"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e.as_str().unwrap().contains("non-finite")),
        "expected non-finite error, got: {report}"
    );
}

#[test]
fn pdf_preserves_winansi_and_rejects_unrepresentable_unicode() {
    let dir = tempfile::tempdir().unwrap();

    // WinAnsi characters (€, é, ü) must be preserved with WinAnsiEncoding.
    let ok_json = dir.path().join("winansi.json");
    let ok_pdf = dir.path().join("winansi.pdf");
    fs::write(
        &ok_json,
        serde_json::to_vec(&json!({
            "title": "Café & Über Advisory — €1,250",
            "summary": "Accented text Café and euro symbol € preserved."
        }))
        .unwrap(),
    )
    .unwrap();
    let ok_out = render_cmd(&ok_json, &[("--pdf", &ok_pdf)]);
    assert_eq!(
        ok_out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&ok_out.stderr)
    );
    let pdf_str = String::from_utf8_lossy(&fs::read(&ok_pdf).unwrap()).into_owned();
    assert!(pdf_str.contains("/Encoding /WinAnsiEncoding"));
    assert!(pdf_str.contains("\\200"), "expected WinAnsi euro \\200");
    assert!(pdf_str.contains("\\351"), "expected WinAnsi e-acute \\351");

    // Characters outside WinAnsi (e.g. Māori macron ā = U+0101) must fail explicitly.
    let bad_json = dir.path().join("maori.json");
    let bad_pdf = dir.path().join("maori.pdf");
    fs::write(
        &bad_json,
        serde_json::to_vec(&json!({
            "title": "Māori Entity Workpaper"
        }))
        .unwrap(),
    )
    .unwrap();
    let bad_out = render_cmd(&bad_json, &[("--pdf", &bad_pdf)]);
    assert_eq!(bad_out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&bad_out.stderr).contains("U+0101"),
        "stderr: {}",
        String::from_utf8_lossy(&bad_out.stderr)
    );
    assert!(!bad_pdf.exists(), "must not emit corrupted PDF on error");
}

#[test]
fn parses_markdown_workpaper_and_paginates_long_pdf() {
    let dir = tempfile::tempdir().unwrap();
    let md_path = dir.path().join("note.md");
    let xlsx_path = dir.path().join("note.xlsx");
    let docx_path = dir.path().join("note.docx");
    let pdf_path = dir.path().join("note.pdf");

    let mut md = String::from(
        "---\n\
         title: \"Division 7A Workpaper\"\n\
         entity_code: \"ENT-042\"\n\
         period: \"2025-26\"\n\
         prepared_on: \"2026-08-15\"\n\
         reviewer: \"Partner\"\n\
         status: \"DRAFT_FOR_REVIEW\"\n\
         ---\n\n\
         Overview summary for review.\n\n\
         ## Loan Schedule\n\n\
         | Loan | Opening | Repayments |\n\
         | --- | --- | --- |\n\
         | SH-1 | $50,000.00 | $10,000.00 |\n\
         | SH-2 | $12,000.00 | $0.00 |\n\n\
         ## Exceptions\n\n\
         - Signed complying agreement for SH-2 is UNVERIFIED.\n\n\
         ## Detailed Notes\n\n",
    );
    for i in 1..=70 {
        md.push_str(&format!(
            "- Review note {i}: verify repayment bank trace before lodgement day.\n"
        ));
    }
    fs::write(&md_path, md).unwrap();

    let output = render_cmd(
        &md_path,
        &[
            ("--xlsx", &xlsx_path),
            ("--docx", &docx_path),
            ("--pdf", &pdf_path),
        ],
    );
    assert_eq!(output.status.code(), Some(0));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["ok"], true);
    assert_eq!(report["open_exception_count"], 1);
    assert_eq!(report["unverified_mentions"], 3);

    let pdf_str = String::from_utf8_lossy(&fs::read(&pdf_path).unwrap()).into_owned();
    assert!(pdf_str.contains("Page 2 of "), "expected multi-page PDF");

    let verify = verify_xlsx(&xlsx_path);
    assert_eq!(verify.status.code(), Some(0));
}

#[test]
fn markdown_identifiers_stay_as_typed_and_amounts_become_numbers() {
    let dir = tempfile::tempdir().unwrap();
    let md_path = dir.path().join("codes.md");
    let xlsx_path = dir.path().join("codes.xlsx");
    let identifiers = [
        "062000",
        "-012",
        "+61412345678",
        "1E5",
        "12345678901234567890",
        "1,2,3",
        "1234,567",
        "1.234,56",
        "1234567890123456",
        "--5.00",
        "$",
    ];
    let amounts = [
        ("$50,000.00", "50000"),
        ("-1,234.50", "-1234.5"),
        ("0.50", "0.5"),
        (".25", "0.25"),
        ("62000", "62000"),
        ("123456789012345", "123456789012345"),
        ("33.333333333333336", "33.333333333333336"),
        ("+400.00", "400"),
        ("+1,250", "1250"),
    ];
    let mut md = String::from("# Codes\n\n## Codes\n\n| Item |\n| --- |\n");
    for cell in identifiers
        .iter()
        .chain(amounts.iter().map(|(text, _)| text))
    {
        md.push_str(&format!("| {cell} |\n"));
    }
    fs::write(&md_path, md).unwrap();
    let output = render_cmd(&md_path, &[("--xlsx", &xlsx_path)]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let archive = String::from_utf8_lossy(&fs::read(&xlsx_path).unwrap()).into_owned();
    for text in identifiers {
        assert!(archive.contains(&format!(">{text}</t>")), "{text}");
    }
    for (text, value) in amounts {
        assert!(archive.contains(&format!("<v>{value}</v>")), "{text}");
    }
}

#[test]
fn a_long_running_balance_renders_and_an_oversized_range_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("ledger.json");
    let xlsx_path = dir.path().join("ledger.xlsx");
    let report_path = dir.path().join("ledger-report.json");
    let render = |summary: &str| {
        let ledger: Vec<Value> = std::iter::once(json!(["1", 1]))
            .chain((2..=5000).map(|n| json!([n.to_string(), {"formula": format!("=B{n}+1")}])))
            .collect();
        let workpaper = json!({"title": "Running balance", "sheets": [
            {"name": "Summary", "headers": ["Item", "Value"], "rows": [["Closing", {"formula": summary}]]},
            {"name": "Ledger", "headers": ["Line", "Balance"], "rows": ledger},
        ]});
        fs::write(&input, workpaper.to_string()).unwrap();
        render_cmd(
            &input,
            &[("--xlsx", &xlsx_path), ("--report", &report_path)],
        )
    };

    let output = render("=Ledger!B5001");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let archive = String::from_utf8_lossy(&fs::read(&xlsx_path).unwrap()).into_owned();
    assert!(archive.contains("<v>5000</v>"));

    for (range, refusal) in [
        ("A1:A1048577", "is not a worksheet range"),
        ("A1:B600000", "covers more than 1048576 cells"),
        ("A1:A18446744073709551615", "is not a worksheet range"),
    ] {
        let output = render(&format!("=SUM(Ledger!{range})"));
        assert_eq!(output.status.code(), Some(1), "{range}: {output:?}");
        let report = fs::read_to_string(&report_path).unwrap();
        assert!(report.contains(refusal), "{range}: {report:.600}");
        let archive = String::from_utf8_lossy(&fs::read(&xlsx_path).unwrap()).into_owned();
        assert!(archive.contains("<v>#REF!</v>"), "{range}");
    }

    // IFERROR must not turn the refusal into its fallback or another message.
    let output = render("=IFERROR(SUM(Ledger!A1:B600000), 0)");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let report = fs::read_to_string(&report_path).unwrap();
    assert!(report.contains("covers more than 1048576 cells"));
}

#[test]
fn verify_xlsx_rejects_corrupted_archive() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("simple.json");
    let xlsx_path = dir.path().join("simple.xlsx");
    fs::write(&input, r#"{"title":"Simple"}"#).unwrap();
    let render = render_cmd(&input, &[("--xlsx", &xlsx_path)]);
    assert_eq!(render.status.code(), Some(0));

    let mut bytes = fs::read(&xlsx_path).unwrap();
    let mid = bytes.len() / 2;
    bytes[mid] ^= 0xFF;
    let corrupt_path = dir.path().join("corrupt.xlsx");
    fs::write(&corrupt_path, bytes).unwrap();

    let verify = verify_xlsx(&corrupt_path);
    assert_eq!(verify.status.code(), Some(1));
}

fn render_cmd(
    input: &std::path::Path,
    outputs: &[(&str, &std::path::Path)],
) -> std::process::Output {
    let mut cmd = Command::new(bin());
    cmd.args(["render", "--input", input.to_str().unwrap()]);
    for (flag, path) in outputs {
        cmd.args([*flag, path.to_str().unwrap()]);
    }
    cmd.output().unwrap()
}

fn verify_xlsx(path: &std::path::Path) -> std::process::Output {
    Command::new(bin())
        .args(["verify-xlsx", "--input", path.to_str().unwrap()])
        .output()
        .unwrap()
}
