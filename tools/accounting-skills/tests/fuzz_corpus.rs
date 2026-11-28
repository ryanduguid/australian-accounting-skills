// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Replays the checked-in fuzz corpus on every platform, where coverage-guided
//! fuzzing runs only on Linux.

#[path = "../../../fuzz/check.rs"]
mod check;

use std::{fs, path::Path};

#[test]
fn fuzz_corpus_keeps_the_card_invariants() {
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fuzz/corpus");
    let (mut seeds, mut accepted) = (0, 0);
    for entry in fs::read_dir(corpus).unwrap() {
        seeds += 1;
        accepted += usize::from(check::check(&fs::read(entry.unwrap().path()).unwrap()));
    }
    assert!(
        seeds > accepted && accepted >= 5,
        "{accepted} of {seeds} seeds parsed"
    );
}
