// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Offline Australian client-identifier screen for files before upload or prompt use.
//!
//! Checks each line for labelled Tax File Numbers (ATO mod-11 9-digit checksum
//! and legacy 8-digit format), labelled ABNs (ATO mod-89 checksum), labelled BSB
//! or bank account numbers, and labelled Medicare numbers (mod-10 checksum).
//! Never echoes raw digits in its output.

use crate::Result;
use crate::platform_text;
use crate::read_text;
use std::ffi::OsString;
use std::io;
use std::io::Write;
use std::path::Path;

const USAGE: &str = "usage: accounting-skills pii-check FILE";
const MAX_GAP_BYTES: usize = 20;

/// One client-identifier finding on a 1-based line, with digit count only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// 1-based line number containing the labelled identifier.
    pub line: usize,
    /// Finding classification label.
    pub kind: &'static str,
    /// Masked summary reporting length only, with zero raw digits.
    pub masked: String,
}

#[derive(Clone, Copy)]
enum LabelKind {
    Tfn,
    Abn,
    Bsb,
    Account,
    Medicare,
}

const LABELS: &[(&str, LabelKind)] = &[
    ("australian business number", LabelKind::Abn),
    ("tax file number", LabelKind::Tfn),
    ("tax file no.", LabelKind::Tfn),
    ("tax file no", LabelKind::Tfn),
    ("medicare number", LabelKind::Medicare),
    ("medicare card", LabelKind::Medicare),
    ("medicare no.", LabelKind::Medicare),
    ("medicare no", LabelKind::Medicare),
    ("medicare", LabelKind::Medicare),
    ("account number", LabelKind::Account),
    ("account no.", LabelKind::Account),
    ("account no", LabelKind::Account),
    ("bank account", LabelKind::Account),
    ("a.b.n.", LabelKind::Abn),
    ("tfns", LabelKind::Tfn),
    ("tfn", LabelKind::Tfn),
    ("abn", LabelKind::Abn),
    ("bsb", LabelKind::Bsb),
];

/// Entry point for `accounting-skills pii-check FILE`.
pub fn cli(mut args: impl Iterator<Item = OsString>) -> Result<u8> {
    let Some(file) = args.next() else {
        return Err(USAGE.into());
    };
    if args.next().is_some() {
        return Err(USAGE.into());
    }
    let text = read_text(Path::new(&file))?;
    let lines = text.lines().count();
    let findings = scan_text(&text);
    let mut stdout = io::stdout();
    if findings.is_empty() {
        stdout.write_all(
            platform_text(&format!(
                "PASS {lines} lines scanned; 0 client-identifier findings\n"
            ))
            .as_bytes(),
        )?;
        return Ok(0);
    }
    for finding in &findings {
        stdout.write_all(
            platform_text(&format!(
                "FINDING line {}: {} ({})\n",
                finding.line, finding.kind, finding.masked
            ))
            .as_bytes(),
        )?;
    }
    Ok(2)
}

/// Scans UTF-8 text line by line and returns redacted client-identifier findings.
#[must_use]
pub fn scan_text(text: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (index, line) in text.lines().enumerate() {
        scan_line(index + 1, line, &mut findings);
    }
    findings
}

fn scan_line(line_no: usize, line: &str, out: &mut Vec<Finding>) {
    let lowered = normalise_separators(line);
    let bytes = lowered.as_bytes();
    let mut pos = 0;
    while pos < bytes.len() {
        if let Some((kind, after)) = match_label(bytes, pos) {
            if let Some((finding, next_pos)) = scan_after_label(line_no, bytes, after, kind) {
                out.push(finding);
                pos = next_pos;
                continue;
            }
            pos = after;
            continue;
        }
        pos += 1;
    }
}

fn normalise_separators(line: &str) -> String {
    line.chars()
        .map(|c| match c {
            '_' | '-' | '\u{00A0}' | '\u{2010}'..='\u{2015}' => ' ',
            _ => c.to_ascii_lowercase(),
        })
        .collect()
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric()
}

fn match_label(bytes: &[u8], pos: usize) -> Option<(LabelKind, usize)> {
    if pos > 0 && is_word_byte(bytes[pos - 1]) {
        return None;
    }
    for &(label, kind) in LABELS {
        let end = pos + label.len();
        if end <= bytes.len()
            && &bytes[pos..end] == label.as_bytes()
            && (end == bytes.len() || !is_word_byte(bytes[end]))
        {
            return Some((kind, end));
        }
    }
    None
}

