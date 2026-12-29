// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use accounting_skills::{
    source_passages as passages,
    source_refresh::{self as s, transport::content_type},
};
use serde_json::{Value, json};
use std::{ffi::OsString, fs, path::Path};

const ATO_URL: &str = "https://www.ato.gov.au/passages-coverage";

const SINGLE_BYTE_CODECS: &[&str] = &[
    "cp037",
    "cp1006",
    "cp1026",
    "cp1125",
    "cp1140",
    "cp1250",
    "cp1251",
    "cp1252",
    "cp1253",
    "cp1254",
    "cp1255",
    "cp1256",
    "cp1257",
    "cp1258",
    "cp273",
    "cp424",
    "cp437",
    "cp500",
    "cp720",
    "cp737",
    "cp775",
    "cp850",
    "cp852",
    "cp855",
    "cp856",
    "cp857",
    "cp858",
    "cp860",
    "cp861",
    "cp862",
    "cp863",
    "cp864",
    "cp865",
    "cp866",
    "cp869",
    "cp874",
    "cp875",
    "hp-roman8",
    "iso8859-10",
    "iso8859-11",
    "iso8859-13",
    "iso8859-14",
    "iso8859-15",
    "iso8859-16",
    "iso8859-2",
    "iso8859-3",
    "iso8859-4",
    "iso8859-5",
    "iso8859-6",
    "iso8859-7",
    "iso8859-8",
    "iso8859-9",
    "koi8-r",
    "koi8-t",
    "koi8-u",
    "kz1048",
    "mac-arabic",
    "mac-croatian",
    "mac-cyrillic",
    "mac-farsi",
    "mac-greek",
    "mac-iceland",
    "mac-latin2",
    "mac-roman",
    "mac-romanian",
    "mac-turkish",
    "palmos",
    "ptcp154",
    "tis-620",
];

const SUPPORTED_CODECS: &[&str] = &[
    "ascii",
    "big5",
    "big5hkscs",
    "charmap",
    "cp932",
    "cp949",
    "cp950",
    "euc-jis-2004",
    "euc-jisx0213",
    "euc-jp",
    "gb18030",
    "gb2312",
    "gbk",
    "hz",
    "iso8859-1",
    "johab",
    "shift-jis",
    "shift-jis-2004",
    "shift-jisx0213",
    "utf-16",
    "utf-16-be",
    "utf-16-le",
    "utf-32",
    "utf-32-be",
    "utf-32-le",
    "utf-8",
    "utf-8-sig",
];

const UNQUALIFIED_CODECS: &[&str] = &[
    "base64",
    "bz2",
    "euc-kr",
    "hex",
    "idna",
    "iso2022-jp",
    "iso2022-jp-1",
    "iso2022-jp-2",
    "iso2022-jp-2004",
    "iso2022-jp-3",
    "iso2022-jp-ext",
    "iso2022-kr",
    "mbcs",
    "oem",
    "punycode",
    "quopri",
    "raw-unicode-escape",
    "rot-13",
    "undefined",
    "unicode-escape",
    "utf-7",
    "uu",
    "zlib",
];

fn write_skills(root: &Path) -> std::path::PathBuf {
    let skills = root.join(".claude/skills");
    fs::create_dir_all(skills.join("example")).expect("create example skill");
    fs::write(
        skills.join("example/sources.json"),
        json!({"sources": [{"url": ATO_URL}]}).to_string(),
    )
    .expect("write example index");
    skills
}

fn snapshot_json(text: &str, available: bool) -> Value {
    json!({
        "url": ATO_URL,
        "final_url": ATO_URL,
        "available": available,
        "text_truncated": false,
        "source_digest": if available { "a".repeat(64) } else { String::new() },
        "text": text,
        "text_sha256": s::content_digest(text),
    })
}

fn cli_args(items: &[&str]) -> impl Iterator<Item = OsString> {
    items
        .iter()
        .copied()
        .map(OsString::from)
        .collect::<Vec<_>>()
        .into_iter()
}

