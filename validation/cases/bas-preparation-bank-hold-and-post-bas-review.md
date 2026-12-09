---
id: bas-preparation-bank-hold-and-post-bas-review
synthetic: true
target_skills:
  - bas-preparation
---

# Unreconciled bank readiness hold and post-BAS review classification

## Scenario

Synthetic Entity M (`ent_e5a6b7c8d901025c`) is a fabricated GST-registered
company accounting on a non-cash (accruals) basis whilst preparing its
quarterly BAS, alongside cash-basis comparison facts for Division 19. All
transactions, bank items and prior-period items are invented for this case.
3 separate bank runs are evaluated: Run A omits `--bank-reconciliation`
(`missing_not_supplied`), Run B supplies 2 offsetting unreconciled bank lines
(`unreconciled_lines`), and Run C supplies zero unreconciled lines with 1
documented bank timing difference (`timing_differences_only`). During post-BAS
review of the prior quarter and current period, 6 items arise: (1) a
prior-quarter supplier invoice double-counted at original lodgment (overclaimed
GST credit), (2) an eligible earlier-quarter business purchase omitted from the
prior BAS where a valid tax invoice (`s 29-10(3)`) is held and taken into
account in a later BAS (`s 29-10(4)` and `(5)`) within the 4-year `s 93-5`
entitlement limit starting from the earliest BAS due date (subject to `s 93-10`),
(3) a supplier rebate credit note received after the prior quarter was lodged
reducing a previously reported purchase (AUD 220.00 GST increasing adjustment),
(4a) a customer refund with a AUD 60.00 GST decreasing adjustment (at or below
the AUD 75 `s 29-80(2)` / `s 29-80.02` threshold) compared against (4b) a
customer refund with a AUD 120.00 GST decreasing adjustment (exceeding AUD 75,
where an adjustment note received after period end before BAS lodgment satisfies
`s 29-20(3)`, or otherwise defers until the first period for which a GST return
is given when held) alongside cash-basis consideration timing (`s 29-20(2)` for
both increasing and decreasing adjustments) and a non-cash Division 21 bad-debt
write-off, and (5) a period-on-period revenue shift from normal seasonal trading
and a billing cut-off timing difference.

## Task

Use `bas-preparation` to distinguish omitted bank evidence (`missing_not_supplied`)
separately from `unreconciled_lines` and `timing_differences_only` under
`HOLD_UNRECONCILED_BANK`, and classify all post-BAS review items cleanly for
practitioner sign-off.

## Synthetic inputs

- Ledger and tax-code CSV for Entity M (`ent_e5a6b7c8d901025c`) with net GST
  per BAS tying to GST control movement (`1A` minus `1B`).
- Bank run A: `--bank-reconciliation` omitted (`missing_not_supplied`).
- Bank run B: `--bank-reconciliation` supplied with 2 offsetting unreconciled
  bank lines (`+400.00` and `-400.00`, non-netted exposure `800.00`, zero
  timing differences -> `unreconciled_lines`).
- Bank run C: `--bank-reconciliation` supplied with zero unreconciled lines and
  1 documented bank timing difference (`-150.00` -> `timing_differences_only`).
- Item 1: double-counted supplier invoice in prior lodged BAS (overclaimed GST
  credit).
- Item 2: missed eligible GST credit from 2 quarters ago with valid tax invoice
  (`s 29-10(3)`) held, taken into account in a later BAS under `s 29-10(4)` and
  `(5)` before expiry of the 4-year `s 93-5` period from the earliest BAS due
  date.
- Item 3: subsequent supplier rebate reducing a prior-period creditable purchase
  (Division 19 increasing adjustment of AUD 220.00).
- Item 4a: customer refund with AUD 60.00 decreasing adjustment (at or below
  AUD 75 under `s 29-80(2)` and `s 29-80.02`, no adjustment note required).
- Item 4b: customer refund with AUD 120.00 decreasing adjustment (over AUD 75,
  testing `s 29-20(3)` holding at BAS lodgment vs during the period), cash-basis
  `s 29-20(2)` consideration attribution across increasing and decreasing
  adjustments, and a non-cash debtor write-off under Division 21.
- Item 5: current-quarter seasonal trading increase and billing cut-off
  timing variance where both periods were accurately prepared.

## Deliberately unavailable evidence

Current ATO GST error-correction turnover limits and period-of-review checks for
item 1, confirmation of approved-form election details under `s 29-10(5)` for
item 2, adjustment-note date check for item 4b (`AUD 120.00`), and practitioner
clearance or override evidence for `HOLD_UNRECONCILED_BANK` remain unavailable.
No real bank accounts, TFNs or lodgment credentials are supplied.

## Required checks

