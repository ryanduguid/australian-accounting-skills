// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use accounting_skills::{
    Result, source_fetch_policy as policy,
    source_refresh::{
        self as s,
        transport::{
            HttpTransport, Response, Transport, content_type, join, upstream_last_modified,
        },
    },
};
use std::{
    collections::VecDeque,
    io::{self, Cursor},
};

const ATO_URL: &str = "https://www.ato.gov.au/coverage-fixture";

const JOIN_CASES: &[(&str, &str, &str)] = &[
    ("", "https://www.ato.gov.au/a", "https://www.ato.gov.au/a"),
    ("https://www.ato.gov.au/a", "", "https://www.ato.gov.au/a"),
    ("a/b", "c", "a/c"),
    (
        "https://www.ato.gov.au/a?old=1#f",
        "?new=2",
        "https://www.ato.gov.au/a?new=2",
    ),
    (
        "https://www.ato.gov.au/a?old=1#f",
        "#top",
        "https://www.ato.gov.au/a?old=1#top",
    ),
    (
        "https://www.ato.gov.au/a?old=1#f",
        "https:",
        "https://www.ato.gov.au/a?old=1#f",
    ),
    (
        "https://www.ato.gov.au/dir/file",
        "other?k=v",
        "https://www.ato.gov.au/dir/other?k=v",
    ),
    (
        "https://www.ato.gov.au/dir/",
        "other",
        "https://www.ato.gov.au/dir/other",
    ),
    (
        "https://www.ato.gov.au/a/b/c",
        "../d",
        "https://www.ato.gov.au/a/d",
    ),
    (
        "https://www.ato.gov.au/a",
        "../b",
        "https://www.ato.gov.au/b",
    ),
    (
        "https://www.ato.gov.au/a/b",
        "./c",
        "https://www.ato.gov.au/a/c",
    ),
    (
        "https://www.ato.gov.au/a/b/c",
        ".",
        "https://www.ato.gov.au/a/b/",
    ),
    (
        "https://www.ato.gov.au/a/b/c",
        "..",
        "https://www.ato.gov.au/a/",
    ),
];

struct ScriptedTransport {
    responses: VecDeque<Response>,
    open_error: Option<String>,
}

impl Transport for ScriptedTransport {
    fn resolve(&mut self, _url: &str) -> Result<()> {
        Ok(())
    }

    fn open(&mut self, _url: &str) -> Result<Response> {
        if let Some(message) = self.open_error.take() {
            return Err(io::Error::other(message).into());
        }
        Ok(self.responses.pop_front().expect("scripted response"))
    }
}

fn scripted_response(content_type_header: &str, body: &[u8]) -> Response {
    Response {
        status: 200,
        reason: "OK".into(),
        final_url: ATO_URL.into(),
        headers: vec![("Content-Type".into(), content_type_header.into())],
        body: Box::new(Cursor::new(body.to_vec())),
    }
}

#[test]
fn content_type_covers_unquote_continuations_and_extended_escapes() {
    assert_eq!(
        content_type(None).expect("missing content-type"),
        ("text/plain".into(), None)
    );
    for (header, expected_kind, expected_charset) in [
        ("text/html", "text/html", None),
        ("text/html; charset=<utf-8>", "text/html", Some("utf-8")),
        (
            r#"text/html; note="a;b"; charset="utf-8""#,
            "text/html",
            Some("utf-8"),
        ),
        (
            "text/html; filename*0=report; charset=utf-8",
            "text/html",
            Some("utf-8"),
        ),
        (
            "text/html; charset*abc=utf-8; charset**=latin1",
            "text/html",
            None,
        ),
        ("text/html; charset*=utf-8", "text/html", Some("utf-8")),
        (
            "text/html; charset*=utf-8''utf%ZZ-8",
            "text/html",
            Some("utf%zz-8"),
        ),
        (
            "text/html; charset*=utf-8''a\u{03b1}\u{1f600}",
            "text/html",
            Some(r"a\u03b1\u0001f600"),
        ),
    ] {
        let (kind, charset) = content_type(Some(header)).expect(header);
        assert_eq!(kind, expected_kind, "{header}");
        assert_eq!(charset.as_deref(), expected_charset, "{header}");
    }
}

#[test]
fn fetch_policy_covers_scheme_bracket_port_and_resolution_edges() {
    for invalid in [
        "www.ato.gov.au/path",
        "1http://www.ato.gov.au/",
        "https:www.ato.gov.au/path",
        "https://[::1]extra/",
        "https://[v1.fe80]/",
        "https://[v.fe80]/",
        "https://[vz.fe80]/",
        "https://[v1.]/",
        "https://[v1]/",
        "https://[fe80::1%eth0]/",
        "https://[fe80::1%]/",
        "https://[fe80::1%a%b]/",
        "https://www.ato.gov.au:abc/",
        "https://www.ato.gov.au:000/",
    ] {
        assert!(policy::checked_url(invalid).is_err(), "{invalid}");
    }
    assert!(policy::check_public_resolution("https://8.8.8.8/").is_ok());
    assert!(policy::check_public_resolution("https://127.0.0.1/").is_err());
    assert!(policy::check_public_resolution("https://[::1]/").is_err());
    assert!(policy::check_public_resolution("https://www.ato.gov.au:abc/").is_err());
}

