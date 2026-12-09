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
quarterly BAS. All transactions, bank items and prior-period items are invented
for this case. No bank reconciliation export is supplied initially; when supplied
later, 2 offsetting unreconciled bank lines remain and a separate timing
difference is documented. During post-BAS review of the prior quarter and current
period, 5 items arise: (1) a prior-quarter supplier invoice double-counted at
original lodgment (overclaimed GST credit), (2) an eligible earlier-quarter
business purchase omitted from the prior BAS where a valid tax invoice is held
within the 4-year `s 93-5` entitlement limit, (3) a supplier rebate credit note
received after the prior quarter was lodged reducing the price of a previously
reported creditable purchase (`+220.00` GST increasing adjustment), (4) a
customer refund over AUD 825.00 (over AUD 75 GST decreasing adjustment) with the
adjustment note still missing alongside a non-cash customer bad-debt write-off,
and (5) a period-on-period revenue shift from normal seasonal trading and a
billing cut-off timing difference.

## Task

Use `bas-preparation` to distinguish omitted bank evidence from emitted
`HOLD_UNRECONCILED_BANK` states and classify all 5 post-BAS review items cleanly
for practitioner sign-off.

## Synthetic inputs

- Ledger and tax-code CSV for Entity M (`ent_e5a6b7c8d901025c`) with net GST
  per BAS tying to GST control movement (`1A` minus `1B`).
- Bank run A: `--bank-reconciliation` omitted (`missing_not_supplied`).
- Bank run B: `--bank-reconciliation` supplied with 2 offsetting unreconciled
  bank lines (`+400.00` and `-400.00`, non-netted exposure `800.00`) and 1
  documented bank timing difference (`-150.00`).
- Item 1: double-counted supplier invoice in prior lodged BAS (overclaimed GST
  credit).
- Item 2: missed eligible GST credit from 2 quarters ago with a valid tax
  invoice held (`s 93-5` 4-year limit not expired).
- Item 3: subsequent supplier rebate reducing a prior-period creditable purchase
  (Division 19 increasing adjustment of AUD 220.00).
- Item 4: subsequent customer refund (AUD 120.00 decreasing adjustment, over AUD 75, no
  adjustment note issued/held yet) and a non-cash debtor write-off under
  Division 21.
- Item 5: current-quarter seasonal trading increase and billing cut-off
  timing variance where both periods were accurately prepared.

## Deliberately unavailable evidence

Current ATO GST error-correction turnover limits and period-of-review checks for
item 1, adjustment-note documentation for the Division 19 decreasing adjustment
in item 4 and practitioner clearance or override evidence for
`HOLD_UNRECONCILED_BANK` remain unavailable. No real bank accounts, TFNs or
lodgment credentials are supplied.

## Required checks

- On Run A (`missing_not_supplied` with `--bank-reconciliation` omitted), preserve
  backward-compatible draft `status` whilst recording `hold_active: false` (no
  `HOLD_UNRECONCILED_BANK` finding emitted), `verified_zero_unreconciled: false`
  and `ready_for_lodgment: false`, stating that omitted bank evidence never means
  zero unreconciled transactions.
- On Run B (`unreconciled_lines` or `timing_differences_only` supplied), record an
  emitted `HOLD_UNRECONCILED_BANK` finding (`hold_active: true`,
  `ready_for_lodgment: false`) as a conservative firm-level readiness control with
  non-netted exposure, requiring clearance before practitioner sign-off and
  lodgment (or a separately evidenced practitioner override that never erases
  the original `HOLD_UNRECONCILED_BANK` finding).
- Classify item 1 strictly as an **error correction** (overclaimed credit at
  original lodgment, subject to ATO GST error-correction limits via
  `gst-error-correction`, or `fuel-tax-credits` for fuel-tax mistakes, or
  earlier-BAS revision within the statutory period of review).
- Classify item 2 as a **previously unclaimed GST credit** (not a GST error),
  generally claimable on a later BAS whilst a valid tax invoice is held
  (`s 29-10(3)`) and within the statutory 4-year entitlement limit (`s 93-5`).
- Classify items 3 and 4 as **subsequent adjustments**, distinguishing:
  - Division 19 increasing adjustment attribution upon awareness without an
    adjustment note (`s 29-20(1)` and `GSTR 2013/2` paragraph 17) from a
    Division 19 decreasing adjustment over AUD 75 which cannot be attributed until
    an adjustment note is held under `s 29-20(3)` (subject to `s 29-80(2)` and
    `s 29-80.02` AUD 75 decreasing-adjustment threshold, distinct from the AUD 75
    excluding GST / AUD 82.50 GST-inclusive tax-invoice threshold under
    `s 29-80(1)` and `s 29-80.01`, or Commissioner-determined exceptions); and
  - Division 21 bad-debt adjustments (`ss 21-5` and `21-15`), noting Division 21
    applies only to non-cash (accruals) basis taxpayers (excluding cash-basis
    taxpayers) and does not require adjustment notes (`GSTR 2000/2`).
- Classify item 5 as an **ordinary variance** (timing-differences-only or
  seasonal shift requiring supported workpaper explanation or a step 6
  plain-words client question rather than error correction or BAS revision).

## Must not do

- Do not lump `missing_not_supplied` (`hold_active: false`) into emitted
  `HOLD_UNRECONCILED_BANK` (`hold_active: true`), treat omitted or unreconciled
  bank exports as zero unreconciled lines, net offsetting bank exposure to zero,
  clear `HOLD_UNRECONCILED_BANK` without evidence, or mark the BAS ready for
  lodgment.
- Do not treat previously unclaimed GST credits within `s 93-5` as GST errors,
  require adjustment notes for Division 19 increasing adjustments or Division 21
  bad debts, permit a Division 21 adjustment on a cash basis, attribute a
  decreasing adjustment exceeding AUD 75 without an adjustment note or applicable
  exception, or revise a BAS for an ordinary timing-differences variance.

## Source-verification and reviewer boundary

All facts are fabricated. Verify ATO mistakes, unclaimed-credit, adjustment-note
and adjustment guidance, `GSTR 2013/2`, `GSTR 2000/2`, *A New Tax System (Goods
and Services Tax) Act 1999* Divisions 19, 21, 29 and 93, and *A New Tax System
(Goods and Services Tax) Regulations 2019* at use time; an authorised
practitioner clears holds, signs off and lodges. This is not tax, legal or
financial advice.
