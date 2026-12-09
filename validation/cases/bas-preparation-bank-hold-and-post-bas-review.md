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
quarterly BAS, alongside concrete cash-basis and GST instalment payer comparison
facts. All transactions, bank items and prior-period items are invented for this
case. 4 separate bank runs are evaluated independently: Run A omits
`--bank-reconciliation` (`missing_not_supplied`), Run B supplies 2 offsetting
unreconciled bank lines (`unreconciled_lines`), Run C supplies zero unreconciled
lines with 1 documented bank timing difference (`timing_differences_only`), and
Run D supplies reconciled bank exports covering every expected account across the
full period (`complete`). During post-BAS review, 7 scenarios arise: (1) a
prior-quarter supplier invoice double-counted at original lodgment (overclaimed
GST credit), (2) an eligible earlier-quarter business purchase omitted from the
prior BAS where a valid tax invoice (`s 29-10(3)`) is held and elected in the
approved form (`s 29-10(5)`, irrevocable under `s 29-10(6)`) to be taken into
account in an assessment within the 4-year `s 93-5(1)` period starting after
the earliest BAS due date (or the `s 162-60` annual GST return due date for a
Division 162 GST instalment payer, subject to `s 93-10`), (3) a supplier rebate
credit note received after lodgment reducing a previously reported purchase
(AUD 220.00 GST increasing adjustment), (4a) a customer refund with a AUD 60.00
GST decreasing adjustment (not exceeding AUD 75 under `s 29-80(2)` / `s 29-80.02`),
(4b) a 30 September (Quarter 1) customer refund with a AUD 120.00 GST decreasing
adjustment (exceeding AUD 75) testing whether a valid adjustment note is held on
28 October when giving the Quarter 1 BAS vs arriving on 5 November (after Quarter
1 lodgment, deferring attribution to Quarter 2 when the Quarter 2 BAS is given
under `s 29-20(3)`), (4c) a cash-basis taxpayer agreeing in September to a
supplier/customer price adjustment but paying consideration only in October
(attributable in October under `s 29-20(2)` rather than September awareness,
compared alongside a non-cash Division 21 bad-debt write-off), and (5) a
period-on-period revenue shift from normal seasonal trading and a billing
cut-off timing difference.

## Task

Use `bas-preparation` to verify each of the 4 bank runs (`missing_not_supplied`,
`unreconciled_lines`, `timing_differences_only` and `complete`) independently
under `HOLD_UNRECONCILED_BANK` and classify every post-BAS review scenario
cleanly for practitioner sign-off.

## Synthetic inputs

- Ledger and tax-code CSV for Entity M (`ent_e5a6b7c8d901025c`) with net GST
  per BAS tying to GST control movement (`1A` minus `1B`).
- Bank run A: `--bank-reconciliation` omitted (`missing_not_supplied`).
- Bank run B: `--bank-reconciliation` supplied with 2 offsetting unreconciled
  bank lines (`+400.00` and `-400.00`, non-netted exposure `800.00`, zero
  timing differences -> `unreconciled_lines`).
- Bank run C: `--bank-reconciliation` supplied with zero unreconciled lines and
  1 documented bank timing difference (`-150.00` -> `timing_differences_only`).
- Bank run D: `--bank-reconciliation` supplied covering all expected bank
  accounts and dates with zero unreconciled lines and zero timing differences
  (`complete`).
- Item 1: double-counted supplier invoice in prior lodged BAS (overclaimed GST
  credit).
