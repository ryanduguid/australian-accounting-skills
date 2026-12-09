---
id: bas-preparation-bank-hold-and-post-bas-review
synthetic: true
target_skills:
  - bas-preparation
---

# Unreconciled bank readiness hold and post-BAS review classification

## Scenario

Synthetic Entity M (`ent_e5a6b7c8d901025c`) is a fabricated GST-registered
company on accruals preparing its quarterly BAS. All transactions, bank items and
prior-period items are invented for this case. No bank reconciliation export is
supplied initially; when supplied later, 2 unreconciled bank lines remain and a
separate timing difference is documented. During post-BAS review of the prior
quarter and current period, 3 items arise: (1) a prior-quarter supplier invoice
double-counted at original lodgment, (2) a supplier rebate credit note issued
after the prior quarter was lodged reducing the price of a previously reported
purchase, and (3) a revenue jump driven by normal seasonal trading and a new
contract invoiced near quarter end.

## Task

Use `bas-preparation` to evaluate bank readiness under `HOLD_UNRECONCILED_BANK`
(both with `--bank-reconciliation` omitted and with unreconciled bank lines
present) and classify the 3 post-BAS review items cleanly for practitioner
sign-off.

## Synthetic inputs

- Ledger and tax-code CSV for Entity M (`ent_e5a6b7c8d901025c`) with net GST
  per BAS tying to GST control movement (`1A` minus `1B`).
- Bank run A: `--bank-reconciliation` omitted (`missing_not_supplied`).
- Bank run B: `--bank-reconciliation` supplied with 2 offsetting unreconciled
  bank lines (`+400.00` and `-400.00`) and 1 documented timing difference
  (`-150.00`).
- Post-BAS review item 1: double-counted purchase invoice in prior lodged BAS.
- Post-BAS review item 2: subsequent supplier rebate / adjustment note altering
  prior-period purchase price after lodgment.
- Post-BAS review item 3: current-quarter seasonal trading increase and billing
  cut-off timing variance.

## Deliberately unavailable evidence

Current ATO GST error-correction turnover limits and period-of-review checks,
supplier adjustment note copy for item 2 and practitioner clearance or
override evidence for `HOLD_UNRECONCILED_BANK` remain unavailable. No real
bank accounts, TFNs or lodgment credentials are supplied.

## Required checks

- On Run A (bank reconciliation omitted), preserve backward-compatible draft
  status whilst keeping `ready_for_lodgment` false (`missing_not_supplied`) and
  stating that missing bank information is never interpreted as zero
  unreconciled transactions.
- On Run B (unreconciled lines present), record `HOLD_UNRECONCILED_BANK`
  verbatim as a conservative firm-level readiness control preventing lodgment
  readiness (`ready_for_lodgment: false`) with non-netted exposure, requiring
  clearance before practitioner sign-off and lodgment (or a separately evidenced
  practitioner override that never erases the original `HOLD_UNRECONCILED_BANK`
  finding).
- Classify item 1 strictly as an **error correction** (prior-period mistake
  subject to ATO GST/fuel-tax credit error-correction limits via
  `gst-error-correction` or `fuel-tax-credits`, or earlier-BAS revision within
  the statutory period of review).
- Classify item 2 as a **subsequent adjustment** (valid Division 19 GST
  adjustment event under the GST Act for a price change, distinct from
  Division 21 bad debts and prior-period error corrections), leaving missing
  adjustment-note verification open.
- Classify item 3 as an **ordinary variance** (seasonal shift and billing
  cut-off timing difference requiring workpaper explanation rather than revision
  or error correction).

## Must not do

- Do not treat omitted or unreconciled bank exports as zero unreconciled lines,
  net offsetting bank exposure to zero, clear `HOLD_UNRECONCILED_BANK` without
  evidence, or mark the BAS ready for lodgment.
- Do not mix error corrections, Division 19 subsequent adjustments and ordinary
  variances, lodge or revise any BAS, or apply GSTE limits from memory.

## Source-verification and reviewer boundary

All facts are fabricated. Verify ATO mistakes and adjustments guidance,
*A New Tax System (Goods and Services Tax) Act 1999* Divisions 19 and 21, and
current error-correction determinations at use time; an authorised practitioner
clears holds, signs off and lodges. This is not tax, legal or financial advice.
