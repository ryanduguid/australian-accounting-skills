// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use crate::{
    xlsx_verify::verify_xlsx_bytes,
    zip::{read_local_payload, read_zip, write_zip},
};
use std::collections::BTreeMap;

fn zip_of(items: &[(&str, &[u8])]) -> Vec<u8> {
    let mut map = BTreeMap::new();
    for (name, bytes) in items {
        map.insert((*name).to_owned(), bytes.to_vec());
    }
    write_zip(&map).expect("write zip")
}

fn sample_zip() -> (Vec<u8>, usize, usize) {
    let bytes = zip_of(&[("a.txt", b"hello")]);
    let eocd_pos = bytes.len() - 22;
    let cd_offset = u32::from_le_bytes(
        bytes[eocd_pos + 16..eocd_pos + 20]
            .try_into()
            .expect("cd offset"),
    ) as usize;
    (bytes, cd_offset, eocd_pos)
}

#[test]
fn zip_rejects_bad_write_paths_short_archives_and_eocd_faults() {
    for bad in ["a\\b", "/abs", "a/../b", "./a"] {
        let mut map = BTreeMap::new();
        map.insert(bad.to_owned(), b"x".to_vec());
        let err = write_zip(&map).expect_err(bad);
        assert!(err.contains("invalid ZIP entry path"));
    }
    assert!(read_zip(b"short").expect_err("short").contains("too short"));
    assert!(
        read_zip(&[0u8; 32])
            .expect_err("no eocd")
            .contains("missing ZIP end-of-central-directory")
    );

    let (mut bytes, _, eocd_pos) = sample_zip();
    bytes[eocd_pos + 12..eocd_pos + 16].copy_from_slice(&999u32.to_le_bytes());
    assert!(
        read_zip(&bytes)
            .expect_err("cd past eocd")
            .contains("extends past EOCD")
    );
}

#[test]
fn zip_rejects_corrupt_central_directory_headers() {
    let (mut bad_sig, cd, _) = sample_zip();
    bad_sig[cd] ^= 0xFF;
    let err = read_zip(&bad_sig).expect_err("cd sig");
    assert!(err.contains("central directory signature"));

    let (mut bad_method, cd, _) = sample_zip();
    bad_method[cd + 10..cd + 12].copy_from_slice(&8u16.to_le_bytes());
    let err = read_zip(&bad_method).expect_err("method");
    assert!(err.contains("compression method 8"));

    let (mut bad_size, cd, _) = sample_zip();
    bad_size[cd + 24..cd + 28].copy_from_slice(&99u32.to_le_bytes());
    let err = read_zip(&bad_size).expect_err("mismatched sizes");
    assert!(err.contains("mismatched sizes"));
}

#[test]
fn zip_rejects_corrupt_central_directory_names() {
    let (mut trunc_name, cd, _) = sample_zip();
    trunc_name[cd + 28..cd + 30].copy_from_slice(&500u16.to_le_bytes());
    let err = read_zip(&trunc_name).expect_err("trunc name");
    assert!(err.contains("truncated ZIP entry name"));

    let (mut bad_utf8, cd, _) = sample_zip();
    bad_utf8[cd + 46..cd + 48].copy_from_slice(&[0xFF, 0xFE]);
    let err = read_zip(&bad_utf8).expect_err("utf8");
    assert!(err.contains("not valid UTF-8"));

    let (mut unsafe_path, cd, _) = sample_zip();
    unsafe_path[cd + 46..cd + 51].copy_from_slice(b"../a ");
    let err = read_zip(&unsafe_path).expect_err("unsafe path");
    assert!(err.contains("unsafe ZIP entry path"));
}

#[test]
fn zip_rejects_local_header_payload_and_eof_faults() {
    let (mut bad_local, _, _) = sample_zip();
    bad_local[0] ^= 0xFF;
    let err = read_zip(&bad_local).expect_err("local sig");
    assert!(err.contains("invalid local header"));

    let (mut trunc_payload, cd, _) = sample_zip();
    trunc_payload[cd + 20..cd + 24].copy_from_slice(&500u32.to_le_bytes());
    trunc_payload[cd + 24..cd + 28].copy_from_slice(&500u32.to_le_bytes());
    let err = read_zip(&trunc_payload).expect_err("trunc payload");
    assert!(err.contains("truncated payload"));

    let (mut eof32, cd, _) = sample_zip();
    let tail = (eof32.len() - 2) as u32;
    eof32[cd + 42..cd + 46].copy_from_slice(&tail.to_le_bytes());
    let err = read_zip(&eof32).expect_err("read_u32 eof");
    assert!(err.contains("unexpected end"));

    let (mut eof16, cd, _) = sample_zip();
    let tail = eof16.len() as u32;
    eof16.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
    eof16[cd + 42..cd + 46].copy_from_slice(&tail.to_le_bytes());
    let err = read_zip(&eof16).expect_err("read_u16 eof");
    assert!(err.contains("unexpected end"));
}

