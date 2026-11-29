# Accuracy checks

Each figure below is what a check in this repository prints for the tree it
runs on. The `verify` workflow runs both checks on every pull request and every
push to `main`, and fails on any unmatched citation, absent section, unused
exception or validation error. `tools/accounting-skills/tests/accuracy.rs`
recomputes the table and the exception list from the tree and fails when either
differs from this page, so on any commit whose `verify` run passed, the page
gives that commit's figures. The figures changed on 30 November 2026 when
`au-franking-account` and `contractor-super-tpar` added legislative citations.

<!-- accuracy table -->
| Check | Counted | Passed | Failing or listed exceptions | Reproduce |
| --- | --- | --- | --- | --- |
| Rulings and guidance cited in a skill name a record in its `sources.json` | 275 | 275 | none | `check-citations` |
| Legislative sections cited in a skill name a record in its `sources.json` | 1971 | 1971 | none | `check-citations` |
| Resolved sections appear in their Act's section list | 1971 | 1965 | 5 listed exceptions, named below; 0 absent; 1 in an Act with no list | `check-citations` |
| Validation pack: fabricated cards, skills, result records and figures cards match their schemas and the tracked inventory | 247 fabricated cards, 113 skills, 23 result records (legacy=2, prepared=0, observed=13, confirmed=8), 2 figures cards (7 lodged fields) | all | none | `validate-validation` |
<!-- end accuracy table -->

The listed exceptions, each with its reason as
`tools/accounting-skills/section-index/exceptions.txt` gives it:

<!-- listed exceptions -->
- C2004A04402 23A: repealed by the Treasury Laws Amendment (Payday Superannuation) Act 2025 (No 57, 2025) from 1 July 2026, as compilation C2026C00272's amendment history records; au-super-guarantee-charge cites it as old law for quarters before that day
- C2004A05138 26-95: repealed by the Treasury Laws Amendment (Payday Superannuation) Act 2025 (No 57, 2025), as compilation C2026C00471's amendment history records; au-super-guarantee-charge cites the repeal and item 183(2), which keeps the old law for quarters ending before 1 July 2026
- C2004A05138 960-590: proposed by Schedule 5 of the Treasury Laws Amendment (Tax Reform No. 3) Bill 2026, introduced on 14 October 2026; au-rental-property cites it as proposed. The number is the skill's and was not checked against the Bill text, which parlinfo.aph.gov.au served only behind a bot challenge on 12 November 2026
- C2006A00169 33: repealed with Divisions 1 to 5 of Part 2 by item 7 of Schedule 2 to the Anti-Money Laundering and Counter-Terrorism Financing Amendment Act 2024 (No 110, 2024) from 31 March 2026; au-aml-ctf-cdd-reliance cites it as in force on 30 March 2026, which s 8(2) of the Anti-Money Laundering and Counter-Terrorism Financing Transitional Rules 2026 applies
- C2006A00169 34: repealed with Divisions 1 to 5 of Part 2 by item 7 of Schedule 2 to the Anti-Money Laundering and Counter-Terrorism Financing Amendment Act 2024 (No 110, 2024) from 31 March 2026; au-aml-ctf-cdd-reliance cites it as in force on 30 March 2026, which s 8(3) of the Anti-Money Laundering and Counter-Terrorism Financing Transitional Rules 2026 applies
<!-- end listed exceptions -->

## Reproduce

With Rust installed, from a clone of this repository:

```bash
cd tools/accounting-skills
cargo run --locked --release -- check-citations --root ../..
cargo run --locked --release -- validate-validation --root ../..
cargo test --locked --test accuracy
```

`check-citations` prints each Act's counts and then the 2 summary lines the
first 3 rows take; `validate-validation` prints the line the last row quotes.
The test passes only when this page matches both.

## What the figures do not show

A resolved citation shows that the skill's source index names a record to open,
not that the source says what the skill claims; [How citations are
checked](EVAL.md#how-citations-are-checked) gives the method and its limits.
The validation pack checks the cards and records are well formed; whether a
model handled each card is a dated, human-confirmed record, covered in
[Current evidence and rerun](EVAL.md#current-evidence-and-rerun).