#[test]
fn content_decode_covers_utf_boms_surrogates_tails_and_basic_codecs() {
    assert!(s::readable_text(b"hi", Some("utf-8\0")).is_err());
    let cases: &[(&[u8], &str, &str)] = &[
        (&[239, 187, 191, b'o', b'k'], "utf-8-sig", "ok"),
        (&[255, 254, b'A', 0], "utf-16", "A"),
        (&[254, 255, 0, b'A'], "utf-16", "A"),
        (&[b'A', 0], "utf-16", "A"),
        (&[255, 254, 0, 0, b'A', 0, 0, 0], "utf-32", "A"),
        (&[0, 0, 254, 255, 0, 0, 0, b'A'], "utf-32", "A"),
        (&[0x00, 0xd8, 0x00, 0x00], "utf-32-le", "\u{fffd}"),
        (&[0xd8, 0x00, 0x00], "utf-16-be", "\u{fffd}"),
        (&[b'A', 0, b'B'], "utf-16-le", "A\u{fffd}"),
        (&[b'A', 0x80], "ascii", "A\u{fffd}"),
        (&[0xe9], "iso8859-1", "\u{e9}"),
        (&[0xe9], "charmap", "\u{e9}"),
        (&[0xc0], "cp1251", "\u{410}"),
        (&[0xc0], "cp1252", "\u{c0}"),
        (&[0xc1], "cp037", "A"),
    ];
    for &(bytes, charset, expected) in cases {
        assert_eq!(
            s::readable_text(bytes, Some(charset)).expect(charset),
            expected,
            "{charset}"
        );
    }
    assert_eq!(
        s::body_digest(b"", "application/pdf", None).expect("empty binary body"),
        (String::new(), "bytes".into())
    );
}

#[test]
fn html_parser_covers_comments_cdata_special_tags_and_attributes() {
    for (html, expected) in [
        ("<xmp>a &amp; b</xmp>", "a &amp; b"),
        ("<main><span>hi</span></main>", "hi"),
        ("<plaintext><b>literal</b>", "<b>literal</b>"),
        ("a<!-->b", "ab"),
        ("a<!--->b", "ab"),
        ("a<!--unclosed", "a"),
        ("a<![CDATA[skip]]>b", "ab"),
        ("a<![CDATA[unclosed", "a"),
        ("<!DOCTYPE html><?xml version=\"1.0\"?><p>ok</p>", "ok"),
        ("a</", "a</"),
        ("a</123>b", "ab"),
        ("a < 5", "a < 5"),
        ("hi<div class=\"x\"", "hi"),
        ("hi<div title='unfinished", "hi"),
        ("hi<div///>there", "hithere"),
        ("hi<p =bad>there", "hithere"),
        ("<p class=\"intro\" data-x=\"a&amp;b\">hi</p>", "hi"),
        ("<input disabled><p>ok</p>", "ok"),
        ("<svg/>visible", "visible"),
        ("<main/>outside", "outside"),
    ] {
        assert_eq!(
            s::readable_text(html.as_bytes(), Some("utf-8")).expect("parse html"),
            expected,
            "{html}"
        );
    }
}

#[test]
fn raw_tag_end_scanner_covers_delimiters_case_and_utf8() {
    for (html, expected) in [
        (
            "<script>var x='</scripts></scriptx></script';</ScRiPt>after",
            "after",
        ),
        ("<script>x</script\t>t</script>", "t"),
        ("<script>x</script\n>n", "n"),
        ("<script>x</script\r>r", "r"),
        ("<script>x</script\x0c>f", "f"),
        ("<script>x</script >s", "s"),
        ("<script>x</script/>sl", "sl"),
        ("<script></</script>ok", "ok"),
        ("<script>éé</script>utf8", "utf8"),
        ("<script>unclosed</script", ""),
        ("<style>a{}</STYLE>body", "body"),
    ] {
        assert_eq!(
            s::readable_text(html.as_bytes(), Some("utf-8")).expect("parse html"),
            expected,
            "{html}"
        );
    }
}

#[test]
fn single_byte_codec_rules_cover_all_reachable_tables() {
    for &codec in SINGLE_BYTE_CODECS {
        let decoded = s::readable_text(b"a", Some(codec)).expect(codec);
        assert!(!decoded.is_empty(), "{codec}");
    }
}

