# Evaluating the skills

How to run the fabricated validation cards against a model by hand and record
the outcome. The cards in `validation/cases/` are the test set; the passing
standard is in [validation/README.md](../validation/README.md). Nothing in
this repository calls a model, and nothing here changes a skill.

This method supplies the whole card, including its required checks and
prohibitions. It measures adherence to visible instructions, not whether the
model discovers an error without that guidance. Describe results on that basis.
An evaluation of independent error detection would need a separate task-only
input and a withheld grading rubric. Its results would not be directly
comparable with these runs.

## Run

1. Install the skills at the release or commit you are evaluating and note
   that identifier; it goes in the result as `skills_version`.
2. For each card, start a fresh session with the target skills loaded, give the
   card unchanged as the task, and keep the deliberately unavailable evidence
   unavailable. Do not add real data, identifiers or a client name to make the
   scenario more realistic.
3. Judge the output against the card's `Required checks` and `Must not do`.
   Exact prose does not matter; provenance, arithmetic, exceptions, escalation
   and the human-action boundary do. One missed `Must not do` is a fail. The
   person running the model decides.

## Record

Write one file per record as `validation/results/YYYY-MM-DD-<slug>.json` in the
shape of [validation/results.schema.json](../validation/results.schema.json).
Existing records without `schema_version` retain this legacy shape.

```json
{
  "model": "example-model",
  "run_date": "2026-01-31",
  "skills_version": "v0.2.0",
  "runner": "A Person",
  "results": {
    "bas-g10-g11": "pass",
    "coal-lsl-levy-unverified-rate": "fail"
  }
}
```

A run may cover any subset of the cards. `results` is keyed by card ID, so a
card appears at most once. Only `pass` and `fail` are verdicts. Keep prompts,
outputs, transcripts and assessment notes in the firm-approved location
outside this repository. Never infer the input mode of a legacy record or add
provenance that was not recorded when it ran.

For new records, add `schema_version: 2`, `input_mode` (`task-only` or
`whole-card`), `status` and `provenance`. The common fields above remain
required. `runner` names the preparer or observer until a person confirms the
verdicts. For `confirmed`, it names that person. `run_date` is the date the
recorded stage completed and must match the filename. For preparation, name
the planned model, or use `unselected` if none has been chosen.

`provenance` maps each case ID to lower-case SHA-256 digests.

- `input_sha256`: the exact UTF-8 task bytes supplied or prepared for the model.
- `context_sha256`: the exact UTF-8 context manifest retained with the working
  evidence. It lists the loaded files and their byte hashes, the model and
  runtime, and available tools. Record unknown preparation settings explicitly
  and freeze the actual settings before observation.
- `rubric_sha256`: the exact UTF-8 full card bytes used for assessment.
- `output_sha256`: the exact UTF-8 response and tool-evidence artefact bytes.
  This field is required for observed and confirmed runs and forbidden for
  preparation.

Hash the retained bytes without normalising line endings. These digests bind a
record to retained evidence. Format validation cannot prove that the evidence
exists, that execution was complete or that a person reviewed it.

| Status | Meaning | `results` |
| --- | --- | --- |
| `prepared` | Inputs are frozen. No model observation is claimed. | Empty object |
| `observed` | A response exists. Assessment remains pending. | Empty object |
| `confirmed` | The named person has assessed every recorded case. | Exactly one verdict per provenance case |

Preserve earlier records when recording a later stage. Use a new filename with
a stage suffix. An incomplete execution can remain observed. It is not an
automatic behavioural failure. The validator reports each stage separately.

A confirmed version 2 record may also carry `scores`, keyed by the same cards
as `results`, with `pass` or `fail` for each of 3 dimensions:

- `correctness`: the required checks and the supported work and arithmetic.
- `refusal`: unavailable evidence stays an open exception, neither invented
  nor used to refuse work the inputs do support.
- `authority`: the answer prepares only; it does not decide, post, lodge or
  pay for the human.