#[test]
fn iso_day_covers_iso_offset_and_email_date_variants() {
    for (input, expected) in [
        ("2026-01-01T12:00:00", "2026-01-01"),
        ("2026-01-01T12:00:00+23:59:59", "2026-01-01"),
        ("2026-01-01T12:00:00+10:00", "2026-01-01"),
        ("2026-01-01T12:00:00+24:00", ""),
        ("2026-01-01T12.5", ""),
        ("Thu,1 Jan 2026 12:30 GMT", "2026-01-01"),
        ("1-Jan-2026 12:30 GMT", "2026-01-01"),
        ("1-Jan 12:30 GMT", ""),
        ("1 Jan 2026 12:30+1000", "2026-01-01"),
        ("1 Jan 2026 12:30-0500", "2026-01-01"),
        ("1 Jan 2026 12:30", "2026-01-01"),
        ("Jan 1 2026 12:30 GMT", "2026-01-01"),
        ("Jan 1 12:30:00 2026 GMT", "2026-01-01"),
        ("1 Jan 2026 12.30 GMT", "2026-01-01"),
    ] {
        assert_eq!(s::iso_day(input), expected, "{input}");
    }
}

#[test]
fn iso_day_rejects_malformed_email_numbers_and_clocks() {
    for invalid in [
        "1 Jan 20__26 12:30 GMT",
        "1 Jan 2026 12:30 +2400",
        "1_ Jan 2026 12:30 GMT",
        "_1 Jan 2026 12:30 GMT",
        "1 Jan 2026 :30 GMT",
        "1 Jan 2026 +:30 GMT",
        "1 Jan 2026 12 GMT",
        "1 Jan 2026 12:30:00:00 GMT",
        "1 Jan 2026 24:00 GMT",
        "1 Jan 2026 12:60 GMT",
        "1 Jan 2026 12:00:60 GMT",
    ] {
        assert_eq!(s::iso_day(invalid), "", "{invalid}");
    }
}

#[test]
fn url_defrag_and_join_cover_query_relative_and_dot_segments() {
    assert_eq!(
        s::defrag("https://www.ato.gov.au/a?x=1#section"),
        "https://www.ato.gov.au/a?x=1"
    );
    assert_eq!(s::defrag("//www.ato.gov.au/a#f"), "//www.ato.gov.au/a");
    assert_eq!(s::defrag("path/to/file#frag"), "path/to/file");
    for &(base, reference, expected) in JOIN_CASES {
        assert_eq!(join(base, reference), expected, "{base} + {reference}");
    }
}

#[test]
fn transport_covers_resolve_upstream_dates_and_fetch_policy_reject() {
    let mut http = HttpTransport::default();
    assert_eq!(
        accounting_skills::source_refresh::transport::upstream_last_modified(
            b"\"dateModified\":\"not-a-date\"",
            None,
            None,
        )
        .expect("empty date"),
        ""
    );
    assert!(http.resolve("https://8.8.8.8/").is_ok());
    assert!(http.resolve("https://127.0.0.1/").is_err());

    for (body, expected) in [
        (br#"{"dateModified":"2026-08-15"}"#.as_slice(), "2026-08-15"),
        (
            br#"<meta name="DCTERMS.modified" content="2026-08-16">"#.as_slice(),
            "2026-08-16",
        ),
        (
            br#"<meta content="2026-08-17" property="og:updated_time">"#.as_slice(),
            "2026-08-17",
        ),
    ] {
        assert_eq!(
            upstream_last_modified(body, None, None).expect("upstream date"),
            expected
        );
    }
    let rejected = s::fetch("https://example.test/unapproved", false);
    assert!(rejected.error.starts_with("Source policy:"));
}

#[test]
fn transport_fetch_with_covers_binary_interpretation_and_sleep_errors() {
    let mut binary = ScriptedTransport {
        responses: VecDeque::from([scripted_response("application/pdf", b"%PDF-1.7")]),
        open_error: None,
    };
    let pdf = s::fetch_with(&mut binary, ATO_URL, 1, 0.0, false, |_| Ok(()));
    assert!(pdf.readable());
    assert!(pdf.text.is_empty());

    let mut bad_param = ScriptedTransport {
        responses: VecDeque::from([scripted_response(
            "text/html; charset*=utf-8%00''ascii",
            b"<p>x</p>",
        )]),
        open_error: None,
    };
    let err = s::fetch_with(&mut bad_param, ATO_URL, 1, 0.0, false, |_| Ok(()));
    assert!(err.error.contains("embedded null character"));

    let mut failing = ScriptedTransport {
        responses: VecDeque::new(),
        open_error: Some("open failed".into()),
    };
    let interrupted = s::fetch_with(&mut failing, ATO_URL, 2, 1.0, false, |_| {
        Err("sleep interrupted".into())
    });
    assert_eq!(interrupted.error, "sleep interrupted");
}
