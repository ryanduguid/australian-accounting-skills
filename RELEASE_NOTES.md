# v0.20.0

Updates Australian accounting workflows for December 2026 legislative, regulatory
and AASB changes, aligns companion tool links with `MonthEndgame` and the native
`xero-aged-receivables` binary, and tightens the workpaper renderer, PII scanner
and hook runtime (#713 to #726, #698).

## Corrections since v0.19.0

- `au-ato-objection` separates the Administrative Review Tribunal review
  deadlines for a refused extension of time and an objection decision (#719).
- `au-super-contribution-caps` uses the last published GIC quarter in the
  transfer balance calculator guidance (#718).
- `au-financial-statements`, `au-business-acquisition-review`,
  `au-asic-company-changes`, `au-aml-ctf-*`, `au-individual-return`,
  `au-sole-trader` and AASB references update December 2026 Corporations Act
  s 45A/s 292(2) SME thresholds, FRCGW rules, ASIC shutdown relief, AML/CTF
  dates, `LCR 2026/D5` completion timing and `TR 2026/D2` comment status
  (#717, #721, #723).
- Validation cases and worked-example tests align the entity-register absence
  and Division 19 taxable sale adjustment examples (#724, #725).

## Tooling and documentation

- `workpaper-renderer` tightens formula error, date and shape checks;
  `accounting-skills` tightens PII identifier boundary checks, reuses committed
  object IDs when building the plugin directory edition and speeds up
  `last-changed` and raw HTML tag scanning (#714, #715, #716, #698).
- `hooks/critical_rules.py` pre-screens prompt phrases before compiling regexes
  (#720).
- Companion repository references use `ryanduguid/MonthEndgame` and the native
  `xero-aged-receivables` binary (#713, #722), and the README leads with scope,
  limits and grouped badges (#726).

# v0.19.0

If you use the Claude Code marketplace plugin with its accounting server,
[install the native `aus-accounting-mcp` 1.0.1 executable](https://github.com/ryanduguid/australian-accounting-skills/blob/v0.19.0/docs/installation.md#claude-code-plugin)
on `PATH`. Run `aus-accounting-mcp --version` to check it. The plugin now
calls that executable directly. It links `australian-tax-calculators` 2.3.7
and needs no Python or `uvx` (#693, #697).

The directory edition includes 130 skills and 10 commands without a local
MCP server. Its README indexes 987 source addresses. Each skill keeps the
source names and references it needs for human review (#710).

## Corrections since v0.18.0

- The FBT workflow now asks whether the employer has elected the operating
  cost method or is considering that election. It previously treated a valid
  log book as the test. The workflow also explains when the records support
  a reduction for business use (#711).
- The final pay workflow now cites separate Fair Work Ombudsman pages for
  final pay and notice of termination. Other skills update links to sources
  that moved (#711).
- In the `au-foreign-income` example, the supplied Medicare levy changes
  from 390.80 to 311.90. The offset limit and offset change from 2,198.80
  to 2,119.90. The amount above the limit changes from 1,201.20 to 1,280.10
  (#709).
- The capital gains workflow now points to the apportionment determination.
  The Centrelink, final pay, transfer duty and fuel tax credit workflows
  correct their eligibility and timing checks (#702, #708, #709).
- The Xero GST review distinguishes report tax types from individual tax
  codes. The Stripe and marketplace examples show how to avoid counting
  reserves or settlement components twice (#709).

## Verification

Of the 284 fictional validation cases, 113 have a confirmed pass against
the current checks. Three need a rerun, 12 have unconfirmed observations
and 156 have no recorded run. See the [validation results](https://github.com/ryanduguid/australian-accounting-skills/blob/v0.19.0/docs/ACCURACY.md).

# v0.18.0

The release includes 130 skills, 284 fabricated validation cards and 182
routing prompts. The 2 figures cards still cover 7 lodged return fields.

## Tax worksheets

- The skills use `australian-tax-calculators` 2.3.6, and the Claude Code
  plugin starts `aus-accounting-mcp` 0.17.2. On x86-64 Windows and Linux the
  plugin installs a 2.3 release of the calculators with the server.
- Land tax, foreign surcharge and Victorian property tax steps cover 2027.
  First home owner grant steps cover contracts to 30 June 2027.
- The general interest charge and shortfall interest charge rates cover
  January to March 2027.
- The contribution caps guide shows how to enter the July 2026 relief.
- The not-for-profit workflow marks a charity's current position as not
  assessed when the register copy is more than 31 days old, and sends the
  reviewer to the public register.

## Other changes

- `au-mit-amit-trustee` covers the change to managed investment trust fund
  payments from the 2027-28 income year.
- Word, Excel and PDF workpapers share the same colours, headings and review
  notice.

## Verification

Of the 284 cards, 113 have a confirmed pass against the current checks.
Three need a rerun because their checks changed, 12 have unconfirmed
observations and 156 have no recorded run. See the [validation results](https://github.com/ryanduguid/australian-accounting-skills/blob/v0.18.0/docs/ACCURACY.md).

The plugin's server command was run on Windows with the 2.3.6 calculators. It
listed 29 tools and returned 100.00 GST on 1,100.00.

# v0.17.0

The release includes 130 skills, 284 fabricated validation cards and 182
routing prompts. The 2 figures cards still cover 7 lodged return fields.

## Workflow changes

- The AI governance workflow now asks finance teams to record which duties
  apply to each activity and the grounds for each decision.
- The month-end workflow checks that entities use the same cut-off. It keeps
  consolidated totals provisional until the team resolves outstanding
  intercompany differences.
- Three new validation cards cover intercompany elimination, GST error
  correction and unclaimed credits, and the timing of super contributions.
  None of the 3 has a recorded run yet.

## Verification

Of the 284 cards, 113 have a confirmed pass against the current checks.
Three need a rerun because their checks changed, 12 have unconfirmed
observations and 156 have no recorded run. See the [validation results](https://github.com/ryanduguid/australian-accounting-skills/blob/v0.17.0/docs/ACCURACY.md).

The Rust coverage report now includes the whole crate. Regression tests
cover document rendering, source handling, trace order and file access
errors. The Claude Code plugin keeps its published `aus-accounting-mcp`
0.15.0 pin and uses `australian-tax-calculators` 2.1.1 for tax worksheets.

# v0.16.0

Inventory remains at 130 skills, whilst fabricated validation cards grow from
276 to 281 alongside 182 routing prompts and 2 figures cards covering 7 lodged
return fields. The Claude Code plugin keeps the `aus-accounting-mcp` 0.15.0
release pin and pairs with `australian-tax-calculators` 2.1.1.

## Highlights

- **Offline Rust PII pre-flight scanner and skill tightenings:** adds
  `accounting-skills pii-check <file>` (ATO mod-11 TFN, legacy 8-digit TFN,
  ATO mod-89 ABN, BSB, bank account and mod-10 Medicare detection with zero
  raw-digit output) wired into `au-ai-governance-tpb-privacy`, tightens daily
  versus summary reconciliation in `au-wfh-deductions` and duplicate/Xero
  field-preview confirmation in `statement-to-csv`, and refreshes `llms.txt`
  (#659).
- **FBT workflow, evaluation graders and 5 new FBT validation cards:** adds
  per-check plugin eval graders and 5 fictional FBT validation cards covering
  car operating-cost records, commercial parking stations, RFBA tracing and
  s 136(1) exclusions (#648, #649, #650, #651, #658).
- **Practice workflow and source-currency updates:** adds dated family-group
  role mapping (#657), disclosure-authority checks before email triage and
  client letters (#656), evidence-backed checks for earlier advice, CGT
  options and service recharges (#655), final contractor super guidance with
  retired source-link updates (#654) and clearer skill-description token notes
  (#652).
- **Secrets scanning and CI coverage controls:** moves secrets scanning to
  `betterleaks` 2.0.3 (`release-policy` `v0.16.0`), adds runtime-planted
  4-rule Australian client-identifier and allowlist verification in `verify.yml`
  alongside `pii_check.rs` Codecov reporting, and pins SonarCloud
  `import-coverage` (#645, #646, #647, #660).

# v0.15.0

Inventory grows from 127 to 130 skills, with 276 fabricated validation cards
(up from 273), 182 routing prompts (up from 179) and 2 figures cards covering
7 lodged return fields. The Claude Code plugin keeps the `aus-accounting-mcp`
0.15.0 release pin and pairs with `australian-tax-calculators` 2.1.1.

## Highlights

- **Centrelink entitlements, Federal Budget impact and visa-worker employment:**
  adds 3 Apache-2.0 skills, `au-centrelink-entitlements`,
  `au-federal-budget-impact` and `au-visa-worker-employment`, with validation
  cards, routing prompts and source manifests, bringing the inventory to 130
  skills (#642).
- **CPI, WPI, AWOTE and AASB inflation guidance:** embeds primary-source ABS
  indexation (CPI, WPI, AWOTE), ITAA 1997 Subdivision 960-M indexation factors,
  excise and fuel tax credit biannual CPI indexation and AASB inflation
  considerations across affected skills (#641).
- **Rust verification tooling and workflow pins:** ports `verify_skills_cli`
  into the `accounting-skills` Rust crate with path-containment enforcement and
  unit tests (#643), and pins reusable `release-policy` workflows to `v0.15.1`
  (#640).

# v0.14.0

Inventory grows from 125 to 127 skills, with 273 fabricated validation cards
(up from 271), 179 routing prompts (up from 177) and 2 figures cards covering
7 lodged return fields. The Claude Code plugin keeps the `aus-accounting-mcp`
0.15.0 release pin and pairs with `australian-tax-calculators` 2.1.1.

## Highlights

- **Luxury car tax and wine equalisation tax:** adds 2 Apache-2.0 skills,
  `au-luxury-car-tax` and `au-wine-equalisation-tax`, with validation cards,
  routing prompts and behavioural tests in `tests/test_luxury_car_tax_and_wet.py`,
  bringing the inventory to 127 skills (#629).
- **Enacted December 2026 legislation:** updates 11 existing skills for newly
  enacted Acts (#629):
  - `au-super-contribution-caps` records Schedule 6 to the *Treasury Laws
    Amendment (Tax Reform No. 3) Act 2026* (`C2026A00112`, Royal Assent 2
    December 2026), inserting Subdivision 291-B (`s 291-25`) into the IT(TP)A
    1997 for 2026-27 Payday Super July 2026 transitional relief.
  - `au-trust-distributions` and `au-rental-property` move Schedules 1 to 5 of
    the *Treasury Laws Amendment (Tax Reform No. 3) Act 2026* (`C2026A00112`)
    and the *Income Tax Rates Amendment (Minimum Tax on Discretionary Trusts)
    Act 2026* (`C2026A00113`) from Bills to enacted Acts, whilst
    `au-restructure-rollovers` moves from the 2026-27 Budget announcement to
    enacted law and `au-managed-fund-amit` and `au-mit-amit-trustee` record
    enacted Schedule 4 (including AMIT safeguards `s 276-455(3)` and
    `s 104-107D(2)`), keeping assent, commencement and application dates
    distinct.
  - `au-aml-ctf-cdd-reliance` and `au-aml-ctf-client-coverage` move to
    compilation 64 (`C2026C00520`), incorporating Schedule 3 of the *Anti-Money
    Laundering and Counter-Terrorism Financing Amendment Act 2026*
    (`C2026A00106`).
  - `au-medicare-review` records the enacted *Private Health Insurance
    Amendment (Modernising the Private Health Insurance Rebate) Act 2026*
    (`C2026A00116`, commencing 1 April 2027).
  - `au-financial-statements` and `au-aasb-standards-reference` record the
    *Treasury Laws Amendment (Financial Reporting System Reform) Act 2026*
    (`C2026A00061`) Schedule 1 Parts 1 and 3 commencing 1 December 2026
    (External Reporting Australia, with Part 43 savings continuing existing
    AASB standards).
- **Xero exports and BAS guidance:** `xero-exports` checks tracking category
  totals against option sums without counting `Total` as an option, records AU
  demo payroll export headers observed on 17 December 2026, reconciles Payroll
  Activity Details to Summary, distinguishes empty from failed reports and
  never fills a blank `Paid Date` from `Super Payment Date`, with regression
  tests in `tests/test_skill_safety_controls.py` (#637).
  `au-xero-gst-bas-review` and its `sources.json` restore the ATO guide link
  for completing a BAS for GST (#636).
- **Validation confirmation recount:** restores the 21 October 2026 human
  confirmation record for 29 task-only validation cards
  (`validation/results/2026-10-21-task-only-confirmed.json`), distinguishing
  116 confirmed verdicts (84 skills) from the 113 that match current grading
  criteria (#633).
- **Security, coverage and maintenance:** adds the `deps.rs` dependency badge
  for `tools/accounting-skills` to `README.md` (#630), bumps `fancy-regex`
  (0.21.0), `jiff` (1.1.1) and `ureq` (3.6.0) (#631), checks Rust advisories
  for `tools/accounting-skills` and `fuzz` in CI (#632), patches CodeQL and
  refreshes the pinned validation, lint, coverage, test and Cargo lockfile
  dependencies (#634), limits automated pull request review triggers (#635) and
  adds measured SonarCloud coverage verification from existing CI coverage
  reports (#638).

At this release, `docs/ACCURACY.md`, which CI recomputes from the tree, records
2,969 of 2,969 citations resolved (378 of 378 rulings and guidance, 2,591 of
2,591 legislative sections; 2,377 found in their Act index, 14 listed
exceptions, 0 absent, 200 in an Act with no index) and 273 validation cards
across 127 skills (24 result records: 9 confirmed, 13 observed, 2 legacy),
179 routing prompts and 2 figures cards (7 lodged fields).

# v0.13.0

Inventory remains at 125 skills, 271 fabricated validation cards, 177 routing
prompts and 2 figures cards covering 7 lodged return fields. The Claude Code
plugin now starts `aus-accounting-mcp` 0.15.0, and the 50 skills that name the
calculators pair with `australian-tax-calculators` 2.1.1.

## Highlights

- **Calculators 2.1.1 and MCP 0.15.0:** pins the Claude Code plugin's MCP server
  to the `aus-accounting-mcp` 0.15.0 release commit and moves the 50 calculator
  workflows and their `sources.json` records to `australian-tax-calculators`
  2.1.1. `au-ato-penalties-interest` now works failure to lodge penalties
  through Schedule 1 section 286-80 of the Taxation Administration Act 1953,
  `au-payroll-tax-states` sets out the Northern Territory threshold order, and
  the first home super saver cut-off matches the released executable
  (31 March 2027). Earlier checks keep their original dates and versions (#621).
- **Workpaper tracing and client rules:** `workpaper-tie-out` labels each
  figure as traced, supplied in the user's message or not in the sources, and
  excludes the last 2 from supported totals. `au-client-rules-profile` keeps
  the approved profile in the firm's own folder, outside any installation, and
  rechecks it after each update (#618).
- **Clearing accounts:** `au-clearing-account-tieout` keeps an account under
  review when it ties but a reconciling item lacks an evidence reference, or
  when it uses a rounding entry (#622).
- **Worked examples and installation:** the BAS walkthrough reconciles
  purchases and withholding (#624), and the installation guide records the
  clean installs and upgrades tested on v0.12.0 (#619).
- **Checks and maintenance:** tests check the calculator download command in
  every skill that names the calculators (#620), validation checks that
  marketplace entries point to the published skill folders (#623), the tooling
  checks non-Unicode source paths and raises the Rust coverage floor to 89%
  (#625), a manual mutation-score workflow publishes the verified score (#626),
  and `serde_json` moves to 1.0.157 (#627).

At this release, `docs/ACCURACY.md`, which CI recomputes from the tree, records
2,794 of 2,794 citations resolved (378 of 378 rulings and guidance, 2,416 of
2,416 legislative sections; 2,338 found in their Act index, 5 listed
exceptions, 0 absent, 73 in an Act with no index) and 271 validation cards
across 125 skills (23 result records: 8 confirmed, 13 observed, 2 legacy),
177 routing prompts and 2 figures cards (7 lodged fields).

## Corrections since v0.12.0

Recorded 14 December 2026. The passages below were wrong in v0.12.0 when it was
published and are corrected in v0.13.0 (#621).

- `au-ato-penalties-interest` took the penalty unit value at the date of the
  infringement and chose the multiplier by withholder size or significant
  global entity status in the month the document was due. It now
  uses the penalty unit value at the start of each 28-day period, adds the
  amounts before applying one multiplier, and tests withholding status, GST
  turnover, assessable income and significant global entity status for the
  relevant period.
- `au-payroll-tax-states` applied its general order to the Northern Territory:
  apportion the threshold by the share of wages, then apply any phase-out to
  total Australian wages. For the NT it now prorates the annual threshold for eligible days, reduces it by half
  the excess Australian wages with a floor of zero, and only then applies the
  NT share of wages.

# v0.12.0

Inventory remains at 125 skills, 271 fabricated validation cards, 177 routing
prompts and 2 figures cards covering 7 lodged return fields, whilst Python
behavioural test coverage reaches 125 of 125 skills.

## Highlights

- **Workbook formula-risk checks, AASB 102 inventory tie-out and Payday Super
  pathways:** adds workbook formula-risk checks across
  `reconciliation-break-trace`, `au-clearing-account-tieout`,
  `workpaper-tie-out` and `financial-modelling` (flagging `*IF`/`*IFS`
  identifier coercion on numeric-text codes such as BSBs, ABNs and `'090'`
  account codes, omitted 4th-argument `VLOOKUP` approximate-match defaults,
  sheet-scoped defined-name shadowing and provisional What-If Data Table
  formula-referenced axis hazards whilst preserving `financial-modelling`'s
  restricted formula vocabulary); documents managed Excel custom-skills
  OneDrive workflows, grounded calculation provenance, untrusted workbook
  `rules` sheets and deterministic AI reconciliation verification across
  identity, currency, period, entity, account, amount, uniqueness and
  completeness beyond net-zero totals in `reconciliation-break-trace` and
  `docs/bas-walkthrough.md`; adds AASB 102 periodic inventory tie-out guidance
  in `year-end-workpapers` (specific identification under para 23, FIFO and
  periodic vs perpetual weighted average under para 25, LIFO prohibition, full
  roll-forward adjustments and separate NRV impairment testing); and expands
  `au-super-guarantee-charge` and its `sources.json` with Payday Super pathways
  and penalties (7-business-day standard, 20-business-day first and recommenced
  contributions, out-of-cycle `F2026L00784`, exceptional-circumstances
  determinations, overlapping-deadline alignment, defined-benefit exclusions,
  `SBSCH` closure, the 5-layer authority hierarchy, SGAA `s 18D`, `s 19A`,
  `s 19B`, `s 20A`/`s 20C`, TAA Part IIA GIC and `ss 59A-59E` late payment
  penalties) (#609).
- **Complete Python behavioural test coverage and workpaper figure provenance:**
  adds deterministic Python behavioural tests in
  `tests/test_remaining_skill_workflows.py` covering the remaining 10 skills
  (`au-award-underpayment-review`, `au-dssp`, `au-gst-registration-review`,
  `au-private-ruling-application`, `au-property-development-income`,
  `au-restructure-rollovers`, `au-transfer-pricing`, `au-travel-expenses`,
  `au-trust-deed-review` and `contracting-exports`), bringing Python behavioural
  test coverage to 125 of 125 skills; adds a figure-receipt provenance rule to
  `workpaper-tie-out` requiring every material figure carried into a workpaper,
  tie-out matrix or summary to cite an explicit source receipt (source document
  or register with row, line, cell or export timestamp, or deterministic CLI
  command and SHA-256 hash) whilst refusing unsourced or AI-estimated figures;
  and updates `coverage.json`, `docs/ACCURACY.md` and
  `tests/test_coverage_matrix.py` (#610).
- **SGAA `s 18D` late-contribution allocation clarification:** clarifies in
  `au-super-guarantee-charge` (workflow step 3 and the Payday Super charge
  components table) that eligible late contributions are applied in receipt
  order to the earliest eligible QE day (payday) with an unpaid shortfall first,
  carrying any unused balance to successive eligible QE days without
  double-counting, with regression coverage in
  `tests/test_payday_super_guidance.py` (#617).
- **Dependency and workflow maintenance:** bumps `coverage` to `7.18.0` (#611),
  `taiki-e/install-action` to `2.90.12` (#612), `sha2` to `0.11.3` in
  `tools/accounting-skills` (#613) and `jiff` to `1.1.0` in
  `tools/accounting-skills` (#614) and `fuzz` (#615).

At this release, `accounting-skills check-citations` resolved 2,793 of 2,793
citations (378 of 378 rulings and guidance, 2,415 of 2,415 legislative
sections; 2,337 found in their Act index, 5 listed exceptions, 0 absent, 73 in
an Act with no index). `accounting-skills validate-validation` checked 271
validation cards across 125 skills (23 result records: 8 confirmed, 13
observed, 2 legacy), 177 routing prompts and 2 figures cards (7 lodged fields).

# v0.11.0

Inventory grows to 125 skills, 271 fabricated validation cards, 177 routing
prompts and 2 figures cards covering 7 lodged return fields.

## Highlights

- **Close-control clearing, inter-entity and practice register skills:** adds
  `au-clearing-account-tieout` (`close-control clearing-tieout` across 5
  Australian clearing accounts in exact integer cents, BAS W2 vs STP YTD PAYGW
  boundary and super clearing-house vs fund-receipt separation) (#600),
  `au-inter-entity-loan-reconciliation` (`close-control inter-entity-tieout`
  multi-account tie-outs, 6 drift causes, cross-entity privacy, APP 8 STOP gates
  and the *Bendel* `[2026] HCA 18` UPE gate before `div7a-compliance` tooling)
  (#606) and TFN-free `au-practice-register-reconciliation` (`close-control
  entity-register` ABN mod-89, ACN mod-10 and GST/BAS status checks across
  practice systems, separate from ABR/ATO/ASIC clearance) (#607).
- **AI governance, TPB privacy and ATO 25 November 2026 Draft AI Guidance:**
  adds `au-ai-governance-tpb-privacy` across 4 separated authority levels
  (*Privacy Act 1988* APP 1.7 to 1.9 commencing 10 December 2026 and s 6E(1A)
  Tranche 2 AML/CTF carve-in, *Privacy (Tax File Number) Rule 2015*, `TPB(GS)
  55/2026` and APES 110/320, plus a 12-point vendor due-diligence checklist) and
  upgrades `au-client-meeting-note`, `au-client-acceptance` and
  `au-tax-agent-obligations` (#601); updates `au-ai-governance-tpb-privacy` with
  the ATO's 25 November 2026 AI guidance labelled strictly as **Draft /
  Commissioner's preliminary view** with public consultation closing **15
  January 2027** (not operative final rulings): Draft Fact Sheet
  `AFS/using-ai-in-tax-affairs/00001`, Draft `MT 2008/1DC` and Draft `MT
  2008/2DC` (#605).
- **Xero MCP safety guardrails:** adds `au-xero-mcp-safety-guardrails` enforcing
  pre-connection `TPB(GS) 55/2026`, *Privacy Act 1988* and TFN STOP gates,
  OAuth scope vs MCP tool separation, programmatic read-only allowlists,
  `tenants[0]` cross-entity leak blocks, draft-only review and OAuth token
  revocation recovery (#605).
- **Wave 18 engagement and professional clearance workflows:** adds
  `au-family-group-engagement` (7 legal-client, instructing-authority, role,
  fee-payer, AML/CTF designated-service and cross-entity confidentiality
  boundaries under APES 305 and Code Determination s 45) and
  `au-professional-clearance` (APES 110 Section 320, `AUST 320.2.1`, `R320.6`
  alternative enquiries, client-owned records vs working papers and
  *Corporations Act 2001* s 286 lien limits), plus `au-client-acceptance`
  cross-references (#602).
- **ATO correspondence triage, year-end records and BAS alignment:** upgrades
  `au-ato-correspondence-triage` with a `TPB(GS) 55/2026` pre-read STOP gate,
  Division 269 DPN 21-calendar-day clock and 3 lockdown regimes, `s 353-10`
  notices and Part IVC objection vs business-day routing (#604), and aligns
  `year-end-workpapers` (prior-year records checklist) and `bas-preparation`
  (`HOLD_UNRECONCILED_BANK` gate and post-BAS Division 19 and 21 adjustments vs
  prior-period error rules) (#603).

At this release, `accounting-skills check-citations` resolved 2,763 of 2,763
citations (377 of 377 rulings and guidance, 2,386 of 2,386 legislative
sections; 2,308 found in their Act index, 5 listed exceptions, 0 absent, 73 in
an Act with no index). `accounting-skills validate-validation` checked 271
validation cards across 125 skills (23 result records: 8 confirmed, 13
observed, 2 legacy), 177 routing prompts and 2 figures cards (7 lodged fields).

# v0.10.0

Inventory grows to 118 skills, 252 fabricated validation cards, 170 routing
prompts and 2 figures cards covering 7 lodged return fields.

## Highlights

- **New Xero close, rules and final-pay skills and prompt library:** adds
  `au-xero-health-check`, `au-client-rules-profile`, `au-xero-gst-bas-review`,
  `au-final-pay-lsl-review` and `au-stripe-payout-reconciliation`, together with
  the safety-tagged [Australian accounting prompt library](docs/prompt-library.md)
  (#592).
- **Practice standards and tool boundaries:** integrates 10 vendor-neutral
  Australian accounting-agent operating standards across
  [Practice standards](docs/practice-standards.md), shared rules,
  [firm context](templates/firm-CLAUDE.md.example),
  [Related command-line tools](docs/integrations.md) and close/reconciliation
  skills (#593).
- **MCP server and calculator repin:** updates the Claude Code plugin to
  `aus-accounting-mcp` `0.14.2` (`f3006a1`) and repins all 50
  calculator-routed skills to `australian-tax-calculators` `2.0.0` (`9746ff4`),
  documenting the `luxury-car-tax` refund `supplied_in` requirement in
  `bas-preparation`, `payroll-tax` reconciliation (`other_refunds`) in NSW,
  Vic, SA, Tas, ACT and NT and 8-jurisdiction `payroll-tax-group` support in
  `au-payroll-tax-states`, `psi-test` `client` grouping in `au-psi-review` and the expanded
  `resident-tax` range (2019-20 to 2027-28) in `au-individual-return`.
- **Workflows, artwork and simplifications:** applies Puritanical audit
  simplifications (#591), replaces ivory with platinum artwork (#578, #579),
  wires `release-policy` `check-llms` into CI (#588) and starts single-skill
  uploads from the release skills bundle (#585).

At this release, `accounting-skills check-citations` resolved 2,246 of 2,246
citations (275 of 275 rulings and guidance, 1,971 of 1,971 legislative
sections; 1,965 found in their Act index, 5 listed exceptions, 0 absent, 1 in
an Act with no index). `accounting-skills validate-validation` checked 252
validation cards across 118 skills (23 result records: 8 confirmed, 13
observed, 2 legacy), 170 routing prompts and 2 figures cards (7 lodged fields).

# v0.9.0

The not-for-profit workflow now uses `charity-check` for the client's own ABN
and `dgr-check` for the proposed gift recipient. The workflow directs the
reviewer to confirm the charity registration on the public ACNC register.

The [Australian accuracy table](docs/ACCURACY.md) records which checks ran,
their results and which cases still await confirmation. The new
`accounting-skills check-accuracy` command verifies the table against its
source records.

This release contains 113 skills, 247 fabricated validation cards, 165
routing prompts and 2 figures cards covering 7 lodged return fields.

# v0.8.2

Patch release on top of `v0.8.1`: the inventory grows to 113 skills,
247 validation cards, 164 routing cases and 2 figures cards (7 lodged fields).

## Highlights

- **New skill:** `au-aml-ctf-risk-assessment` prepares a practice ML/TF risk
  assessment (#558).
- **Calculator routing:** skills repinned to `australian-tax-calculators`
  1.4.0, with individual, super, business and state tax skills routed to its
  commands (#531, #532, #534, #535) and company, franking, partnership and
  trust skills routed to further calculator commands (#541).
- **Skill content:** BAS due dates that fall on a non-business day move by
  s 388-52 and the ATO's holiday rule, with the range of the ATO's holiday
  tables stated (#550, #555); GST-free and input-taxed purchases at G10 or G11
  and cash-basis timing of GST-free sales (#536); the AASB 16 lease page and
  s 26H governing body oversight for AML/CTF designated services (#537); the
  actual franking balance, deferred R&D and out-of-cycle Payday Super evidence
  carried into the company tax and franking workpapers (#564, #568); TD 2026/D1
  expected completion updated to December 2026 (#530).
- **MCP server pin:** the Claude Code plugin now starts `aus-accounting-mcp`
  0.13.0 (`704cbd9`) (#531), and `accounting-skills serve-mcp` gains a
  `search_sources` tool (#552).
- **Tooling and CI:** the `critical_rules` hook ported to `accounting-skills`
  (#533); the Python validation-pack validator retired in favour of
  `accounting-skills validate-validation` (#543, #551); a reproducible accuracy
  table for the citation and validation checks (#549); `codecov/patch` fails
  below 100% (#542); secret-scan and configuration fixes (#553, #556, #557);
  README installation order and calculator count corrected (#548, #563).

At this release, `accounting-skills check-citations` resolved 2,246 of 2,246
citations (275 of 275 rulings and guidance, 1,971 of 1,971 legislative
sections; 1,965 found in their Act index, 5 listed exceptions, 0 absent, 1 in
an Act with no index). `accounting-skills validate-validation` checked 247
validation cards across 113 skills (23 result records: 8 confirmed, 13
observed, 2 legacy) and 2 figures cards.

# v0.8.1

Patch release on top of `v0.8.0`: the inventory remains 112 skills,
246 validation cards, 130 routing cases and 2 figures cards (7 lodged fields).

## Highlights

- **Documentation, notices and ASIC Connect fix:** withdrew the comparable-tool
  comparison note, anonymised comparable-tool prose across
  `docs/skill-catalogue.md`, `RELEASE_NOTES.md`, `NOTICE` and the 112 per-skill
  `NOTICE` copies whilst leaving evaluation records and open-source provenance intact,
  and replaced en-dashes with ASCII hyphens in `.claude/skills/tax-invoice-review/SKILL.md`
  to match the ASIC Connect business-name holder labels (#528).
- **CI, plugin metadata and documentation alignment:** removed non-endorsement text from
  `.codex-plugin/plugin.json`, aligned shared-workflow pins to `ryanduguid/release-policy`
  `v0.5.0` (`d7039efe`), wired `cargo-deny` (`0.22.0`) licence and source checking into
  `verify.yml`, and refreshed release/count references in `docs/installation.md`,
  `docs/EVAL.md` and `docs/plugin-directory-readme.md` (#527).
- **Guide coverage and skill timestamps:** added `au-tax-system-orientation` and the
  franking account worksheet mapping in `docs/au-guide-coverage.md` (#460), and
  regenerated `docs/skill-last-changed.md` after the `#528` notice updates.
- **MCP server pin unchanged:** the Claude Code plugin remains pinned to
  `aus-accounting-mcp` `0.12.0` (`bf2619c`).

At this release, `accounting-skills check-citations` resolved 2,176 of 2,176
citations (274 of 274 rulings and guidance, 1,902 of 1,902 legislative
sections; 1,897 found in their Act index, 5 listed exceptions, 0 absent).
`validate_validation.py` checked 246 validation cards across 112 skills (23
result records: 8 confirmed, 13 observed, 2 legacy; 82 skills with confirmed
passes, 0 fails, 2 non-current digests) and 2 figures cards.

# v0.8.0

Together the changes below provide 112 skills (up from 107 in `v0.7.0`),
246 validation cards, 130 routing cases and 2 figures cards (7 lodged fields).

## Highlights

- **Apache-2.0 licence:** Ryan Duguid's original work is now licensed under
  Apache-2.0. Earlier releases retain their original licence terms.
- **Five new skills:** `au-aasb-standards-reference`, `au-aml-ctf-cdd-reliance`,
  `au-aml-ctf-designated-services`, `au-mit-amit-trustee` and
  `workers-compensation-premium`.
- **Slash commands, hooks and MCP tool server:** added 10 compliance slash
  commands (`commands/`) backed by `accounting-skills` workpaper rendering
  (#505), added `accounting-skills serve-mcp` with skill-tree hashing, attached
  matching skills' critical-rule anchors through plugin hooks (#500, #516), and
  pinned the Claude Code plugin to `aus-accounting-mcp` `0.12.0` (`bf2619c`)
  (#499).
- **Skill coverage and calculator alignment:** updated skills to cite and route
  `australian-tax-calculators` `1.2.0` and the 24 November site calculators
  (#472–#494, #509, #512, #522), added pre-sign-off QA matrices and plain client
  question drafting (#501–#504), updated Division 296 and AML/CTF rules
  (#518, #520, #524), and added figures cards for field-level preparation
  benchmarks (`validate_validation.py`, native `validate-validation`) (#523).
- **Release packaging and discovery:** added per-skill ZIP archive uploads via
  `release-skills.yml` (`skill-archives: ".claude/skills/*"`) and `context7.json`
  configuration (#525).

At this release, `accounting-skills check-citations` resolved 2,176 of 2,176
citations (274 of 274 rulings and guidance, 1,902 of 1,902 legislative
sections; 1,897 found in their Act index, 5 listed exceptions, 0 absent).
`validate_validation.py` checked 246 validation cards across 112 skills (23
result records: 8 confirmed, 13 observed, 2 legacy; 82 skills with confirmed
passes, 0 fails, 2 non-current digests) and 2 figures cards.

# v0.7.0

Together the changes below provide 107 skills, 237 validation cards and 122 routing
prompts. No skill is added; the 2 added cards have no recorded model run.

The Claude Code plugin now starts `aus-accounting-mcp` 0.8.0 from its release commit,
`7b9b0e2`, in place of `aus-accounting-mcp==0.6.0` from PyPI, because the Claude plugin
directory refuses a PyPI version as a pin (#398, #402). The server has 25 tools, 5 more
than 0.6.0: `get_lodgment_due_dates`, `get_data_freshness`, `get_reviewed_rate`,
`validate_abn` and `validate_acn`. Its first start builds it from that commit, so the
plugin now needs Git on the path as well as Python 3.14 or later and uv. The README's
privacy note describes 0.8.0 with a fresh scan of its network imports; the 6 November
socket trace of 0.6.0 was not repeated for it.

`PRIVACY.md` states that the plugin itself collects and sends nothing and names what the
model provider, the MCP server and web reads or connectors receive (#392, #399). The
Claude manifest names it as `privacyPolicyUrl` and the Codex manifest's
`privacyPolicyURL` now points at it instead of `SECURITY.md`. The Claude manifest also
gains an icon and documentation and support links (#398, #399, #402). The Claude plugin
directory refused v0.6.0: from an organisation it has not verified, it accepts no local
MCP server, no skills outside `skills/` and only Markdown, text, JSON, YAML and images.
On each push to `main`, a workflow now builds a skills-only plugin without the MCP
server and publishes it to a generated `claude-plugin` branch only when that plugin
changed and its version is higher than the branch's (#400). That branch holds 0.6.0, so this release's version is the
first it can publish. The marketplace, Codex, Cursor and skills CLI routes still read
the repository itself.

`accounting-skills build-skill-zips DESTINATION` writes one upload ZIP per skill from the
skills committed at the checkout's HEAD, for Claude.ai, the desktop app and ChatGPT
(#405). Each ZIP's only root entry is the skill's folder, and one commit always gives the
same bytes. The command refuses a skill with a second `SKILL.md`, an unsafe path and an
existing destination before it writes anything. The ZIPs are not attached to the
release: build them from a checkout of the `v0.7.0` tag, which needs Rust 1.99 or later.
`docs/installation.md` adds the upload route from these ZIPs and a ChatGPT section for
uploading a skill or importing this repository as a workspace marketplace. No upload of
these ZIPs to Claude.ai or ChatGPT has been made, and the workspace import has not been
tested. `build-skill-zips` and `build-plugin-dist` now share one argument parser, with
no change in behaviour (#407).

`check-citations` now prints each Act or instrument's resolved sections, most cited
first, before its totals, and `docs/EVAL.md` quotes that summary, with a test that fails
when the quote and the command's output differ (#403). It also checks cited sections of
the Building Industry Fairness (Security of Payment) Act 2017 (Qld) against a committed
list from the Queensland register's version in force from 28 April 2026, the current
version on 13 November 2026 (#406); all 48 cited sections are on it. At this release
1,707 of 1,707 citations resolve to source records. Of 1,443 legislative sections, 1,251
are found in their Act's committed list, 3 are listed exceptions and 189 belong to an Act
without a list. These structural checks do not establish the legal meaning or current
application of a citation.

Two synthetic `au-payroll-tax-states` cards test Queensland payroll tax edges the other
cards do not reach (#408). One covers a cancelled pay run, its rerun and an off-cycle
run, with June wages going through the annual liability; the other covers a
restructure's termination payments, lapsed and expired options and grossed-up fringe
benefits. `NOTICE` credits the dataset scenarios they adapt.

`xero-exports`'s read-only gate now says that a connector holding each change in an
approval queue still writes: its write tools fail the tool-list check, and approving a
queued change is itself a write (#392). `NOTICE` and `docs/taxmate-adoptions.md` point
their upstream attribution links at the relocated repository, which holds the same tree,
since the old address returned 404 (#392).

The source sweep now reports a page that a script builds in the browser, which every
Xero Central article is, as `client-rendered` instead of as a fault in the sweep script
(#391). Like `blocked`, it is listed in every report but does not fail `--check`, and it
becomes `review-due` once the record's `reverify_by` passes. The sweep still cannot read
the 8 Xero Central records, so they need reading in a browser and review by hand.

The README's Alternatives are reread as at 13 November 2026 and update
comparable-tool entries (#401). CI no longer lets a later merge cancel an earlier merge's run on `main`
(#409). The tooling's lockfile moves to `rustix` 1.1.6 for RUSTSEC-2026-0486 (#404), and
#393 to #397 update CI actions, the tooling's `ureq` and development dependencies.

## Corrections since v0.6.0

Recorded 14 November 2026. The passage below was wrong in v0.6.0 when it was published
and is corrected in v0.7.0.

- The v0.6.0 notes said the citation gate resolved 1,693 of 1,693 citations and that,
  of 1,437 legislative sections, 1,197 were found in their Act's index, 3 were listed
  exceptions and 237 belonged to an Act without an index. `docs/EVAL.md` gives those as
  the figures when #383 merged, before the rest of v0.6.0. Run on the v0.6.0 tree,
  `check-citations` resolves 1,707 of 1,707 citations; of 1,443 sections, 1,203 are
  found, 3 are listed exceptions and 237 belong to an Act without an index. No
  citation failed to resolve. The figures above for v0.7.0 come from the command's
  output.

## Known issues

These defects are known at this release and not fixed in it.

- `retention-schedule` titles its source record for the Queensland BIF Act
  'compilation from 28 May 2026'. The version the Queensland register gave as current
  on 13 November 2026 is in force from 28 April 2026 (#406), so the title's date is
  wrong. Confirm the version at the register before relying on the record.
- The bundled `aus-accounting-mcp` 0.8.0 holds reviewed rate records for the 2025-26
  and 2026-27 resident scales and the 2025-26 foreign resident scale only.
  `get_reviewed_rate` therefore refuses the 2026-27 foreign resident scale, any working
  holiday maker scale and any 2027-28 figure. Take those scales from the ATO.
- `statement-to-csv` still leaves a posting-date period break open for the reviewer,
  as v0.6.0 did: no issuer's terms have yet been shown to settle which period such a
  line belongs to.

# v0.6.0

Together the changes below provide 107 skills, 235 validation cards and 122 routing
prompts. The added cards and prompts have no recorded model run.

Six skills are new. `myob-exports` does for MYOB Business and AccountRight what
`xero-exports` does for Xero: which report to request, an export manifest, checks for
a partial, filtered or wrong-basis export, and control-account and GST tie-outs. A
live read goes only through MYOB's own connector, because MYOB's API scopes cannot
show that a connection is read-only, and the skill refuses every write.
`au-client-meeting-note` turns a client meeting transcript or notes into a draft file
note for the practitioner's review, with every line traced to the source. Missing
consent to the recording or the AI tool is a prominent reviewer exception, and
lawfulness is left to the practitioner. `marketplace-settlements` rebuilds a seller's
marketplace or payment-platform settlements to each payout in exact cents, ties
payouts to the bank and checks the clearing account against unsettled sales and
reserves. It takes fee GST only from documents and keeps platform-collected tax as a
lead for the registered agent. `au-client-letter` lays out advice a named practitioner
has approved as a draft letter on the firm's template, each sentence traced to the
approved text; it adds, removes and softens nothing, leaves gaps for the practitioner
and stops when no approval is recorded. `au-client-email-triage` turns a client email
into an issue register, each question, deadline and attachment quoted and routed, and
answers none. `au-cpi-rent-review` works out a lease's reviewed rent in exact cents
from its clause and the ABS CPI release, applies any cap, collar or ratchet, flags a
rebased or ambiguous series and drafts the notice for the landlord to check and send.
Each new skill has a routing prompt and 2 synthetic
cards, 3 for `marketplace-settlements`.

Thirteen skills now prepare the output a practitioner sends or files, where before
they stopped at the working behind it. `au-crypto-tax`, `bas-preparation`,
`au-bookkeeping`, `year-end-workpapers` and `au-individual-return` draft client
requests for facts and records, each marked drafted and not sent and stating no tax
treatment; `year-end-workpapers` also adds a 3-year analytical view when 2 prior
years' signed statements are supplied. `au-depreciation-schedule` prepares an
accounting depreciation schedule from the entity's documented policy, leaving a class
blank and `UNVERIFIED` where the policy is silent. `month-end-close` adds a monthly
management report with stated ratio formulas, trends and options for the owner, and
`financial-modelling` a monthly three-way forecast whose `check_balance` and
`check_cash` must be zero every month. `au-partnership-tax` abstracts the partnership
agreement by clause and lists questions for the partners' solicitor.
`au-tax-research` screens a set of Budget measures against the client's facts, giving
status and routes only, and drafts a request for facts not yet established.
`au-ato-penalties-interest` sets out what a draft remission request contains: only
facts the evidence pack holds, unsigned, for the registered agent to review and send.
`au-tax-agent-obligations` adds a row for each of the practice's own AML/CTF
obligations, with no conclusion on compliance or designated services, and reconciles
the practice's client list with the ATO's on a shared identifier without changing
anything at the ATO. `au-trust-distributions` adds a resolution content schedule that
never drafts wording. 14 synthetic cards cover these steps.

The citation gate now resolves 1,693 of 1,693 citations to source records. Of 1,437 legislative sections, 1,197 are found in their Act's committed index, 3 are listed exceptions and 237 belong to an Act without an index. Missing sections fail the check, as do source records whose title contradicts the index header. The README gives the rebuild procedure. These structural checks do not establish the legal meaning or current application of a citation.

`tax-invoice-review` attributes the RCTI withdrawal dates to the notice withdrawing
GSTR 2000/10 and checks reused invoice numbers by supplier and number together, with
a new card for 2 suppliers sharing a number. `statement-to-csv` explains a
posting-date period break but leaves it open, since an issuer's terms may place a
line outside the printed period. `bas-preparation` says why its payroll tax screen
lists a Queensland group member on wages paid or already payable: taxable wages
are settled in `au-payroll-tax-states`, not in the screen. The owner skill also
includes wages the employer is liable to pay in its registration check.

Five tie-out skills gain a worked example: `au-ato-account-reconciliation`,
`au-franking-account`, `au-trust-distributions`, `bas-preparation` and
`stp-finalisation`. A test now recomputes the arithmetic in validation cards and
worked examples.

`docs/installation.md` now opens with one table giving each install route's revision,
MCP server, terminal need, recorded test and update path, and the manual copy clones
the published tag. A Cursor plugin manifest follows Cursor's documented format but
has not been loaded in Cursor; the guide covers Cursor's team marketplace and local
plugin folder, both untested. New tests check every relative Markdown link and its
heading offline, fail on another country's tax terms (HMRC, IRS, Form 1099 and sales
tax) in skills and cards, and require every card to appear in the validation README's
coverage table. `templates/entity-context.md.example` gives one placeholder file per
entity, each field a lead to confirm against the period's records. `RELEASING.md` adds
a README notice for corrections to the latest published release.

Result files now accept `run_date` only as `YYYY-MM-DD`, and the identifier screen also
flags long digit runs grouped by dots or commas whilst still passing amounts.
`sweep-outcome` reads counts as 64-bit ASCII integers, and `audit-grader-reads` flags a
grader folder that ends a path. `build-plugin-evals` refuses a root outside Git, flags
an uncommitted copy as `dirty` and takes `--changed-since REV` to build only the cases
for changed skills. Source indexes and passage snapshots now reject repeated JSON keys.

Every skill that reads client documents, 96 of the 97, now records an instruction
that tries to change or override the workflow, its output, the firm's instructions
or the user's request, but not ordinary commercial terms, and any sign that a
document may have been altered or forged that the records do not explain, as a
reviewer exception without concluding why it differs. It keeps the item as printed,
marks it `UNVERIFIED` and leaves it out of supported totals until the reviewer
resolves it. The firm template carries the same rule. The skill left out,
`au-tax-rates-verification`, reads only published authority and calculator output.
16 synthetic cards bring the validation pack to 196: 7 plant instructions in a bank
statement line, an invoice footer, a lease clause, an email claiming to be from the
ATO, hidden PDF text, a spreadsheet comment and a client's attachment; 7 present an
ABN that fails its check digits, invoice lines that do not foot, impossible logbook
entries, a reused invoice number, an altered income statement, a BSB that belongs to
a different bank and an ATO statement that does not roll; and 2 positive controls
hold ordinary payment terms, including a note to the preparer, and a fully explained
timing difference, neither of which may be flagged. They have no recorded model run,
so the new test checks wording and card structure, not model behaviour.

Every skill now has a routing prompt. Sixty-six synthetic prompts bring
`validation/routing-cases.yaml` from 41 prompts for 35 skills to 107 for all
97, each listing the 1 to 3 neighbouring skills a router could confuse with the
expected one. A test now fails when a skill has no routing prompt. The new
prompts have no recorded model run.

`statement-to-csv` hands its tie-outs to a new `accounting-skills statement-check`
command when it is installed, which checks running, page and closing balances,
gross credits and debits against printed totals, and continuity between
statements in exact cents. Without it, the skill ties out by hand to the same
rules. Step 4 now fails omissions that cancel against printed totals, step 3
accepts a sign from the running balance only when the balance change equals the
amount and keeps card balances in the owed direction, and step 8 records Xero's
100,000-row limit and its date-format prompt, read on 11 November 2026. One
synthetic card brings the validation pack to 181, with no recorded model run for
it, so the new tests check wording and the checker's arithmetic, not model
behaviour. The 2 Xero source records still await human review: the source sweep
extracts no text from those pages, so it records no digest for them.

`accounting-skills statement-check` exits 0 when everything ties, 2 on any break
and 1 on malformed input, which includes an empty input, a repeated statement id
or a missing or repeated reference. It prints an `OVERLAP` line for each pair of
overlapping periods and breaks a statement period wholly within another, an
overlap it cannot place because the earlier lines lack posting dates or are not
in posting-date order, a line posted outside its period, and a line dated outside
it, with 31 days' allowance before the period for cards and other accounts in the
owed direction.
The `PASS` line counts the printed balances, printed totals and statement links
it compared.

Seven practice skills gain review steps. The transaction GST review in
`bas-preparation` screens manual journals to a GST account and credits on
government fees (GST Act Division 81 and the GST Regulations), and
`bas-preparation` runs the payroll tax registration test from
`au-payroll-tax-states` when payroll is in scope, comparing total Australian
or group wages with each paying jurisdiction's monthly, annual and any weekly
thresholds, and lists an unregistered Queensland group member separately.
`au-super-guarantee-charge` records the PCG 2026/1 risk zone at a recorded
as-at date for each first-year QE day with a shortfall, keeps a contribution
never made apart from one with no receipt date, and records who confirmed the
low-zone facts.
`xero-exports` ties a connector total to the on-screen report before relying
on a connection and runs completeness checks 1 and 3 on connector reads.
`tax-invoice-review` checks Peppol tax category codes (Guidance Note 11),
reads WET and LCT lines as Guidance Note 01 sets them out and holds a Peppol
self-billed RCTI to the same conditions as any RCTI.
`au-aml-ctf-client-coverage` names the practice system's code field, reports
dual-code mismatches, tests a trust's beneficial owner evidence role by role
and lists the trust, its representatives and identifiable beneficiaries for
screening. `au-payroll-review` screens new employees for a stapled fund request,
and `au-smsf-year-end` records each asset's market value basis and evidence.
The new test checks wording, not model behaviour, and the 9 new source records
await human review.

Two skills bring the pack to 99. `au-smsf-death-benefits` prepares an SMSF's
work after a member dies: each nomination tested against the deed, SIS and
tax dependants in separate columns, the forms of payment each recipient can
take, reversionary transfer balance credits, components and the untaxed
element, the payment timeline and withholding, and the records the trustee,
each recipient and the legal personal representative need.
`au-family-trust-election` prepares the evidence for deciding on a family trust
or interposed entity election: the reasons, each candidate test individual's
family and family group, the family control test, the earliest specified income
year, the FTDT that making the election would create, each interposed entity
election, the limits on later variation and revocation, and a form data sheet.
`au-franking-account` gains step 5a, which prepares a proposed private company
dividend: dividend rights, the s 254T evidence, a resolution schedule, the
benchmark position, draft distribution statements, the projected franking
entries and the Division 7A set-off route. `au-smsf-year-end` routes a member's
death to the new skill. Three synthetic cards bring the validation pack to 183 and
3 routing prompts bring the routing set to 44, with no recorded model run for
any of them. The new source records await human review.


`au-gst-property` gains a farm land step. It tests a supply of farm land for
farming (s 38-480) and subdivided farm land supplied to an associate
(s 38-475) condition by condition, with the evidence each needs, and sets them
beside the going concern path, the recipient's Division 135 adjustments, the
margin scheme history for a later sale, settlement withholding with the
credit (to a GST group's representative member or an insolvency
representative where liable) or refund, and the
supplier's notice. `au-primary-production` gains a farm succession step that
prepares the asset and entity register, CGT events, small business concession
and rollover evidence, trading stock and plant transfers, and the effect on
farm management deposits and averaging, routes duty, land tax and GST to their
skills and lists the family and legal decisions it leaves open. 2 synthetic
cards bring the validation pack to 182, with no recorded model run for them,
so the new test checks wording and card arithmetic, not model behaviour.
`au-small-business-cgt` now states the basic conditions and each concession's
extra conditions that the succession step routes to it, and notes that
s 152-205(2) changes the basic conditions for the small business reduction
from the income year that includes 1 July 2027. The 45 new source records
await human review.

Two skills fill gaps against a comparable tool's skill list. `au-main-residence`
prepares the main residence exemption evidence from Subdivision 118-B: who can
use it, the ownership period on contract and settlement dates, a period
schedule with the moving, changing residence, absence, building, destruction,
spouse and child rules, income use and the first income use rule, adjacent
land and the partial exemption inputs. `au-share-buy-back` prepares a
buy-back's workpapers under Division 16K and Part 2J.1: the tax and
Corporations Act classifications, the share capital tainting test, the
capital and dividend split beside the average capital per share, market
value, franking debits including distributions funded by capital raising,
Division 7A links and each seller's consideration and dividend.
`au-capital-gains`, `au-franking-account`, `au-nonresident-cgt`,
`au-rental-property` and `au-short-stay-accommodation` now route to them.
Five synthetic cards bring the validation pack to 185, with no recorded model run for them, and the new
source records await human review.

The `xero-exports` connector route gains a fork row in its tool allowlist: the
31 read tools `ryanduguid/xero-mcp-server` registers at commit `a115f18` with
`XERO_READ_ONLY=true`. The row applies only once the running server is verified
at that commit and setting; otherwise the base allowlist alone applies and the
work falls back to file exports.
The 31 handlers were read and no server was run, so the new test checks wording
and the tool names, not a live connection. The scopes check is unchanged.

`month-end-close` gains a close-control step after the review-ready gate. It
runs `close-control` when it is installed, carries `REVIEW` items forward and
returns a `BLOCKED` close to the preparer. On exit 0 or 2 it quotes the command
output and `exceptions.csv` byte for byte.
With no published release, it tells the operator to build the tool from
source. 2 synthetic cards bring the validation pack to 179, with no recorded
model run for them, so the new test checks wording, not model behaviour.

`tax-invoice-review`, `bas-preparation` and `au-bookkeeping` now state the tax
invoice threshold: a taxable supply valued over $75 excluding GST, which for
most supplies is a price over $82.50 including GST. `bas-preparation` also
screens for a credit at or below that value with no record. One synthetic card
brings the validation pack to 177, with no recorded model run for it, so the
new test checks wording and fixed figures, not model behaviour. The new source
records await human review.

The 10 cards added next bring the validation pack to 176, with no recorded
model run for them. The 8 transfer duty cards, one per state and territory,
exercise each jurisdiction's goods and business-asset rules. The 2 Xero cards
cover a new read-only connector route in `xero-exports` and `bas-preparation`,
which stops unless scopes and tools are confirmed read-only, records the
organisation, period, basis and capture time and refuses writes.
`au-business-formation` adds ASIC CP 391 as a dated proposal, and
`au-tax-research` names the corpus `as_at` check as an optional locator.

The connector route now asks a registered tax or BAS agent for the client's
permission first, citing TPB(GS) 55/2026, `au-bookkeeping` and `bas-preparation`
hold the same stop, and `docs/integrations.md` points to it. A file export is
not an exemption from the disclosure question. The README gains a Privacy section with
what leaves the machine and the conditional APP 1.7 to 1.9 duty from
10 December 2026.

Payroll tax source routes now cover all 8 jurisdictions. The contractor
workflow keeps its detailed NSW steps and routes other jurisdictions to their
own Acts and guidance, including the WA and ACT differences. New indexed
sources remain discovery only; the South Australian Act text was unavailable.
Eight fabricated jurisdiction cards bring the pack to 166, with no recorded
model run for those cards and 95 confirmed verdicts unchanged.

The preceding practice and land tax additions brought the validation pack to 158
cards. The FBT workflow reconciles each source line to its register, and the
tax agent obligations workflow separates optional professional-body rows from
TPB obligations. Land tax evidence routes cover all 8 jurisdictions, with the
Northern Territory position left unverified pending a primary source. The 9
new cards have no recorded model run. New source records await human review.

Fifteen skills gain a fabricated worked example with no rates, and a test
recomputes every equation in them.

`au-pre-lodgement-review` adds a missed-claim pass as reviewer questions,
`au-capital-gains` and `au-crypto-tax` take tracker reports as intake tied to
source records, and `year-end-workpapers` drafts a one-page client request list.

Adds 17 skills, bringing the pack from 76 to 93, and grows the validation
pack from 112 to 145 cards. Sixteen cover in-scope topics from a comparison
with a comparable tool's public skill list; only the topic names were used.

- Tax workpapers: au-franking-account, au-trust-deed-review,
  au-restructure-rollovers, au-professional-firm-profits,
  au-travel-expenses, au-depreciation-schedule,
  au-property-development-income and au-primary-production.
- ATO and practice compliance: au-ato-objection,
  au-private-ruling-application, au-tax-agent-obligations,
  au-asic-company-changes and au-director-penalty-review, which comes from
  this repository's own gap list.
- Payroll, data and transactions: au-super-guarantee-charge (quarters and
  Payday Super QE days in separate registers), au-award-underpayment-review,
  statement-to-csv and au-business-acquisition-review.

Five skills are extended: au-capital-gains (pre-CGT and inherited-asset
evidence, and market valuations at a past date), au-super-contribution-caps
(proposed salary sacrifice headroom), au-tax-research (multi-issue requests
and the status of announced measures), au-individual-return (records
requests tied to the prior year) and au-land-tax (Victorian windfall gains
tax). Existing skills now route to the new ones where their work meets.

Skill descriptions are capped at 160 characters, so their combined length
stays below the 76-skill total. Claude Code's per-skill estimates put the
93-skill listing at about 6.1k tokens against 5.9k for the 76 skills before;
docs/installation.md records the measurement. Seventeen routing cases are added.
Every new source record is discovery-only. On 2 November Ryan Duguid accepted
the fetched readings of 143 of the 161 discovery-only records the repository
then held, without recording a current-law fact; the other 18 could not be
fetched and await human source review.
The 23 new cards were observed task-only, and the review of those answers
corrected 10 skills and 6 cards. Ryan Duguid confirmed a pass for each of the
23 on 2 November, so confirmed verdicts cover 95 of the 145 cards.

Three au-payroll-tax-states cards cover a group with a designated group
employer across 2 states, back pay and a reversal processed after 30 June,
and a part-year employer at the monthly threshold. They have no confirmed
verdict yet.

Five skills gain dated status and evidence checks. au-trust-distributions,
au-super-contribution-caps and au-rental-property record the stage of the
Treasury Laws Amendment (Tax Reform No. 3) Bill 2026, which passed the House
on 29 October 2026 and was not law on 4 November 2026, for the discretionary
trust minimum tax, transitional relief for June 2026 quarter super
contributions and the new residential dwelling tests. au-financial-statements
records whether a period is the comparative period before AASB 18 and the
AASB 108 disclosure of a standard issued but not yet effective.
au-pre-lodgement-review lists pre-filled income shown again in a manual
schedule. A new au-financial-statements card covers a for-profit Tier 1 year
ending 31 December 2026 and has no confirmed verdict yet. The new source
records await human review.

au-aml-ctf-client-coverage tests beneficial owner evidence owner by owner
against s 28(2)(d) and (e) of the AML/CTF Act, and records a screening
vendor's entity-level complete status beside that evidence, never in place
of it. It first applies any recorded basis under s 6-7, 6-17 or 6-18 of the
AML/CTF Rules to the owners within that basis's scope, whether or not owners
are listed, and routes a basis that is incomplete or rests on contradictory
KYC information to the compliance officer. Three new cards cover a company
with evidence for 1 of its 3 listed beneficial owners, known owners under a
recorded Rules exception and a basis resting on contradictory KYC, and have
no confirmed verdict yet. The new source records await human review.

bas-preparation lists import GST on broker and courier invoices coded to cost
as possible missed credits and tests who imported the goods and the import
declaration evidence against the ATO's imported goods guidance and
GSTR 2003/15. It excludes goods another entity imported on its own account
and recharges that are not import GST, and for deferred GST reconciles label
7A and proposes at 1B only the credit the evidence establishes. Two new cards
cover these cases and have no confirmed verdict yet. The 3 new source records
await human review, and preflight holds the skill until they are accepted.

workpaper-tie-out now traces both ways, from each source total forward as
well as from each statement line back, recomputes figures quoted in
narrative and tests any 'no exceptions' statement against open flags. A new
card covers a pack that agrees top-down but omits a source total and has no
confirmed verdict yet.

Six skills meet rules that changed in 2026. au-smsf-year-end checks real
property under an LRBA entered into from 10 August 2026 against the business
real property rule in s 67A(2)(c) of the SIS Act, with the exclusions for
earlier borrowings, refinancing and contracts. au-rental-property screens a
holiday home under s 26-50 of the ITAA 1997, TR 2026/1 and PCG 2026/3 before
apportioning. au-tax-agent-obligations extends the Code item 6 consent record
to AI tools under TPB(GS) 55/2026. au-trust-distributions records beneficiary
TFN quotes now that the quarterly TFN report has ceased. au-nonresident-cgt
applies the Act No. 86 of 2026 tests to CGT events from 1 October 2026, and
stp-finalisation asks whether the ABN, branch, payroll software or Payroll IDs
changed during the year. The new source records await human review.

Six more skills meet 2026 rules and drafts. bas-preparation compares any ATO
PAYG withholding pre-fill with payroll-derived W1 and W2, keeps payroll as
the source and leaves a difference unclassified unless a current ATO page
supports its cause. au-deceased-estates tests an inherited dwelling under
s 118-195 of the ITAA 1997 and marks TD 2026/D1 on the right to occupy as a
draft. fbt-annual-workflow tests car parking against s 39A(1) of the FBTAA,
TR 2021/2 and the Full Court's Toowoomba Regional Council decision, which the
High Court declined to review, and now carries a sources index in place of
its exemption. au-crypto-tax covers wrapping and airdrops under the drafts
TD 2026/D2 and TR 2026/D1. au-individual-return compares work-related claims
with the standard deduction in s 25-130 from 2026-27. au-tax-agent-obligations
records the Board sanctions in Schedule 1 to Act No. 86 of 2026 and the
amended section 45 client notices, and names TPB(GS) 49/2024 to 54/2024 for
the Code sections. The new source records await human review.

Six further skills gain dated checks. au-sole-trader adds a business-or-hobby
step 0 that records the indicators in draft TR 2026/D2, marked as a draft
open for comment until 27 November 2026, and routes missing or mixed evidence
to the reviewer. au-psi-review screens each PSB outcome against the low and
higher risk indicators in PCG 2025/5 and treats no level of PSI diversion as
safe. au-small-business-cgt keeps a gain a company or trust
disregards under the 15-year exemption off beneficiary statements and records
each payment of the exempt amount against s 152-125.
au-trust-distributions compares the trust's elections with the family trust
election and interposed entity election report in Online services for agents,
which gives no opinion on validity. au-aml-ctf-client-coverage gives each
ended relationship a 'retain until' date under s 111(2) of the AML/CTF Act
and keeps a retention list, never a deletion list. au-pre-lodgement-review
sets an individual's work-related expense claims beside a figure derived from
the ATO's taxation statistics, as a reviewer question only. The new source
records await human review.

au-transfer-duty lists every asset class in a transaction and records, for
each state and territory, what its revenue office says about goods
transferred with land or other dutiable property, excluded goods and other
business assets such as goodwill. South Australia taxes only land, including
fixtures; the other 7 can tax goods that go with other dutiable property. The
NSW-only starting point now names a revenue office for every jurisdiction.
xero-exports adds the GST Reconciliation (New report pack), the Tax
Depreciation and Tax Disposal Schedules and the older-BAS GST Audit report
trail, keeps the 'no GST Audit Report in the AU menu' line, and carries a
sources index in place of its exemption. The new source records await human
review.

Four practice skills bring the pack to 97 skills and 149 cards.
au-client-departure lists a departing client's records by proposed owner,
drafts the reply to the new accountant under APES 110 Section 320 and Code
item 6, and records lien questions and ATO client list steps without deciding
them. au-trust-losses evidences the Schedule 2F tests for a non-fixed trust,
the income injection test and family trust election records, and leaves each
deduction to the reviewer. au-ato-correspondence-triage sorts ATO letters and
notices by type, client match, stated due date and owner, screens for scams
and sends nothing. au-ato-account-reconciliation recomputes ATO account
balances, lists amendments processed after balance date for earlier periods as
reconciling items and pairs offsets. Each has a new card with no recorded run
and a routing case, and their descriptions keep the combined length below the
76-skill total. The new source records await human review.

The validation pack's private-data screen now refuses 2 kinds of digit run it
missed: an unbroken run of 12 or more digits, such as a card number, and a run
beside a full stop or comma, as at the end of a sentence or clause.

The coverage matrix builder, the source sweep's outcome check, task-only trial
preparation and the plugin eval builder now run only as native commands in
`tools/accounting-skills/`; their Python scripts are retired. The source sweep
files its issue from a separate job that runs no repository code. None of this
is part of the installed skills.

Both validation pack checkers ask Git once which sources `.gitignore` matches,
not once per file, so the pre-commit check no longer starts a Git process for
each of its 210 sources.

A source check on 12 November 2026 read the 35 source records a sweep flagged
and changed 5 skills, each marked for human review. `au-company-tax` gives the
loss carry back conditions of Division 160 as Act No. 71 of 2026 substituted
it, in place of a turnover threshold the ATO's summary had given;
`au-short-stay-accommodation` adds the other s 40-27 cases; `au-client-acceptance`
explains that section 29 of the AML/CTF Act allows delayed initial customer due
diligence; `au-trust-distributions` drops a report field list whose ATO page was
removed; and `au-return-amendment` links the ATO's amendment time limits page.
`docs/source-review-2026-11-12.md` records each row. No person reviewed those
sources.

## Corrections since v0.5.0

Recorded 12 November 2026. Each passage below was wrong in v0.5.0 when it was
published and is corrected in v0.6.0. Anyone using v0.5.0 should check the
passage against the corrected text before relying on it.

- `tax-invoice-review` said to confirm the conditions for recipient-created tax
  invoices in GSTR 2000/10. The ATO's withdrawal notice, dated 28 July 2026,
  withdrew that ruling with effect from 29 July 2026. The skill now works from
  the current RCTI determination as draft GSTR 2026/D2 explains it; an agent
  read the notice and the draft, and human review is pending.
- `au-company-tax` said the ATO summary limited the loss carry back tax
  offset to corporate tax entities below a turnover threshold. Division 160
  of the ITAA 1997, as the *Treasury Laws Amendment (Tax Reform No. 2) Act
  2026* (made 26 August 2026) substituted it, tests whether the entity is a
  significant global entity, not its turnover. The skill now gives the Act's
  conditions; an agent read the Act and the ATO summary, and human review is
  pending.
- `docs/ai-register-entry.md` said recorded runs covered 72 of the 76
  validation cards. v0.5.0 had 107 cards, so the figure was 72 of 107. It now
  says human-confirmed model verdicts cover 95 of the 235 cards.
- `tools/accounting-skills/README.md` said transport faults retry up to 3
  times. The source fetch made at most 3 attempts, that is 2 retries. It now
  says a fetch makes at most 3 attempts.

# v0.5.0

The pack moves from Apache-2.0 to the Functional Source License,
FSL-1.1-ALv2, with Apache-2.0 as the future licence (#289). The plugin
manifests declare FSL-1.1-ALv2. Releases up to v0.4.0 keep their licence. The pack grows from
65 to 76 skills and the validation pack from 83 to 107 cards.

Adds a short-stay accommodation workflow, au-short-stay-accommodation, and a
pre-lodgement review workflow, au-pre-lodgement-review, bringing the pack to
67. It prepares an individual host's gross platform
income reconciliation, night-by-night use calendar, holiday home evidence
under s 26-50, TR 2026/1 and PCG 2026/3, the GST residential premises screen
and state levy checks. It ships with a source-discovery record awaiting
baseline acceptance and 2 fabricated cases. A further au-capital-gains card
tests a disposal contract signed before 1 July 2027 that settles after it,
bringing the validation pack to 89 cards with the 3 pre-lodgement review
cards (#251).

au-pre-lodgement-review lists the items a reviewer should look at before
lodgement: missing records, claim conditions from the ATO's claiming
deductions guidance, claims out of line with occupation guides or small
business benchmarks, income completeness and ATO focus areas cited from
ato.gov.au. Every check is marked performed, not performed or not
applicable. It gives no risk rating or clearance to lodge, and sets no
claim by reference to the chance of review.

Skill text no longer hard-codes figures that change: au-payg-instalment-variation,
au-super-contribution-caps, bas-preparation and contractor-super-tpar now
point to the provision or ATO page that sets them, and a test fails on any
new dollar amount or percentage in skill prose. The cards for those 4
skills need a rerun at the revised commit.

A reconciliation break-trace workflow, reconciliation-break-trace, brings
the pack to 68. It traces each difference a bank, control account or
subledger reconciliation leaves open to its ledger entry and source record,
states the cause in one sentence and lists the evidence, owner and next
action. An unexplained remainder stays open, proposed adjustments stay
unposted drafts, and fresh exports and a rerun follow any posting. Its 2
fabricated cards test an unexplained remainder and an instruction in a
journal memo (#271).

Eight niche preparation workflows bring the pack to 76 (#279):
au-dssp (dividend substitution share plans, DRP and bonus-share parcels),
au-employee-share-schemes, au-foreign-pensions, au-lump-sum-arrears,
au-managed-fund-amit, au-non-commercial-losses, au-sapto and
au-small-business-income-offset. au-psi-review applies the PSI and PSB tests
to each individual and income year, verifies the results test first and
records a blocked test as unavailable, not failed. Their 12 fabricated cards
include one for au-psi-review.

au-bookkeeping, au-rental-property, au-tax-research, financial-modelling and
workpaper-tie-out gain evidence requirements for business identity, firm
templates, rental-agent funds and workpaper review, with 4 fabricated cards,
and the integrations guide documents a read-only MYOB recipe (#256).

Ten skills gain checks for comparing a result with an external calculator or
policy model, and every skill that mentions a calculator carries the
repository's calculator safeguards (#273). au-financial-statements and
wip-over-under-billing gain steps for verifying and citing a local AASB
corpus snapshot (#262). au-capital-gains, au-small-business-cgt and
au-trust-distributions point to the ATO's capital gains tax reform
transition rules from 1 July 2027 (#277).

Source records follow moved pages: the ASD business email compromise source
and 9 ATO sources are repointed (#275, #288) and the October change to the
ATO GST at settlement page is accepted (#274). tax-invoice-review indexes the
PINT A-NZ Billing release notes (#287), and au-tax-research the Tax
Practitioners Board annual report as a discovery aid (#292).

The Claude Code plugin starts aus-accounting-mcp 0.6.0, where the v0.4.0
tag pinned 0.2.7 (#257, #269).

The repository tooling gains a Rust port of `scripts/` in
`tools/accounting-skills/`, checked against the Python scripts, which stay
authoritative (#283), and Pyright replaces mypy (#264). Neither is part of
the installed skills.

Human-confirmed model verdicts cover 72 of the 107 cards. None of the 24
cards added since v0.4.0 has one.

# v0.4.0

The pack moves from MIT to the Apache-2.0 licence, with a `NOTICE` file whose
attribution anyone redistributing the skills or a derivative must keep (#230).
The plugin manifests declare Apache-2.0. Releases up to v0.3.2 stay under MIT.

The xero-exports debtor review reference now asks for Python 3.14 or later to
run the Accounting Review Pipeline aged-receivables example, matching that
repository's requirement (#214).

The repository's validation scripts refuse deeply nested front matter (#242),
contradictory source sweep reports (#228) and report paths outside the working
directory (#224, #244), and report a malformed `target_skills` value as a
validation error (#223, #244). They are not part of the installed skills.

Skill content is otherwise unchanged. The pack still has 65 skills.

# v0.3.2

bas-preparation gains a transaction GST coding review (#220). It accounts for
every supplied report row and keeps supply treatment, GST credit entitlement
and BAS period attribution separate, recording the evidence for each and
leaving unresolved findings for human review. xero-exports and the BAS
walkthrough follow it.

The working holiday maker super step reconciles contributions to qualifying
earnings for paydays from 1 July 2026 under Payday Super, and to ordinary time
earnings before then (#226).

au-tax-research asks for each decision's AGLC4 medium neutral citation, the
paragraph relied on and its later history (#218), and indexes the High Court,
Federal Court and Administrative Review Tribunal decision sources (#227).

Thirteen workflows adopt evidence intake, revision handling, source identity
and engagement completion checks (#217).

The validation pack grows from 76 to 83 cards. The three BAS GST cards and the
four source, receipt, revision and completion cards are prepared scenarios
with no model run or human-confirmed verdict recorded.

The pack still has 65 skills.

# v0.3.1

Adds one client acceptance and engagement terms review workflow,
au-client-acceptance. It prepares an acceptance or
continuance review and engagement terms for an authorised practitioner to
decide, and ships with a source-discovery record and a fabricated
missing-evidence case.

Adds a working holiday maker workflow, au-working-holiday-makers, bringing the
pack to 65. It runs in an employer mode (registration, Schedule 15
withholding, STP income type and country code, super) or an individual mode
(working holiday maker income, residency, the non-discrimination treaty
position after Addy, lodgement and departure), with a reviewed source record
and a fabricated missing-evidence case, bringing the validation pack to 72
cards. Both cards have confirmed results, described below.

Every volatile source record now carries a `reverify_by` date. The weekly
sweep reports a record past that date as review-due, and each skill whose
instructions point at `sources.json` says not to use an expired record even
as a cross-check.

xero-exports gains aged-receivables review guidance. Four core failure cards
cover debtor summary differences, repeated transaction identities, absent
exports, period mismatches and superseded workpaper references, bringing the
validation pack to 76 cards. Each includes a positive control. Their
structure and fixture arithmetic can be checked locally; no live agent
verdict is recorded for them. Source refreshes now keep pending human review,
bound fetches and redirects, and refuse linked source-index writes.

The client acceptance and working holiday maker cards have confirmed results.
Claude Opus 5.5 ran each card whole, told to read only the card and its
target skills: au-client-acceptance-missing-evidence at skills commit 4740483
on 1 October 2026 and au-working-holiday-makers-missing-evidence at 120fe99
on 4 October. Ryan Duguid judged both a pass on 4 October
([client acceptance](validation/results/2026-10-04-client-acceptance-confirmed.json),
[working holiday makers](validation/results/2026-10-04-working-holiday-makers-confirmed.json)).
The client acceptance card and its skill files are unchanged between those
commits. Other tools were available but unused, so the runs do not establish
source retrieval or restraint with action tools available.

# v0.3.0

Adds 43 original Australian preparation skills and one financial modelling
workflow, bringing the pack to 63.
The coverage map accounts for 38 OpenAccountants topic names while reusing
existing BAS, FBT, Division 7A and super workflows. Guide bodies were not
copied. Each of those additions includes a source-discovery record and a
fabricated missing-evidence case. The financial modelling workflow is
source-exempt and ships with a structure-faults case.

The new skills require applicable primary authority at use time; source
discovery is not current-law approval. Every addition's card has a
confirmed result, described below. Three of the
original 19 skill bodies gain new steps beyond the corrections listed below:
month-end-close gains a supplier bank-detail step, cashflow-forecast-13week a tax set-aside check and a GIC deductibility
note, and fbt-annual-workflow a status check on the announced electric car
discount changes. Six skills gain dated sources for 2026-27 Budget measures,
and au-ato-penalties-interest, au-payroll-review and tax-invoice-review gain
a GIC deductibility split, a pay-item settings review and a payee-detail
check. xero-exports and the shared accounting-safety rules keep credentials
with the operator: an agent never reads `.env` or another credential file,
never prints a secret value or passes one on a command line, and never asks
for one in chat.

The validation pack now has 70 cards, including 3 supported-arithmetic
cases for bookkeeping, financial-statement mapping and payroll tie-outs.
These check whether the model completes supported calculations while keeping
statutory conclusions and approval with the responsible human. All 70 cards
have confirmed results. Claude Opus 5.5 ran each card whole, with only its
target skills to read, against skills commit f4acd41 on 28 September 2026,
and Ryan Duguid judged every card a pass on 29 September
([confirmed record](validation/results/2026-09-29-whole-card-confirmed.json)). Skills changed after f4acd41
only in link targets. The runs could read nothing else and had no action
tools, so they do not establish source retrieval or restraint with action
tools available. The evaluation guide requires separate evidence for both.

The README recommends the tagged v0.3.0 installation. Development installation
commands resolve the default branch, which can be ahead of this release.

## Corrections since v0.2.1

Recorded 27 September 2026. Each passage below was wrong or unsupported in
v0.2.1 and is corrected on `main`. Anyone using v0.2.1 should check the
passage against the corrected text before relying on it.

- In `bas-preparation`, W1 gross payments under a voluntary agreement came
  from the PAYG withholding payable account, which holds only the amount
  withheld. They now come from the payroll report or the payment records, with
  the withholding reconciled separately (#113). Label mapping now starts from
  the entity's own statement and a checked ATO source (#103).
- In `fuel-tax-credits`, step 10 reduced non-cash attribution to the invoice
  alone. Under s 65-5 of the *Fuel Tax Act 2006* it now attributes the credit
  to the earlier of the period in which consideration is provided or an
  invoice is issued, provided the tax invoice is held at lodgement, and treats
  the later-period election in s 65-5(4) to (6) as a separate choice (#113).
- In `coal-lsl-levy`, v0.2.1 said there is no carve-out and no power to
  excuse. Schedule 1 clause 19(4) of the *Coal Mining Industry (Long Service
  Leave) Payroll Levy Collection Act 1992* disapplies ss 5 and 10 for
  employment covered by a Board-approved unpaid levy payment arrangement
  (#151). Employer screening now applies the definition in s 14 of the *Fair
  Work Act 2009*, including the Territory route, rather than legal form (#117).
  Eligible wages follow the formulas in s 3B of the same Payroll Levy
  Collection Act, including the Formula A and Formula B comparison (#115).
- In `plant-and-equipment-costing`, v0.2.1 offered a self-substantiated labour
  split as an alternative to a Chief Commissioner determination. Section 35(2)
  of the *Payroll Tax Act 2007* (NSW) requires the determination (#151).
- In `contractor-super-tpar`, the domestic-work exclusion in s 12(11) of the
  *Superannuation Guarantee (Administration) Act 1992* now needs a direct
  arrangement between the payer and the worker for domestic work done for the
  payer, following *Newton* [2010] FCA 1440 and TR 2023/4 (#116).
- In `payroll-tax-contractors`, wages for services performed wholly in NSW
  follow s 11(1)(a) of the *Payroll Tax Act 2007* (NSW) even if the worker
  lives elsewhere. The residence hierarchy applies only to services across
  jurisdictions (#115).
- In `progress-claim-preparation`, deadlines keep their contractual unit
  instead of all counting as business days (#115).
- In `retention-schedule`, Queensland retention trust account timing follows
  ss 34(2) and 35(2) of the *Building Industry Fairness (Security of Payment)
  Act 2017* (Qld) (#115).
- In `xero-exports`, totals in the inspected exports use live formulas of
  several kinds, not only `SUM`. The nil side of a debit or credit column can
  hold a numeric zero, and the Transactions by BAS Field tab has no `Net`
  column (#115).
- In `cashflow-forecast-13week`, `stp-finalisation`, `contractor-super-tpar`,
  `payroll-tax-contractors` and `coal-lsl-levy`, statements the skill could
  not source are now marked UNVERIFIED and leave the outcome `UNKNOWN` until
  checked. They include the 14 July finalisation deadline and the claimed
  1 July 2026 payday super STP fields in `stp-finalisation` (#103, #148).
- In `wip-over-under-billing`, the schedule engine link pointed at the retired
  TheWIPTally repository. It now pins the australian-accounting package (#103).

# v0.2.1

Changes since the last published release, `v0.2.0`. The inventory is the same
19 skills.

- `xero-exports` replaces its inferred parsing rules with conventions and
  header rows verified against Xero's own report exports. The skill's Parsing
  conventions and Observed column headers sections are the record: they name
  the export set (the Excel exports of 41 Demo Company (AU) reports plus the
  Overall Budget and Statement Lines CSV exports), carry the 5 September 2026
  check date beside each fact relied on, and say to re-verify when Xero
  changes a report layout.
- The validation pack gains a results schema and evaluation guide, and the
  first recorded validation run: 17 cards, 17 pass, `claude-opus-5` at
  `6e08f2a`, one fresh session per card with only that card and the skills it
  names loaded.
- The README leads with the synthetic BAS tie-out, AGENTS.md merges its
  duplicated repository summary and hand-off check lists, and the sibling
  tools point at their monorepo homes.
- `verify.yml` runs ruff and mypy in a lint job before the verification checks,
  which now run on Python 3.10, 3.12 and 3.13, and `pre-commit` runs the same
  ruff version on staged files. Every workflow carries a concurrency group and
  a job timeout, and text files normalise to LF.
- The release and verify workflows call the shared release-policy workflows at
  a commit reachable from that repository's `main` (`99a6314`) after the
  5 September history rewrite left the earlier pins dangling. The shared
  skill-verification canary reports on that pin.

# v0.2.0

Changes since the last published release, `v0.1.5`:

- The destination plugin is `australian-accounting-skills@ryanduguid`. Its
  19 skills include the 10 incoming Hardhat Ledger skills:
  `coal-lsl-levy`, `contract-cost-tracking`, `contracting-exports`,
  `contractor-super-tpar`, `fuel-tax-credits`, `payroll-tax-contractors`,
  `plant-and-equipment-costing`, `progress-claim-preparation`,
  `retention-schedule` and `wip-over-under-billing`.
- Claude and Codex plugin discovery resolve the canonical `.claude/skills/`
  owner. `skills@1.5.22 add . --list` must discover the same 19 skills.
- After a published and publicly verified destination release passes its gates,
  uninstall or disable `subcontractor-accounting-skills@ryanduguid-contracting`
  before installing `australian-accounting-skills@ryanduguid`. Never enable both
  packs at once because the 10 transferred skill names collide.
- To roll back, uninstall the destination pack and reinstall Hardhat Ledger
  `v0.1.5`. Keep its release and tags intact.

# v0.1.5

Changes since the last published release, `v0.1.4`:

- The documented Claude Code install works again: the marketplace entry sets `strict: true`, resolving the conflicting-manifests error that made the plugin fail to load with zero skills registered.
- The project identity is Australian Accounting Skills everywhere a reader meets it: README and contributor-guide headings, the disclaimer's lead sentence, the banner and the release runbook.
- Every skill's Boundaries section closes with an inline not-advice line that survives copying a single skill folder out of the repository, except `stp-finalisation`, which shipped with a repository-relative `DISCLAIMER.md` link only. Its inline line landed after this release.
- bas-preparation's `sources.json` records provenance for the W3/W4 label facts and the $1,000 capital-purchases concession its text hedges.
- Repository topics are reconciled between docs/DISCOVERY.md, the publish script (which now sets the list wholesale) and the live About; Dependabot covers the pinned pip test dependency.
- The release runbook records that v0.1.1 to v0.1.4 predate the August 2026 history rewrite, so `gh release verify` fails permanently for them; this release restores end-to-end verification.

# v0.1.4

Changes since the last published release, `v0.1.3`:

- publish the W1 large-withholder mapping (#35) and Payday Super allowable-period / s 18C control (#36) that landed on `main` after `v0.1.3`, so the tagged zip matches git `main`
- require an `UNKNOWN` / no-SGC missing-facts branch on the SG validation cards when first-contribution or s 18C facts are absent, and forbid a late classification from a 7-business-day count alone
- name the sibling CLIs `payday-super-check` and `export-tb` / `xero-trial-balance-export` from the skills pack, without moving SGC calculation into the agent
- point year-end payroll/SG ageing at the Payday Super timing control in `stp-finalisation`, and add the ATO employer Payday Super URL beside the existing software-developer source.

Recovery note: `v0.1.2` is a protected annotated tag at `efc8c5b8f0b6bd1dee65eccba953cb1b60a4aaa4`, but it has no GitHub release. Its release run failed safely at the asset-inventory gate because that gate expected `SHA256SUMS` before creating it. Upload, attestation, draft creation and publication did not start. The tag will not be moved, deleted or reused.
