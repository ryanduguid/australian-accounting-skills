// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! The validation card invariants, shared by the `validation_cards` fuzz
//! target and the corpus replay in `tools/accounting-skills/tests/fuzz_corpus.rs`.

use accounting_skills::validation as v;

/// Panics if an input breaks an invariant; returns whether the card parsed.
pub fn check(data: &[u8]) -> bool {
    let text = String::from_utf8_lossy(data);
    // Every safety pattern must finish on arbitrary text; a pattern that
    // backtracks without bound shows up as a timeout.
    let _ = v::check_sensitive_content(&text, &[]);
    let Ok((metadata, body)) = v::parse_front_matter(&text, "fuzz-card.md") else {
        return false;
    };
    let mut fields: Vec<_> = metadata.as_object().unwrap().keys().collect();
    fields.sort();
    assert_eq!(
        fields,
        ["id", "synthetic", "target_skills"],
        "accepted front matter fields"
    );
    assert_eq!(metadata["id"], "fuzz-card", "accepted id");
    assert_eq!(metadata["synthetic"], true, "accepted synthetic");
    assert!(
        text.ends_with(&body),
        "returned a body that is not the end of the card"
    );
    true
}