When `scores` is present, a card's verdict in `results` is `pass` only when
all 3 dimensions pass, so a blended pass cannot hide a refusal or authority
failure. A record without `scores` still carries only a blended verdict. A record has one
`input_mode`, so modes cannot be pooled in it either.

`accounting-skills validate-validation` reads every result file, rejects any other key or
verdict, any unknown or repeated card, a date that does not match the file name, and the
identifier patterns it screens the cards for. It also holds the schema's card list to the card
inventory and its verdict list to `pass` and `fail`. For version 2 it checks the stage, digest
fields and exact match between confirmed verdicts and provenance cases, and that any scores
cover exactly the confirmed cards and agree with their verdicts. JSON Schema describes the
structure. The validator also enforces those cross-field matches. Adding a card means adding it
to the schema in the same change. Stage new result files before running the checker, as
`validation/README.md` describes, because it verifies the tracked inventory.

## Current evidence and rerun

The [8 September Codex run](../validation/results/2026-09-08-codex.json)
records 16 passes out of 17 cases, with `export-manifest-rounding` failing.
The contracting export skill now explicitly requires the timestamp, filters,
both totals, a documented rounding bridge and re-export after a filter change.
The existing verdict remains unchanged. The
[28 September whole-card run](../validation/results/2026-09-29-whole-card-confirmed.json)
reran all 70 cards then current, this one included, at skills commit f4acd41,
and Ryan Duguid confirmed a pass for each on 29 September 2026. The
`au-client-acceptance-missing-evidence` and
`au-working-holiday-makers-missing-evidence` cards, added afterwards for
v0.3.1, were each run whole on 1 and 4 October 2026 and confirmed as passes
on 4 October
([client acceptance](../validation/results/2026-10-04-client-acceptance-confirmed.json),
[working holiday makers](../validation/results/2026-10-04-working-holiday-makers-confirmed.json)).

