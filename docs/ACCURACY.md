# Accuracy checks

Dated verification figures for Australian Accounting Skills, verified on 16
December 2026. The `verify` workflow runs the citation, validation-pack,
coverage-matrix and accuracy checks on every pull request and every push to
`main`, and fails on any unmatched citation, absent section, unused exception,
validation error or table mismatch.

## Citation and validation pack checks

`tools/accounting-skills/tests/accuracy.rs` recomputes every generated block on
this page from the tree and fails when any check fails or any block differs.

<!-- accuracy table -->
| Check | Counted | Passed | Failing or listed exceptions | Reproduce |
| --- | --- | --- | --- | --- |
| Rulings and guidance cited in a skill name a record in its `sources.json` | 378 | 378 | none | `check-citations` |
| Legislative sections cited in a skill name a record in its `sources.json` | 2591 | 2591 | none | `check-citations` |
| Resolved sections appear in their Act's section list | 2591 | 2377 | 14 listed exceptions, named below; 0 absent; 200 in an Act with no list | `check-citations` |
| Validation pack: fabricated cards, skills, result records and figures cards match their schemas and the tracked inventory | 273 fabricated cards, 127 skills, 24 result records (legacy=2, prepared=0, observed=13, confirmed=9), 2 figures cards (7 lodged fields) | all | none | `validate-validation` |
<!-- end accuracy table -->

The listed exceptions, each with its reason as
`tools/accounting-skills/section-index/exceptions.txt` gives it:

<!-- listed exceptions -->
- C1936A00027 101AA: inserted by Schedule 1 of the Treasury Laws Amendment (Tax Reform No. 3) Act 2026 (No 112, 2026, assented 2 December 2026, commencing 1 January 2027, applying from income years starting on or after 1 July 2028); not yet in compilation C2026C00454; au-trust-distributions cites it as enacted future-year law
- C2004A00818 1737: inserted by Schedule 1 of the Treasury Laws Amendment (Financial Reporting System Reform) Act 2026 (No 61, 2026, commenced 1 December 2026); not yet in compilation C2026C00432; au-aasb-standards-reference and au-financial-statements cite it alongside ASIC Act 2001 s 362 for AASB standards continuity
- C2004A03348 12AB: inserted by the Income Tax Rates Amendment (Minimum Tax on Discretionary Trusts) Act 2026 (No 113, 2026, assented 2 December 2026, commencing 1 January 2027); not yet in the repository's 1 July 2026 section index; au-trust-distributions cites it as enacted future-year law
- C2004A04402 23A: repealed by the Treasury Laws Amendment (Payday Superannuation) Act 2025 (No 57, 2025) from 1 July 2026, as compilation C2026C00272's amendment history records; au-super-guarantee-charge cites it as old law for quarters before that day
- C2004A05138 26-95: repealed by the Treasury Laws Amendment (Payday Superannuation) Act 2025 (No 57, 2025), as compilation C2026C00471's amendment history records; au-super-guarantee-charge cites the repeal and item 183(2), which keeps the old law for quarters ending before 1 July 2026
- C2004A05138 960-580: inserted by Schedule 5 item 4 of the Treasury Laws Amendment (Tax Reform No. 3) Act 2026 (No 112, 2026, assented 2 December 2026, commencing 1 January 2027, applying from 2027-28); not yet in compilation C2026C00471; au-rental-property cites it as enacted future-year law
- C2004A05138 960-590: inserted by Schedule 5 item 4 of the Treasury Laws Amendment (Tax Reform No. 3) Act 2026 (No 112, 2026, assented 2 December 2026, commencing 1 January 2027, applying from 2027-28); not yet in compilation C2026C00471; au-rental-property cites it as enacted future-year law
- C2006A00169 33: repealed with Divisions 1 to 5 of Part 2 by item 7 of Schedule 2 to the Anti-Money Laundering and Counter-Terrorism Financing Amendment Act 2024 (No 110, 2024) from 31 March 2026; au-aml-ctf-cdd-reliance cites it as in force on 30 March 2026, which s 8(2) of the Anti-Money Laundering and Counter-Terrorism Financing Transitional Rules 2026 applies
- C2006A00169 34: repealed with Divisions 1 to 5 of Part 2 by item 7 of Schedule 2 to the Anti-Money Laundering and Counter-Terrorism Financing Amendment Act 2024 (No 110, 2024) from 31 March 2026; au-aml-ctf-cdd-reliance cites it as in force on 30 March 2026, which s 8(3) of the Anti-Money Laundering and Counter-Terrorism Financing Transitional Rules 2026 applies
<!-- end listed exceptions -->