#[test]
fn zip_rejects_size_overflow_and_duplicate_entries() {
    let (valid, _, _) = sample_zip();
    let err = read_local_payload(&valid, "a.txt", 0, usize::MAX, 0).expect_err("size overflow");
    assert!(err.contains("size overflow"));

    let mut dup = zip_of(&[("a.txt", b"1"), ("b.txt", b"2")]);
    let pos = dup
        .windows(5)
        .rposition(|w| w == b"b.txt")
        .expect("b.txt in cd");
    dup[pos..pos + 5].copy_from_slice(b"a.txt");
    let err = read_zip(&dup).expect_err("duplicate");
    assert!(err.contains("duplicate ZIP entry"));
}

#[test]
fn verify_xlsx_rejects_missing_or_non_utf8_metadata() {
    let err = verify_xlsx_bytes(&zip_of(&[])).expect_err("no wb");
    assert!(err.contains("missing xl/workbook.xml"));

    let err =
        verify_xlsx_bytes(&zip_of(&[("xl/workbook.xml", &[0xFF, 0xFE])])).expect_err("bad wb utf8");
    assert!(err.contains("xl/workbook.xml is not UTF-8"));

    let err =
        verify_xlsx_bytes(&zip_of(&[("xl/workbook.xml", b"<workbook/>")])).expect_err("no rels");
    assert!(err.contains("missing xl/_rels/workbook.xml.rels"));

    let err = verify_xlsx_bytes(&zip_of(&[
        ("xl/workbook.xml", b"<workbook/>"),
        ("xl/_rels/workbook.xml.rels", &[0xFF, 0xFE]),
    ]))
    .expect_err("bad rels utf8");
    assert!(err.contains("xl/_rels/workbook.xml.rels is not UTF-8"));
}

#[test]
fn verify_xlsx_rejects_malformed_relationships_and_missing_sheets() {
    let wb = concat!(
        "<workbook><sheets>",
        "<sheet name=\"Miss\" r:id=\"rId9\"/>",
        "<sheet name=\"Open\">",
        "</sheets></workbook>",
    );
    let rels = concat!(
        "<Relationships>",
        "<Relationship Id=\"rIdNoTarget\"/>",
        "<Relationship Id=\"rIdOpen\">",
        "</Relationships>",
    );
    let err = verify_xlsx_bytes(&zip_of(&[
        ("xl/workbook.xml", wb.as_bytes()),
        ("xl/_rels/workbook.xml.rels", rels.as_bytes()),
    ]))
    .expect_err("no sheets");
    assert!(err.contains("declares no worksheets"));
}

#[test]
fn verify_xlsx_handles_xl_prefixed_target_missing_and_non_utf8_sheet() {
    let wb = b"<workbook><sheets><sheet name=\"Main\" r:id=\"rId1\"/></sheets></workbook>";
    let rels = concat!(
        "<Relationships>",
        "<Relationship Id=\"rId1\" Target=\"xl/worksheets/sheet1.xml\"/>",
        "</Relationships>",
    );
    let err = verify_xlsx_bytes(&zip_of(&[
        ("xl/workbook.xml", wb),
        ("xl/_rels/workbook.xml.rels", rels.as_bytes()),
    ]))
    .expect_err("missing sheet");
    assert!(err.contains("missing worksheet entry xl/worksheets/sheet1.xml"));

    let err = verify_xlsx_bytes(&zip_of(&[
        ("xl/workbook.xml", wb),
        ("xl/_rels/workbook.xml.rels", rels.as_bytes()),
        ("xl/worksheets/sheet1.xml", &[0xFF, 0xFE]),
    ]))
    .expect_err("non-utf8 sheet");
    assert!(err.contains("not valid UTF-8"));
}

#[test]
fn verify_xlsx_reports_malformed_cells_error_cells_cache_faults_and_missing_banner() {
    let wb = b"<workbook><sheets><sheet name=\"S\" r:id=\"rId1\"/></sheets></workbook>";
    let rels = concat!(
        "<Relationships>",
        "<Relationship Id=\"rId1\" Target=\"worksheets/sheet1.xml\"/>",
        "</Relationships>",
    );
    let sheet = concat!(
        "<worksheet><sheetData>",
        "<c r=\"A1\"></c>",
        "<c r=\"A2\" t=\"e\"><v>#REF!</v></c>",
        "<c r=\"B1\"><f>1+1</f></c>",
        "<c r=\"B2\"><f>1+1</f><v>NaN</v></c>",
        "<c r=\"B3\"><f>1+1</f><v>99</v></c>",
        "<c r=\"B4\"><f>A2+1</f><v>0</v></c>",
        "<c s=\"0\"><v>1</v></c>",
        "<c r=\"BADREF\"><v>1</v></c>",
        "<c r=\"C1\"><v>1</v>",
        "<c r=\"C2\"",
    );
    let report = verify_xlsx_bytes(&zip_of(&[
        ("xl/workbook.xml", wb),
        ("xl/_rels/workbook.xml.rels", rels.as_bytes()),
        ("xl/worksheets/sheet1.xml", sheet.as_bytes()),
    ]))
    .expect("verify report");

    assert!(!report.ok);
    let joined = report.errors.join("\n");
    assert!(joined.contains("missing mandatory DRAFT FOR HUMAN REVIEW banner"));
    assert!(joined.contains("missing cached value <v>"));
    assert!(joined.contains("non-finite cached value 'NaN'"));
    assert!(joined.contains("disagrees with recalculated value"));
    assert!(joined.contains("carries Excel error #REF!"));
}
