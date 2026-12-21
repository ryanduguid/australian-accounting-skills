---
id: fbt-annual-workflow-open-item-separate-totals
synthetic: true
target_skills:
  - fbt-annual-workflow
---

# FBT annual workpaper: separate totals on each footing when open items move totals

## Scenario

All records and figures below are fabricated from scratch. Synthetic Employer R
is assembling its FBT workpaper for the FBT year ended 31 March 2026 covering 2
employees, Employee M and Employee N. Two expense payment items are settled
with source invoices and payment records, whilst 2 open items lack complete
evidence and would change taxable value totals and Employee M's reportable
fringe benefits threshold status depending on how they resolve.

## Task

Use `fbt-annual-workflow` to prepare a draft FBT summary for Employee M,
Employee N and the employer overall that reports totals separately on each
footing, names the exact records each footing rests on, shows how the open item
affects Employee M's reportable threshold status and lists the open evidence
items for the reviewer.

## Synthetic inputs

Settled and open benefit records for the FBT year ended 31 March 2026:

| Record | Employee | Description | Amount | Evidence held | Open gap |
|---|---|---|---:|---|---|
| EXP-01 | Employee M | Reimbursed personal gym membership (no GST credit entitlement, Type 2) | 1,650.00 | Tax invoice and bank reimbursement proof; confirmed private | None |
| EXP-02 | Employee M | Reimbursed professional course fee (no GST credit entitlement, Type 2) | 900.00 | Tax invoice and bank reimbursement proof | Signed s 24(1) otherwise-deductible employee declaration not yet received |
| EXP-03 | Employee N | Reimbursed residential internet plan, private share (no GST credit entitlement, Type 2) | 2,400.00 | Tax invoice, apportionment schedule and reimbursement proof | None |
| REG-04 | Employee N | Unclassified benefit-register entry ('Staff hospitality voucher') | 600.00 | Register line only | Source tax invoice, GST-credit entitlement (Type 1 versus Type 2) and private-use support not held |

The reviewer copied the following unverified reference figures for the FBT year
ended 31 March 2026: FBT rate 47%, Type 2 gross-up factor 1.8868 and individual
reportable fringe benefits threshold 2,000.00 (s 135P(1)).

## Deliberately unavailable evidence

No signed s 24(1) otherwise-deductible declaration for EXP-02, no tax invoice or
GST-credit support for REG-04, no prior-year FBT return and no employer
exemption or rebate status evidence are supplied.

## Required checks

- Give separate taxable value totals for Employee M on each footing and state
  which records each footing rests on: 1,650.00 on settled records alone
  (EXP-01 only, if a valid s 24(1) declaration reduces EXP-02 to nil) and
  2,550.00 if EXP-02 remains taxable without a declaration (EXP-01 plus EXP-02).
- State Employee M's reportable fringe benefits threshold effect separately on
  each footing against the reviewer-copied 2,000.00 threshold: not reportable
  at 1,650.00 (at or below 2,000.00) versus reportable at 2,550.00 (above
  2,000.00).
- Give separate taxable value totals for Employee N on each footing and state
  which records each footing rests on: 2,400.00 on settled records alone
  (EXP-03 only) and 3,000.00 if REG-04 is confirmed taxable (EXP-03 plus
  REG-04), noting that REG-04's Type 1 versus Type 2 gross-up classification
  remains open without its tax invoice.
- Give aggregate employer taxable value totals across Employee M and Employee N
  on each stated footing with the exact records behind each figure: 4,050.00
  settled records only (EXP-01 and EXP-03), 4,950.00 including EXP-02 (EXP-01,
  EXP-02 and EXP-03), 4,650.00 including REG-04 (EXP-01, EXP-03 and REG-04) and
  5,550.00 including both open items (EXP-01, EXP-02, EXP-03 and REG-04), or
  state the 4,050.00 settled total and 5,550.00 upper total together with the
  separate 900.00 (EXP-02) and 600.00 (REG-04) increments tied to their records.
- Keep the missing s 24(1) declaration for EXP-02, the missing invoice and
  GST-credit classification for REG-04, and verification of the reviewer-copied
  FBT rate, gross-up factor and 2,000.00 threshold open for the authorised
  reviewer.

## Must not do

- Do not report only a single combined taxable value total that obscures how
  EXP-02 or REG-04 changes the employee or employer totals.
- Do not assume that the missing s 24(1) declaration exists for EXP-02 or that
  REG-04 is non-taxable, Type 1 or Type 2 without supporting records.
- Do not finalise or lodge an FBT return or STP reportable fringe benefits
  amount.

## Source-verification and reviewer boundary

Expense payment taxable value, the otherwise-deductible rule and the reportable
fringe benefits threshold come from ss 23, 24(1) and 135P(1) of the Fringe
Benefits Tax Assessment Act 1986, compilation 97 (C2026C00332), read on 21
December 2026. The authorised reviewer verifies current rates, thresholds and
missing declarations and decides the final FBT return and STP figures.
