The `validation_cards` cargo-fuzz target feeds fabricated bytes to the
validation card parser and the sensitive-content scan in
`tools/accounting-skills`. It checks that the parser returns exactly the card
fields or refuses, that an accepted card's `id` matches its file name, that the
returned body is the end of the card, and that every safety pattern finishes on
arbitrary input. A panic or a failed invariant fails the run. The seed corpus
holds 5 validation cards, renamed to `fuzz-card`, and a few malformed cards.

On Linux, from the repository root, run:

```sh
rustup toolchain install nightly-2026-11-28 --profile minimal
cargo +nightly-2026-11-28 install --locked cargo-fuzz --version 0.13.2
cargo +nightly-2026-11-28 fuzz run --fuzz-dir fuzz validation_cards fuzz/corpus -- -max_total_time=60 -max_len=4096 -timeout=2 -rss_limit_mb=1024
```

CI runs the target weekly and on demand, with read-only repository access and a
20-minute timeout. `tools/accounting-skills/tests/fuzz_corpus.rs` replays the
checked-in corpus through the same checks (`check.rs`) on every supported
platform with `cargo test`. A successful run is bounded evidence, not proof
that every input is handled.