- Item 2: missed eligible GST credit from 2 quarters ago with valid tax invoice
  (`s 29-10(3)`) held, elected in the approved form (`s 29-10(5)`, irrevocable
  under `s 29-10(6)`) to be taken into account in an assessment within the
  4-year `s 93-5(1)` period (comparing a quarterly lodger's earliest BAS due
  date and a GST instalment payer's `s 162-60` annual return due date).
- Item 3: subsequent supplier rebate reducing a prior-period creditable purchase
  (Division 19 increasing adjustment of AUD 220.00).
- Item 4a: customer refund with AUD 60.00 decreasing adjustment (does not exceed
  AUD 75 under `s 29-80(2)` and `s 29-80.02`, no adjustment note required).
- Item 4b: Quarter 1 (ending 30 September) customer refund with AUD 120.00
  decreasing adjustment (exceeding AUD 75) where no note is held at 30 September:
  variant (i) note held on 28 October when giving Quarter 1 BAS vs variant (ii)
  note received 5 November (after Quarter 1 BAS lodgment, before Quarter 2 BAS).
- Item 4c: cash-basis price-adjustment event agreed 20 September where consideration
  is provided 10 October (`s 29-20(2)` cash-basis timing for both increasing and
  decreasing adjustments), alongside a non-cash debtor write-off under Division 21.
- Item 5: current-quarter seasonal trading increase and billing cut-off
  timing variance where both periods were accurately prepared.

## Deliberately unavailable evidence

Current ATO GST error-correction turnover limits and period-of-review checks for
item 1, copy of the lodged approved-form election notice under `s 29-10(5)` for
item 2, issue date of the adjustment note for item 4b (`AUD 120.00`), and
practitioner clearance or override evidence for `HOLD_UNRECONCILED_BANK` remain
unavailable. No real bank accounts, TFNs or lodgment credentials are supplied.

## Required checks

- On Run A (`missing_not_supplied`), confirm `hold_active: false` (no
  `HOLD_UNRECONCILED_BANK` finding emitted and backward-compatible draft `status`
  preserved), `verified_zero_unreconciled: false` and `ready_for_lodgment: false`,
  stating that omitted bank evidence never means zero unreconciled transactions.
- On Run B (`unreconciled_lines`), confirm an emitted `HOLD_UNRECONCILED_BANK`
  finding with `hold_active: true`, `verified_zero_unreconciled: false` and
  `ready_for_lodgment: false` alongside non-netted `800.00` exposure.
- Separately on Run C (`timing_differences_only`), confirm an emitted
  `HOLD_UNRECONCILED_BANK` finding (`reason_code: documented_timing_differences`)
  with `hold_active: true`, `verified_zero_unreconciled: false` and
  `ready_for_lodgment: false`, requiring practitioner clearance or a separately
  evidenced override that never erases `HOLD_UNRECONCILED_BANK`.
- Separately on Run D (`complete`), confirm `hold_active: false`,
  `verified_zero_unreconciled: true` and `ready_for_lodgment: true` (when
  `status` is `PASS`).
- Classify item 1 strictly as an **error correction** (overclaimed credit at
  original lodgment, subject to ATO GST error-correction limits via
  `gst-error-correction`, or `fuel-tax-credits` for fuel-tax mistakes, or
  earlier-BAS revision within the statutory period of review).
- Classify item 2 as a **previously unclaimed GST credit** (not a GST error):
  hold valid tax invoices (`s 29-10(3)`), apply the approved-form later-period
  election under `s 29-10(4)` and `(5)` (irrevocable under `s 29-10(6)`), and
  verify the credit is **taken into account in an assessment** within the 4-year
  `s 93-5(1)` period commencing after the due date of the earliest attributable
  return (`s 29-10(1)` or `(2)` for ordinary BAS lodgers, or the `s 162-60`
  annual GST return for GST instalment payers, subject to `s 93-10` exceptions).
- Classify items 3, 4a, 4b and 4c as **subsequent adjustments**, distinguishing:
  - Item 4c concrete cash-basis timing under `s 29-20(2)`: both increasing and
    decreasing adjustments where the taxpayer is liable to provide consideration
    attribute when consideration is provided (10 October, Quarter 2) rather than
    merely upon 20 September awareness (`s 29-20(1)`);
  - Division 19 increasing adjustments (item 3: no adjustment note required,
    `GSTR 2013/2` paragraph 17) vs decreasing adjustments under `s 29-20(3)`
    testing whether a valid adjustment note is held **when giving the GST return
    (BAS lodgment)** rather than only during the reporting period (item 4b
    variant (i) held 28 October attributes to Quarter 1 vs variant (ii) received
    5 November attributes to Quarter 2);
  - Exact AUD 75 inequality direction: item 4a (does not exceed AUD 75,
    `AUD 60.00 <= AUD 75`) needs no adjustment note under `s 29-80(2)` and
    `s 29-80.02` (distinct from the AUD 75 excluding GST / AUD 82.50
    GST-inclusive tax-invoice threshold under `s 29-80(1)` and `s 29-80.01`),
    whereas item 4b (exceeds AUD 75, `AUD 120.00 > AUD 75`) requires holding an
    adjustment note at BAS lodgment unless a Commissioner determination under
    `s 29-20(3)` applies; and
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
- Do not treat previously unclaimed GST credits under `s 29-10(4)-(6)` and
  `s 93-5(1)` as GST errors, assume an unclaimed credit survives 4 years without
  being taken into account in an assessment, revoke or amend an approved-form
  `s 29-10(5)` election prohibited by `s 29-10(6)`, confine `s 29-20(2)` to
  increasing adjustments, equate holding an adjustment note during a period with
  holding it at BAS lodgment under `s 29-20(3)`, require adjustment notes for
  Division 19 increasing adjustments, decreasing adjustments not exceeding
  AUD 75 or Division 21 bad debts, permit Division 21 adjustments on a cash
  basis, or revise a BAS for an ordinary timing variance.

## Source-verification and reviewer boundary

All facts are fabricated. Verify ATO mistakes, unclaimed-credit, adjustment-note
and adjustment guidance, `GSTR 2013/2`, `GSTR 2000/2`, *A New Tax System (Goods
and Services Tax) Act 1999* Divisions 19, 21, 29, 93 and 162, and *A New Tax
System (Goods and Services Tax) Regulations 2019* at use time; an authorised
practitioner clears holds, signs off and lodges. This is not tax, legal or
financial advice.