fn scan_after_label(
    line_no: usize,
    bytes: &[u8],
    start: usize,
    kind: LabelKind,
) -> Option<(Finding, usize)> {
    let limit = (start + MAX_GAP_BYTES).min(bytes.len());
    // Adjacent income years after a Medicare levy heading can look like a card.
    if matches!(kind, LabelKind::Medicare)
        && bytes[start..limit]
            .trim_ascii_start()
            .strip_prefix(b"levy")
            .is_some_and(|rest| rest.first().is_none_or(|&b| !is_word_byte(b)))
    {
        return None;
    }
    let mut i = start;
    while i < limit && !bytes[i].is_ascii_digit() {
        if match_label(bytes, i).is_some() {
            return None;
        }
        i += 1;
    }
    if i >= limit {
        return None;
    }
    let (finding_kind, len, end) = labelled_number(bytes, i, kind)?;
    Some((
        Finding {
            line: line_no,
            kind: finding_kind,
            masked: format!("{len} digits"),
        },
        end,
    ))
}

/// Keep the longest match ending at a group boundary. A following date or amount
/// must not hide it, and a longer unbroken number must not match a prefix.
fn labelled_number(
    bytes: &[u8],
    mut i: usize,
    kind: LabelKind,
) -> Option<(&'static str, usize, usize)> {
    let mut digits = [0; 11]; // ABNs and Medicare cards have at most 11 digits.
    let mut found = None;
    for len in 1..=digits.len() {
        digits[len - 1] = bytes[i] - b'0';
        i += 1;
        if bytes.get(i).is_some_and(u8::is_ascii_digit) {
            continue;
        }
        if let Some(label) = classify(kind, &digits[..len]) {
            found = Some((label, len, i));
        }
        if bytes.get(i) != Some(&b' ') || !bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
            break;
        }
        i += 1;
    }
    found
}

fn classify(kind: LabelKind, digits: &[u8]) -> Option<&'static str> {
    match kind {
        LabelKind::Tfn if digits.len() == 9 => Some(if valid_tfn(digits) {
            "labelled-tfn-valid"
        } else {
            "labelled-tfn-invalid"
        }),
        LabelKind::Tfn if digits.len() == 8 => Some("labelled-tfn-8digit"),
        LabelKind::Abn if digits.len() == 11 => Some(if valid_abn(digits) {
            "labelled-abn-valid"
        } else {
            "labelled-abn-invalid"
        }),
        LabelKind::Bsb if digits.len() == 6 => Some("labelled-bsb"),
        LabelKind::Account if (6..=10).contains(&digits.len()) => Some("labelled-bank-account"),
        LabelKind::Medicare if matches!(digits.len(), 10 | 11) => Some(if valid_medicare(digits) {
            "labelled-medicare-valid"
        } else {
            "labelled-medicare-invalid"
        }),
        _ => None,
    }
}

/// Validates a 9-digit Australian Tax File Number using the ATO mod-11 weights.
#[must_use]
pub fn valid_tfn(digits: &[u8]) -> bool {
    if digits.len() != 9 || digits.iter().any(|&d| d > 9) || digits.iter().all(|&d| d == 0) {
        return false;
    }
    let weights = [1, 4, 3, 7, 5, 8, 6, 9, 10];
    weighted_sum(digits, &weights).is_multiple_of(11)
}

/// Validates an 11-digit Australian Business Number using the ATO mod-89 algorithm.
#[must_use]
pub fn valid_abn(digits: &[u8]) -> bool {
    if digits.len() != 11 || digits[0] == 0 || digits.iter().any(|&d| d > 9) {
        return false;
    }
    let weights = [10, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19];
    let mut sum = u32::from(digits[0] - 1) * weights[0];
    for (&d, &w) in digits[1..].iter().zip(&weights[1..]) {
        sum += u32::from(d) * w;
    }
    sum.is_multiple_of(89)
}

/// Validates a 10- or 11-digit Australian Medicare card number using mod-10 check digit 9.
#[must_use]
pub fn valid_medicare(digits: &[u8]) -> bool {
    if !matches!(digits.len(), 10 | 11)
        || !(2..=6).contains(&digits[0])
        || digits.iter().any(|&d| d > 9)
    {
        return false;
    }
    let weights = [1, 3, 7, 9, 1, 3, 7, 9];
    weighted_sum(&digits[..8], &weights) % 10 == u32::from(digits[8])
}

fn weighted_sum(digits: &[u8], weights: &[u32]) -> u32 {
    digits
        .iter()
        .zip(weights)
        .map(|(&d, &w)| u32::from(d) * w)
        .sum()
}