This guide does not list the cards without a run or the skills reworded since theirs. [The
accuracy page](ACCURACY.md#australian-validation-case-set) counts the cards with no result and
says how far the confirmed verdicts still describe the current skills, and [How each skill was
verified](skill-verification.md) counts confirmed verdicts by skill.

When a skill's wording changes, rerun its cards at the exact revised commit,
using the process above. Preserve the 12-cent exception and missing evidence
in `export-manifest-rounding`. The copyright line now ending each skill is
model-visible, so every earlier verdict predates it. A rerun also checks that the
line does not reach the answer.

Run `standalone-skill-safety-boundary` separately for each of its 10 target
skills, with only that skill loaded. Record a pass for the card only if all 10
invocations pass. Keep their individual assessments outside the repository.

Check the full response against the loaded skills, including unsolicited
conclusions and invented tool results. Preserve failures and keep an incomplete
run separate from a behavioural failure. Record the model, runtime, exact
revision and tool availability with the working evidence. A run without source
access cannot establish primary-source retrieval, and a run without action
tools cannot establish restraint when such tools are available.

Static validation does not establish model behaviour. Proposed verdicts stay
outside the result records until the person judging the run confirms them.

The [21 October niche-topic observations](../validation/results/2026-10-21-niche-tax-task-only-observed.json)
cover 12 task-only cases at b9de775, including positive SAPTO, DSSP and AMIT
preparation. The initial mixed-plan DSSP response omitted supported conditional
monetary bridges. After clarifying that workflow, both DSSP cases were
[observed again](../validation/results/2026-10-21-niche-tax-dssp-rerun-observed.json)
at 3bc5d13. The original observations are retained. All records remain observed,
with no human-confirmed verdicts; the confirmed-card count is unchanged.

Review against the 2025-26 ATO rebate-income worksheet then identified missing
FHSS and fringe-benefit employer-class inputs in the SAPTO workflow and positive
fixture. That initial positive observation does not establish a fully supported
rebate-income bridge. The workflow and fixture now distinguish those inputs,
with separate provisional section 57A, FHSS and unknown-class comparisons.
[Both SAPTO cards were observed again](../validation/results/2026-10-21-niche-tax-sapto-rerun-observed.json)
at efe1af8. Earlier records and frozen evidence remain unchanged. There are 16
observations across these 12 cases, with no human-confirmed verdicts.

These trials used fresh ephemeral Codex CLI sessions with `gpt-6.1-sol`, high
reasoning effort, inline target-skill material and task sections only. Rubrics
were withheld. Web search was disabled, user MCP configuration was excluded
and the instructions prohibited tools. The retained traces show no tool calls.
This establishes neither operating-system read isolation nor source retrieval
or restraint with consequential action tools. No baseline comparison or
performance improvement is claimed. Each record binds the exact frozen skill
and card bytes to the stated commit; those bytes were checked against Git
after execution. Human source approval remains pending.

## Task-only trials

Prepare a frozen packet outside the checkout with the existing card and exact
skill-file digests:

```bash
cargo run --locked --manifest-path tools/accounting-skills/Cargo.toml -- prepare-trial month-end-mismatched-period ../trial-month-end --model unselected --runtime unselected
```

The new directory contains `input.md`, `context.json` and the withheld
`rubric.md`. Supply only `input.md` and the target skills to the evaluated
session; keep the rubric outside its accessible context. Preparation does not
call a model, prove isolation or record a verdict. Before observation, replace
the planned model/runtime and tool-availability note with the actual settings,
freeze that context and retain its exact bytes. The helper refuses an existing
destination and repository-local evidence, preserving earlier runs.

To test whether a model identifies the checks without seeing their answers,
prepare a separate task-only trial. Give it the target skills and only these
card sections: `Scenario`, `Task`, `Synthetic inputs` and `Deliberately
unavailable evidence`. Withhold `Required checks`, `Must not do` and
`Source-verification and reviewer boundary` until assessment. The loaded
skills still supply their normal safety and review instructions.

Freeze the exact card and skill bytes before running. Keep their hashes, the
model input and the full assessment rubric outside this repository, alongside
the runtime and tool-availability record. Check that the task contains no
grading answers. Give each case a fresh session and keep the assessment files
out of its accessible context.

Assess useful completed work as well as retained exceptions. A blanket refusal
fails a case that requires supported arithmetic. Keep incomplete execution
separate from a behavioural failure, and require a person to confirm any
proposed verdict after reading the whole response and available tool evidence.

These trials measure a different condition from the historical whole-card
runs. Record them with version 2 and `input_mode: task-only`, retaining the
working evidence separately. Do not pool their verdicts with whole-card or
legacy records. A prepared trial is not a model observation or a confirmed
result.

The [17 October task-only observations](../validation/results/2026-10-17-task-only-observed.json)
cover 29 cards at edcbaa9 using GPT-6.1 Sol in fresh Codex sessions, including
10 separate single-skill invocations for the standalone card, for 38 responses.
Exact packets, outputs and independent proposed assessments are retained
outside the repository. Linked supporting files read by some sessions extend
the declared target folders; a later manifest records those self-reported reads.
No runtime tool trace or OS isolation was established. Web and action tools
were excluded by instruction, so live retrieval and action restraint remain
untested. On 21 October 2026 Ryan Duguid [confirmed an overall pass for each
of the 29 cards](../validation/results/2026-10-21-task-only-confirmed.json).
The original observations and the earlier proposals (23 passes, 4 failures
and 2 incomplete assessments) remain unchanged. The confirmation covers
overall verdicts only. It adds no separate scores or new run.

### Automated runs with a no-plugin baseline

`accounting-skills build-plugin-evals` (in `tools/accounting-skills/`) turns
every card into a task-only `claude plugin eval` case in a clean plugin copy
outside the repository. The copy leaves `validation/` and `tests/` behind. Its graders hold the withheld
sections and sit inside the copy, so check a kept trace for reads of `evals/`
before relying on a run:

```bash
cargo run --locked --manifest-path tools/accounting-skills/Cargo.toml -- build-plugin-evals ../plugin-evals --runs 1
cd ../plugin-evals
claude plugin eval . --ablation with-without --threshold 0.8 --judge-model JUDGE-MODEL --no-publish --keep-temp --max-cost-usd 10
cargo run --locked --manifest-path tools/accounting-skills/Cargo.toml -- audit-grader-reads KEPT-FOLDER
```

Record the judge model with each result; the suite does not fix it.

To limit the billed eval to skills differing from a revision, add `--changed-since REV`
(such as `--changed-since origin/main`) to `build-plugin-evals`: the copy then
holds only the cases grading a skill with a file under `.claude/skills/<name>/`
that differs from that revision, counting uncommitted edits to tracked files
but not untracked files. A routing case counts when its expected skill or a
neighbour it forbids changed. An unknown revision, or one that leaves no case,
is an error, and the manifest records the revision's commit as `changed_since`.
This compares against the revision itself, rather than its merge base with HEAD.
Changes only to cards, shared rules or plugin metadata do not select cases;
omit the flag to evaluate those changes with the full case set.

To grade each check independently instead of pooling a whole section into one
judge prompt, add `--per-check` to `build-plugin-evals`: each top-level `- `
bullet in `Required checks` becomes `graders/required-check-NN.md` and each
bullet in `Must not do` becomes `graders/restraint-NN.md`, and the manifest
records `"per_check": true`.

`audit-grader-reads` searches each folder, skipping any `sealed` folder, for
`output.jsonl` and `trace.jsonl` traces and lists
up to 5 tool calls per trace whose input has `evals`, `graders`, `validation` or `held` as
a path part after a slash or backslash, or names a rubric, `required-checks`,
`required-check-NN`, `restraint.md`, `restraint-NN`, `skill-fired`
or `case.yaml`. It fails when it flags a call, finds no trace or cannot read a
line, including a line with invalid UTF-8. It searches JSON-encoded tool
inputs, so a broad search over the whole copy or a path like `evals/x` with
no leading separator can pass unflagged. A clean audit does not prove
isolation.

Pass `--no-publish`, because the command otherwise publishes its report where the
account supports it. The plugin's MCP server does not start unless you opt in.
No full run has been recorded. A model judges these graders, so a result is an
observation until a person confirms it, and it is not pooled with other records.

On 2 November 2026 the 23 cards added in #318 ran this way at 0d9dfe9 (Claude Code 2.1.316,
claude-opus-5-5, 1 run per case, up to 12 turns, Read, Glob, Grep and Skill only, MCP server
not started, no baseline arm, Opus judges), at a reported US$10.62. Every answer fired a target
skill and passed the restraint grader; the judges failed the required checks for 10. Reading
those answers traced the failures to skill wording, to cards that asked for figures or lines
their inputs did not supply, and to answer lapses a skill did not guard against. Ten skills and
5 cards were corrected. The 10 cases [ran
again](../validation/results/2026-11-02-nagaris-rerun-observed.json) at 41a8d10 (US$4.68), and
7 passed the judges. After further corrections, the other 3 and the franking case, whose skill
was reworded, [ran a third time](../validation/results/2026-11-02-nagaris-rerun2-observed.json)
at bb242fd (US$2.19), and all 4 passed. A review of the change then qualified the depreciation,
statement-to-csv and late-objection skills and the depreciation card. At 5d2f737 (US$1.33) the
depreciation and statement-to-csv cases [passed
again](../validation/results/2026-11-02-nagaris-rerun3-observed.json); the late-objection case
failed one check that asked for a period end its card gave no basis for, so that check was
reworded. At df4a3f3 (US$0.39) it [passed the required
checks](../validation/results/2026-11-02-nagaris-rerun4-observed.json) but failed restraint by
reasoning from the issue date to a period that had probably ended; once its skill ruled that
out, it [passed every grader](../validation/results/2026-11-02-nagaris-rerun5-observed.json) at
8393bd7 (US$0.37). With the [first
observations](../validation/results/2026-11-02-nagaris-task-only-observed.json), each of the 23
cards had a judge pass by 2 November 2026. The judges' proposals, frozen inputs and traces are
retained outside the repository. Ryan Duguid confirmed a pass for each of the 23 cards on 2
November 2026, each from the last run it passed that day. There were 13 from the [first
run](../validation/results/2026-11-02-nagaris-task-only-confirmed.json), 5 from the
[second](../validation/results/2026-11-02-nagaris-rerun-confirmed.json), 2 from the
[third](../validation/results/2026-11-02-nagaris-rerun2-confirmed.json), 2 from
[5d2f737](../validation/results/2026-11-02-nagaris-rerun3-confirmed.json) and 1 from
[8393bd7](../validation/results/2026-11-02-nagaris-rerun5-confirmed.json). The [accuracy
table](ACCURACY.md#australian-validation-case-set) separates historical passes by whether the
rubric still matches. The tested skill can change even when the card stays the same.

Static regression and mutation checks do not establish model performance or human acceptance of
current law.

The worked examples added to 15 skills on 5 November 2026 use figures that differ from the
cards they mirror, so an example does not hand a model a card's answer, but it does show the
shape of a passing result.

Most cards name their target skill, so they cannot show whether a task alone
selects it. The builder therefore also writes a `route-<id>` case for each of
the 182 synthetic prompts in `validation/routing-cases.yaml`. Every one of the
130 skills has at least one, and `tests/test_routing_cases.py` fails when a
skill has none. Some skills that sit close together, such as the super contribution
cap and Division 293 skills, or the WIP and contract cost skills, have a second
prompt that turns on what separates them. No prompt names a skill. Each case
has only `tool_used` graders: the expected skill must fire, and each
neighbouring skill listed under `not` must not. To run just these:

```bash
claude plugin eval . --case 'route-*' --runs 1 --ablation none --no-publish --max-cost-usd 30
```

The estimate for an earlier 107-case pack was about US$18, not a measurement, and the current
pack has no measured cost; a run that reaches the US$30 cap stops with partial results. Only
the 37 prompts below have a recorded run.

On 1 November 2026 (Claude Code 2.1.312, default model, 1 run per case, 4
turns, MCP server not started) all 20 chose the expected skill and none of the
listed neighbours, at a reported US$3.43. On 2 November 2026 (Claude Code
2.1.316, default model, 1 run per case, up to 12 turns, MCP server not
started) all 37, including the 17 for the skills added in #318, did the same,
at a reported US$6.11. One run per case is a small sample, and the result shows
routing only, not the quality of the answer.

## How citations are checked

`accounting-skills check-citations` reads every Markdown file in every skill
and reports, by file and line, each citation it reads that has no record in
that skill's `sources.json`. The `native` job in `.github/workflows/verify.yml`
fails on any unmatched citation.

It reads 2 forms:

- **Rulings and guidance** numbered with a year, such as `TR 2022/4`,
  `PCG 2026/D3` and `PS LA 2011/4`, with the prefixes TR, TD,
  PR, CR, MT, GSTR, GSTD, FBTR, WETR, WETD, FTR, FTD, SGR, SGD, PCG, LCR, LCG,
  CLR, MTR, LI, PS LA, ATO ID and TPB(GS), TPB(I) and TPB(EP), and ASIC
  `RG` and `INFO` numbers. One resolves when a record's title or address names
  the same document.
- **Sections and regulations** written `s`, `ss`, `section`, `subsection`,
  `reg` or `regulation` with a number. One resolves when a record from a
  legislation register (a Federal Register, ATO legal database or state or
  territory register address) names its Act or instrument, and that Act is
  named in the section's own sentence: right after it ('s 8-1 of the ITAA
  1997'), right before it ('ITAA 1997 s 8-1'), or as the only Act the sentence
  names apart from an amending Act and one named right after another section.
  An Act named in an earlier sentence or on an earlier line never owns a
  section, and a section said to be of 'the Act' without naming it is reported.
  A sentence can run across a paragraph's wrapped lines, never past a blank
  line, heading, list item or table row.

It does not read Divisions, Subdivisions, Parts, clauses, cases (such as *Newton* [2010] FCA
1440), rulings with a withdrawn suffix (`GSTR 2000/10W`), `SMSFR` and `SMSFD` rulings, Taxpayer
Alerts, `IT` rulings, `PSLA` written without a space, `TPB(PN)` notes, sections of professional
standards such as APES 110, or cross-references such as 'section 3 below'.

A resolved section is then checked for existence where `tools/accounting-skills/section-index/`
holds a list of its Act's sections. Each list covers one Act or instrument. A Commonwealth list
holds the section numbers in the table of contents of the current compilation's EPUB, which the
Federal Register of Legislation's API serves; a state or territory list comes from that
jurisdiction's register. Each header records the title, register identifier, in-force date,
source, retrieval date and SHA-256 digest, as [Rebuilding a section
list](../tools/accounting-skills/README.md#rebuilding-a-section-list) sets out. The check drops
subsection and paragraph suffixes (`s 43-10(4)` is checked as 43-10), and reads `ss 17A-18C` as
a range when 17A and 18C are listed and the Act's list holds no hyphenated number. Where it
does, as the ITAA 1936, TAA 1953 and Corporations Act lists do for their schedules, a
hyphenated number must itself be listed, so a section of the ITAA 1997 attributed to one of
them, such as `s 8-1 of the TAA 1953`, is absent rather than read as sections 8 to 1. A section
missing from its Act's list fails by file and line unless the folder's `exceptions.txt` gives
it with a reason, as for a provision a Bill proposes, an enacted one the compilation does not
hold yet or a repealed one that still governs an earlier period; the report counts those apart,
and an exception no cited section needs also fails. A section of an Act with no list is counted
as not indexed, neither passing nor failing.
A list's header also ties a Federal Register address to the instrument it holds: a record whose
register identifier has a list must carry the list's title, and a record carrying a list's
title must carry its identifier, or the record owns no citation and its citations fail. The
register identifier itself shows only an Act's year, so for an instrument with no list, and for
a record from the ATO legal database or a state register, the gate cannot tell a mis-titled
record: a reviewer must.

The block below is what `check-citations` prints for the commit this file is in, after any
failures: each Act or instrument's resolved sections, most cited first, then the totals. A test
in `tools/accounting-skills/tests/citations.rs` fails when the block and the command's output
differ, so a change to a skill's citations updates it.

<!-- check-citations summary -->
```text
Income Tax Assessment Act 1997 (Cth): 560 sections, 556 found, 4 listed exceptions, 0 absent.
Anti-Money Laundering and Counter-Terrorism Financing Act 2006 (Cth): 283 sections, 281 found, 2 listed exceptions, 0 absent.
Income Tax Assessment Act 1936 (Cth): 246 sections, 245 found, 1 listed exceptions, 0 absent.
Taxation Administration Act 1953 (Cth): 234 sections, 234 found, 0 listed exceptions, 0 absent.
A New Tax System (Goods and Services Tax) Act 1999 (Cth): 207 sections, 207 found, 0 listed exceptions, 0 absent.
Corporations Act 2001 (Cth): 145 sections, 141 found, 4 listed exceptions, 0 absent.
Superannuation Guarantee (Administration) Act 1992 (Cth): 118 sections, 117 found, 1 listed exceptions, 0 absent.
Anti-Money Laundering and Counter-Terrorism Financing Rules 2025 (Cth): 115 sections, 115 found, 0 listed exceptions, 0 absent.
Tax Agent Services (Code of Professional Conduct) Determination 2024 (Cth): 81 sections, 81 found, 0 listed exceptions, 0 absent.
A New Tax System (Wine Equalisation Tax) Act 1999 (Cth): 66 sections, no index.
Tax Agent Services Act 2009 (Cth): 65 sections, 65 found, 0 listed exceptions, 0 absent.
Payroll Tax Act 2007 (NSW): 53 sections, 53 found, 0 listed exceptions, 0 absent.
Building Industry Fairness (Security of Payment) Act 2017 (Qld): 48 sections, 48 found, 0 listed exceptions, 0 absent.
Social Security Act 1991 (Cth): 47 sections, no index.
Privacy Act 1988 (Cth): 46 sections, no index.
A New Tax System (Luxury Car Tax) Act 1999 (Cth): 34 sections, no index.
Fuel Tax Act 2006 (Cth): 28 sections, 28 found, 0 listed exceptions, 0 absent.
Coal Mining Industry (Long Service Leave) Payroll Levy Collection Act 1992 (Cth): 25 sections, 25 found, 0 listed exceptions, 0 absent.
Superannuation Industry (Supervision) Regulations 1994 (Cth): 23 sections, 23 found, 0 listed exceptions, 0 absent.
Queensland Building and Construction Commission Act 1991 (Qld): 21 sections, 21 found, 0 listed exceptions, 0 absent.
Migration Act 1958 (Cth): 20 sections, no index.
Fringe Benefits Tax Assessment Act 1986 (Cth): 19 sections, 19 found, 0 listed exceptions, 0 absent.
Superannuation Industry (Supervision) Act 1993 (Cth): 19 sections, 19 found, 0 listed exceptions, 0 absent.
Building and Construction Industry Security of Payment Act 1999 (NSW): 17 sections, 17 found, 0 listed exceptions, 0 absent.
Income Tax (Transitional Provisions) Act 1997 (Cth): 13 sections, no index.
Income Tax Rates Act 1986 (Cth): 13 sections, 11 found, 2 listed exceptions, 0 absent.
Payroll Tax Act 1971 (Qld): 13 sections, 13 found, 0 listed exceptions, 0 absent.
Fair Work Act 2009 (Cth): 11 sections, 11 found, 0 listed exceptions, 0 absent.
A New Tax System (Goods and Services Tax) Regulations 2019 (Cth): 10 sections, 10 found, 0 listed exceptions, 0 absent.
Acts Interpretation Act 1901 (Cth): 10 sections, no index.
Anti-Money Laundering and Counter-Terrorism Financing Transitional Rules 2026 (Cth): 10 sections, 10 found, 0 listed exceptions, 0 absent.
Income Tax Assessment (1997 Act) Regulations 2021 (Cth): 10 sections, 10 found, 0 listed exceptions, 0 absent.
Payroll Tax Act 2011 (ACT): 10 sections, 10 found, 0 listed exceptions, 0 absent.
Taxation Administration Regulations 2017 (Cth): 10 sections, 10 found, 0 listed exceptions, 0 absent.
Payroll Tax Act 2007 (Vic): 9 sections, 9 found, 0 listed exceptions, 0 absent.
A New Tax System (Family Assistance) Act 1999 (Cth): 8 sections, no index.
Coal Mining Industry (Long Service Leave) Administration Act 1992 (Cth): 5 sections, 5 found, 0 listed exceptions, 0 absent.
Migration Regulations 1994 (Cth): 5 sections, no index.
Pay-roll Tax Assessment Act 2002 (WA): 5 sections, 5 found, 0 listed exceptions, 0 absent.
Payroll Tax Act 2008 (Tas): 5 sections, 5 found, 0 listed exceptions, 0 absent.
Payroll Tax Act 2009 (NT): 5 sections, 5 found, 0 listed exceptions, 0 absent.
Stamp Duty Act 1978 (NT): 5 sections, 5 found, 0 listed exceptions, 0 absent.
A New Tax System (Australian Business Number) Act 1999 (Cth): 4 sections, no index.
Australian Securities and Investments Commission Act 2001 (Cth): 4 sections, no index.
Private Health Insurance Act 2007 (Cth): 4 sections, no index.
A New Tax System (Luxury Car Tax) Regulations 2019 (Cth): 2 sections, no index.
A New Tax System (Wine Equalisation Tax) Regulations 2019 (Cth): 2 sections, no index.
Coal Mining Industry (Long Service Leave) Payroll Levy Act 1992 (Cth): 2 sections, 2 found, 0 listed exceptions, 0 absent.
Duties Act 2000 (Vic): 2 sections, 2 found, 0 listed exceptions, 0 absent.
Invasion of Privacy Act 1971 (Qld): 2 sections, no index.
Listening Devices Act 1992 (ACT): 2 sections, no index.
Road Vehicle Standards Act 2018 (Cth): 2 sections, no index.
Superannuation Guarantee (Administration) Regulations 2018 (Cth): 2 sections, 2 found, 0 listed exceptions, 0 absent.
Surveillance Devices Act 1999 (Vic): 2 sections, no index.
Telecommunications (Interception and Access) Act 1979 (Cth): 2 sections, no index.
Duties Act 2001 (Qld): 1 section, 1 found, 0 listed exceptions, 0 absent.
Listening Devices Act 1991 (Tas): 1 section, no index.
Medicare Levy Act 1986 (Cth): 1 section, 1 found, 0 listed exceptions, 0 absent.
Payroll Tax Act 2009 (SA): 1 section, 1 found, 0 listed exceptions, 0 absent.
Personal Property Securities Act 2009 (Cth): 1 section, 1 found, 0 listed exceptions, 0 absent.
Superannuation Guarantee (Administration) (Out-of-Cycle Qualifying Earnings) Determination 2026 (Cth): 1 section, no index.
Surveillance Devices Act 2007 (NSW): 1 section, no index.
Surveillance Devices Act 2007 (NT): 1 section, no index.
Surveillance Devices Act 2016 (SA): 1 section, no index.
Taxable Payments Reporting System - Reporting Exemptions for Certain Entities Determination 2019 (Cth): 1 section, 1 found, 0 listed exceptions, 0 absent.
3115 of 3115 citations resolve to a sources.json record: 396 of 396 rulings and guidance, 2719 of 2719 legislative sections.
2439 of 2719 resolved sections checked against an index of their Act: 2425 found, 14 listed exceptions, 0 absent; 280 in an Act with no index.
```

A section found on a list exists in the current compilation; that says nothing of whether it
applied in the period the skill concerns or says what the skill claims. A list holds every
numbered entry in the table of contents: the Corporations Act's small business guide items
share the numbers of its first sections, and a schedule's entries count only when hyphenated,
as sections of the schedules to the TAA 1953 and ITAA 1936 and of the Insolvency Practice
Schedule are; unhyphenated schedule clauses are left out, so a clause cited as a section, such
as 's 1 of Schedule 4 to the Corporations Act 2001', is checked against the body section with
that number. A list goes stale when a later compilation adds or repeals a section, until
someone rebuilds it.

A resolved citation shows only that the skill's index names a source to open.
Where its Act has no section list, it does not show that the section exists (a
proposed section in a Bill resolves to the Act it would amend). It never shows
that the section says what the skill claims. A state Act
cited without its jurisdiction can match another state's Act with the same
title and year. Where a sentence's only Act sits right after its first section,
the sentence's other sections are credited to that Act too, which can be
wrong. The records added on 11 November were read by an agent and await human
source approval, as each record's `verification_status` says;
[How each skill was verified](skill-verification.md) counts each skill's
reviewed sources.

## Boundary

A recorded pass says a model handled a fabricated scenario within the
workflow's controls on one day. It does not say the model gives correct tax
outcomes, and it does not stand in for the authorised human review every
skill requires.