#[test]
fn non_single_byte_codec_aliases_and_non_text_rules_are_covered() {
    for &supported in SUPPORTED_CODECS {
        assert!(
            s::readable_text(b"a", Some(supported)).is_ok(),
            "{supported}"
        );
    }
    for &unqualified in UNQUALIFIED_CODECS {
        assert!(
            s::readable_text(b"a", Some(unqualified)).is_err(),
            "{unqualified}"
        );
    }
    for non_text in ["base64", "bz2", "hex", "quopri", "rot-13", "uu", "zlib"] {
        let header = format!("text/html; charset*={non_text}''utf-8");
        assert_eq!(
            content_type(Some(&header)).expect(non_text).1.as_deref(),
            Some("utf-8")
        );
    }
}

#[test]
fn passages_indexed_url_snapshot_and_compare_error_paths() {
    let root = tempfile::tempdir().expect("tempdir");
    let skills = write_skills(root.path());
    fs::create_dir_all(skills.join("no-sources")).expect("create no-sources");
    fs::write(
        skills.join("no-sources/sources.json"),
        json!({"skill": "no-sources"}).to_string(),
    )
    .expect("write empty object index");
    assert_eq!(
        passages::indexed_url(ATO_URL, &skills).expect("indexed url"),
        ATO_URL
    );
    assert!(passages::snapshot("https://www.ato.gov.au/unindexed", &skills).is_err());

    let bad_before = json!({"url": ATO_URL, "available": true, "text": 1});
    let good_after = snapshot_json("ok", true);
    assert!(passages::compare(&bad_before, &good_after).is_err());
    assert!(passages::compare(&good_after, &bad_before).is_err());
}

#[cfg(unix)]
#[test]
fn load_snapshot_rejects_streaming_input_exceeding_one_mib() {
    let root = tempfile::tempdir().expect("tempdir");
    let skills = write_skills(root.path());
    let err = passages::load_snapshot(Path::new("/dev/zero"), &skills)
        .expect_err("stream over 1 MiB must fail");
    assert!(err.to_string().contains("1 MiB"));
}

#[test]
fn passages_cli_covers_help_and_usage_errors() {
    let cases: &[(&[&str], u8)] = &[
        (&["--help"], 0),
        (&["bogus"], 2),
        (&["compare", "--help"], 0),
        (&["compare", "--url", ATO_URL], 2),
        (&["compare", "--before"], 2),
        (&["compare", "--before", "--after"], 2),
        (&["compare", "--output", "out.json"], 2),
    ];
    for &(args, expected) in cases {
        assert_eq!(
            passages::cli(cli_args(args)).expect("cli exit code"),
            expected,
            "{args:?}"
        );
    }
}

#[test]
fn passages_cli_covers_snapshot_error_and_unavailable_compare() {
    let root = tempfile::tempdir().expect("tempdir");
    let external = tempfile::tempdir().expect("external tempdir");
    write_skills(root.path());
    let root_s = root.path().to_str().expect("utf8 root");

    let snap_out = external.path().join("snap.json");
    let snap_out_s = snap_out.to_str().expect("utf8 snap out");
    assert_eq!(
        passages::cli(cli_args(&[
            "snapshot",
            "--url",
            "https://www.ato.gov.au/unindexed",
            "--root",
            root_s,
            "--output",
            snap_out_s,
        ]))
        .expect("unindexed snapshot cli"),
        1
    );

    let unavailable = external.path().join("unavailable.json");
    fs::write(&unavailable, snapshot_json("", false).to_string()).expect("write unavailable");
    let unavailable_s = unavailable.to_str().expect("utf8 unavailable");
    let diff_out = external.path().join("diff.json");
    let diff_out_s = diff_out.to_str().expect("utf8 diff out");
    assert_eq!(
        passages::cli(cli_args(&[
            "compare",
            "--root",
            root_s,
            "--before",
            unavailable_s,
            "--after",
            unavailable_s,
            "--output",
            diff_out_s,
        ]))
        .expect("unavailable compare cli"),
        2
    );
}