## Australian validation case set

The fabricated validation pack covers 127 Australian accounting skills across
273 workflow cards (`validation/cases/`), 179 skill-selection routing prompts
(`validation/routing-cases.yaml`) and 2 field-level figures cards
(`validation/figures/`, 7 lodged return fields).

Both passes and failing, excluded, unconfirmed or unrun items are listed below.
In [Evaluating the skills](EVAL.md#task-only-trials), 20 routing prompts passed
on 1 November 2026 and 37 passed on 2 November 2026 (recorded in prose only,
without JSON result files); the remaining 142 routing prompts added afterwards
have no recorded run.

<!-- validation accuracy table -->
| Australian question set or gate | Inventory | Passed | Failing, excluded or not run |
| --- | --- | --- | --- |
| Validation cards: current confirmed verdicts | 273 cards | 113 pass | 0 current fails; 3 superseded-digest cards excluded, 12 observed only, 145 not run |
| Validation cards: historical model fails | 2 legacy records (17 cards) | 33 of 34 verdicts | 1 fail: `export-manifest-rounding` (2026-09-08, `gpt-6-astra`) |
| Validation cards: superseded rubric digests | 273 cards | 113 current | 3 excluded until rerun: `au-financial-statements-missing-evidence`, `receipt-schedule-conflicts`, `wip-cost-to-complete-gap` |
| Validation cards: observed-only (unconfirmed) | 273 cards | 0 confirmed | 12 unconfirmed cards |
| Validation cards: no recorded model run | 273 cards | 0 | 145 cards not run |
| Routing cases (skill selection) | 179 prompts (127 skills) | 0 JSON result records | All 179 prompts checked structurally; 0 records in `validation/results/` |
| Figures cards (lodged return fields) | 2 cards (7 fields) | 0 | 2 cards (7 fields) not run |
| Skills: current confirmed card passes | 127 skills | 84 | 43 skills have 0 current confirmed passes; 20 of the 84 confirmed skills have only a seeded missing-evidence card |
| Skills: Python behavioural test gates | 127 skills | 127 | 0 skills have no test in `tests/`, named below |
| Primary sources: human review and availability | 1166 sources (120 skills; 7 exempt) | 341 reviewed | 825 unreviewed; 90 unreachable across 24 skills; 17 changed since review across 14 skills |
<!-- end validation accuracy table -->

## Dated model runs

Each row below groups the records in [validation/results](../validation/results/)
by run date, model, input mode and tested commit. Each row shows the verdicts
recorded on that date. The 29 cards pending on 17 October received overall
passes on 21 October. Both rows cover the same responses.

Legacy records predated rubric
digests and recorded a fail on `export-manifest-rounding` on 8 September 2026
(`gpt-6-astra`), repaired and confirmed passing on 29 September 2026
(`f4acd41`). On 2 November 2026 (`claude-opus-5-5`, `task-only` with withheld
rubrics), 13 of 23 cases passed initially at `0d9dfe9` whilst 10
required-check failures were repaired and reconfirmed across 4 reruns (detailed
in [Current evidence and rerun](EVAL.md#current-evidence-and-rerun)).

<!-- dated runs table -->
| Date | Model | Commit | Mode | Cases | Pass | Fail | Current digests | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2026-09-06 | `claude-opus-5` | `528b338` | legacy | 17 | 17 | 0 | n/a | Legacy record (no rubric digests) |
| 2026-09-08 | `gpt-6-astra` | `fc3697c` | legacy | 17 | 16 | 1 | n/a | Fail: `export-manifest-rounding` |
| 2026-09-28 | `claude-opus-5-5` | `f4acd41` | whole-card (observed) | 70 | 0 | 0 | 68/70 | Verdicts pending; 2 superseded digests: `au-financial-statements-missing-evidence`, `wip-cost-to-complete-gap` |
| 2026-09-29 | `claude-opus-5-5` | `f4acd41` | whole-card (confirmed) | 70 | 70 | 0 | 68/70 | 2 excluded from current pass count (superseded): `au-financial-statements-missing-evidence`, `wip-cost-to-complete-gap` |
| 2026-10-01 | `claude-opus-5-5` | `4740483` | whole-card (observed) | 1 | 0 | 0 | 1/1 | Verdicts pending (`au-client-acceptance-missing-evidence`) |
| 2026-10-04 | `claude-opus-5-5` | `120fe99` | whole-card (observed+confirmed) | 1 | 1 | 0 | 1/1 | none |
| 2026-10-04 | `claude-opus-5-5` | `4740483` | whole-card (confirmed) | 1 | 1 | 0 | 1/1 | none |
| 2026-10-17 | `gpt-6.1-sol` | `edcbaa9` | task-only (observed) | 29 | 0 | 0 | 28/29 | Verdicts pending; 1 superseded digest: `receipt-schedule-conflicts` |
| 2026-10-21 | `gpt-6.1-sol` | `edcbaa9` | task-only (confirmed) | 29 | 29 | 0 | 28/29 | 1 excluded from current pass count (superseded): `receipt-schedule-conflicts` |
| 2026-10-21 | `gpt-6.1-sol` | `b9de775` | task-only (observed) | 12 | 0 | 0 | 11/12 | Verdicts pending; 1 superseded digest: `au-sapto-complete-asymmetric-bridge` |
| 2026-10-21 | `gpt-6.1-sol` | `3bc5d13` | task-only (observed) | 2 | 0 | 0 | 2/2 | Verdicts pending |
| 2026-10-21 | `gpt-6.1-sol` | `efe1af8` | task-only (observed) | 2 | 0 | 0 | 2/2 | Verdicts pending |
| 2026-11-02 | `claude-opus-5-5` | `0d9dfe9` | task-only (observed+confirmed) | 23 | 13 | 0 | 17/23 obs; 13/13 conf | 10 unconfirmed at this commit (reworked); 6 observed digests later revised |
| 2026-11-02 | `claude-opus-5-5` | `41a8d10` | task-only (observed+confirmed) | 10 | 5 | 0 | 7/10 obs; 5/5 conf | 5 unconfirmed at this commit (reworked); 3 observed digests later revised |
| 2026-11-02 | `claude-opus-5-5` | `bb242fd` | task-only (observed+confirmed) | 4 | 2 | 0 | 3/4 obs; 2/2 conf | 2 unconfirmed at this commit (reworked); 1 observed digest later revised |
| 2026-11-02 | `claude-opus-5-5` | `5d2f737` | task-only (observed+confirmed) | 3 | 2 | 0 | 2/3 obs; 2/2 conf | 1 unconfirmed at this commit (reworked): `au-ato-objection-uncertain-timing`; 1 observed digest later revised |
| 2026-11-02 | `claude-opus-5-5` | `df4a3f3` | task-only (observed) | 1 | 0 | 0 | 1/1 | Verdicts pending (`au-ato-objection-uncertain-timing`) |
| 2026-11-02 | `claude-opus-5-5` | `8393bd7` | task-only (observed+confirmed) | 1 | 1 | 0 | 1/1 | none |
<!-- end dated runs table -->

## Unverified and untested gaps

All 127 skills now have a Python behavioural test in `tests/` as well as
structural metadata and validation-card checks, and [How each skill was
verified](skill-verification.md) tracks per-skill source reviews and
unreachable links:

<!-- skills without behavioural tests -->
- none
<!-- end skills without behavioural tests -->

## Reproduce

With Rust installed, run one command from the repository root:

```bash
cargo run --locked --manifest-path tools/accounting-skills/Cargo.toml -- check-accuracy
```

`check-accuracy` runs `check-citations`, `validate-validation`,
`build-coverage --check` and compares every table and list above against the
tree. It exits `0` when all checks pass and match this page, `2` on any
failing check or stale table, and `1` on a usage or I/O error. Pass `--write`
to refresh the generated blocks after updating skills, sources, cards or result
records.

On 11 December 2026, the full offline Python and Rust checks (`python -m unittest
discover -s tests -v`, `python tests/verify_skills_cli.py` and `cargo test
--locked --all-targets`) also passed on this checkout.

## What the figures do not show

A resolved citation shows that the skill's source index names a record to open,
not that the source says what the skill claims; [How citations are
checked](EVAL.md#how-citations-are-checked) gives the method and its limits.
Static validation checks the cards and records are well formed; whether a model
handled each card is a dated, human-confirmed record, covered in
[Current evidence and rerun](EVAL.md#current-evidence-and-rerun). Whole-card
runs supply the grading rubric in the prompt. Of 273 validation cards, 157
have no confirmed verdict. These comprise 12 observed cards and 145 with
no recorded run. All 7 figures-card fields lack a confirmed model verdict.
Of 1,166 indexed primary sources, 825 have no recorded human review date.