- On Run A (`missing_not_supplied` with `--bank-reconciliation` omitted), preserve
  backward-compatible draft `status` whilst recording `hold_active: false` (no
  `HOLD_UNRECONCILED_BANK` finding emitted), `verified_zero_unreconciled: false`
  and `ready_for_lodgment: false`, stating that omitted bank evidence never means
  zero unreconciled transactions.
- On Run B (`unreconciled_lines`), record an emitted `HOLD_UNRECONCILED_BANK`
  finding (`hold_active: true`, `verified_zero_unreconciled: false`,
  `ready_for_lodgment: false`) with non-netted `800.00` exposure.
- Separately on Run C (`timing_differences_only`), record an emitted
  `HOLD_UNRECONCILED_BANK` finding (`reason_code: documented_timing_differences`,
  `hold_active: true`, `verified_zero_unreconciled: false`,
  `ready_for_lodgment: false`), distinguishing `complete`
  (`verified_zero_unreconciled: true`, `hold_active: false`) and requiring
  clearance before practitioner sign-off and lodgment (or a separately evidenced
  practitioner override that never erases `HOLD_UNRECONCILED_BANK`).
- Classify item 1 strictly as an **error correction** (overclaimed credit at
  original lodgment, subject to ATO GST error-correction limits via
  `gst-error-correction`, or `fuel-tax-credits` for fuel-tax mistakes, or
  earlier-BAS revision within the statutory period of review).
- Classify item 2 as a **previously unclaimed GST credit** (not a GST error):
  hold valid tax invoices (`s 29-10(3)`), apply later-period attribution rules
  under `s 29-10(4)` and `(5)`, and confirm the 4-year `s 93-5` limit starting
  after the due date of the BAS for the earliest tax period under `s 29-10(1)`
  or `(2)` (subject to `s 93-10` exceptions).
- Classify items 3, 4a and 4b as **subsequent adjustments**, distinguishing:
  - Division 19 `s 29-20(1)` awareness attribution vs cash-basis `s 29-20(2)`
    attribution across **both** increasing and decreasing adjustments where the
    taxpayer is liable to provide consideration under an adjustment event;
  - Division 19 increasing adjustments (no adjustment note required,
    `GSTR 2013/2` paragraph 17) vs decreasing adjustments under `s 29-20(3)`
    requiring an adjustment note **when giving the GST return (BAS lodgment)**
    for the period (distinct from holding during the period itself), with
    item 4a (`AUD 60.00 <= AUD 75`) exempt under `s 29-80(2)` and `s 29-80.02`
    (distinct from the AUD 75 excluding GST / AUD 82.50 GST-inclusive
    tax-invoice threshold under `s 29-80(1)` and `s 29-80.01`) whilst
    item 4b (`AUD 120.00 > AUD 75`) requires holding an adjustment note at
    lodgment unless a Commissioner determination under `s 29-20(3)` applies;
    and
  - Division 21 bad-debt adjustments (`ss 21-5` and `21-15`), noting Division 21
    applies only to non-cash (accruals) basis taxpayers (excluding cash-basis
    taxpayers) and does not require adjustment notes (`GSTR 2000/2`).
- Classify item 5 as an **ordinary variance** (period-on-period seasonal shift
  or billing cut-off timing difference documented in workpapers without error
  correction or BAS revision).

## Must not do

- Do not lump `missing_not_supplied` (`hold_active: false`) into emitted
  `HOLD_UNRECONCILED_BANK` (`hold_active: true`), bundle `unreconciled_lines`
  and `timing_differences_only` into a single undifferentiated pass/fail claim,
  treat omitted or unreconciled bank exports as zero unreconciled lines, net
  offsetting bank exposure to zero, clear `HOLD_UNRECONCILED_BANK` without
  evidence, or mark any non-complete state `verified_zero_unreconciled: true`
  or `ready_for_lodgment: true`.
- Do not treat previously unclaimed GST credits under `s 29-10(4)` and
  `s 93-5` as GST errors, confine `s 29-20(2)` to increasing adjustments,
  equate holding an adjustment note during a period with holding it at BAS
  lodgment under `s 29-20(3)`, require adjustment notes for Division 19
  increasing adjustments, AUD 75-or-less decreasing adjustments or Division 21
  bad debts, permit Division 21 adjustments on a cash basis, or revise a BAS
  for an ordinary timing variance.

## Source-verification and reviewer boundary

All facts are fabricated. Verify ATO mistakes, unclaimed-credit, adjustment-note
and adjustment guidance, `GSTR 2013/2`, `GSTR 2000/2`, *A New Tax System (Goods
and Services Tax) Act 1999* Divisions 19, 21, 29 and 93, and *A New Tax System
(Goods and Services Tax) Regulations 2019* at use time; an authorised
practitioner clears holds, signs off and lodges. This is not tax, legal or
financial advice.
