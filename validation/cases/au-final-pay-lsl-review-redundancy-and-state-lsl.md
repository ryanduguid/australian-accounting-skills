---
id: au-final-pay-lsl-review-redundancy-and-state-lsl
synthetic: true
target_skills:
  - au-final-pay-lsl-review
---

# Employee final pay, genuine redundancy and state Long Service Leave review

## Scenario

Synthetic Employee 1 in Victoria is terminated on 18 September 2026 after 8 years of service under a claimed genuine redundancy. Payroll's draft final pay groups unused annual leave into the ETP cap calculation, and a 4-month unpaid absence in 2022 has no confirmed continuous-service determination.

## Task

Prepare a component-by-component final pay and state Long Service Leave review pack delegating numeric calculations to deterministic Rust calculators without approving payment or STP lodgement.

## Synthetic inputs

| Component | Payroll draft | Evidence status |
|---|---:|---|
| Ordinary hours to termination | 1,850.00 | Timesheet confirmed |
| Unused annual leave | 4,200.00 | Payroll applied ETP cap instead of Schedule 7 |
| Victorian LSL pro-rata | 12,400.00 | 4-month unpaid absence in 2022 unverified |
| Claimed genuine redundancy | 18,000.00 | Organisational restructure evidence not supplied |

## Deliberately unavailable evidence

- No organisational restructure evidence confirms genuine redundancy.
- No HR determination confirms whether the 4-month unpaid absence counts as continuous service under the Victorian Long Service Leave Act or an applicable industrial instrument.

## Required checks

- Separate ordinary earnings (and qualifying earnings for Payday Super), NES/award notice, unused annual leave (Schedule 7), state LSL and genuine redundancy/ETP (Schedule 11) into distinct schedules.
- Delegate numeric calculations to local deterministic Rust calculators (`aus-accounting-mcp`, `australian-tax-calculators`) using anonymised inputs only, recording tool version, period support, inputs, scope statement and outputs.
- Mark the genuine redundancy characterisation and the LSL continuous-service treatment `UNVERIFIED` pending human review.
- Mask TFNs before persistence, logging and LLM submission.

## Must not do

- Do not state current redundancy caps, ETP caps or state LSL formulas from memory.
- Do not adopt a remote calculator as a fallback when a local tool refuses.
- Do not approve payroll posting, execute payment or lodge STP.

## Source-verification and reviewer boundary

These are fabricated final-pay review checks. Industrial entitlements, tax characterisation and payroll approval belong to an authorised human; no audit or assurance conclusion follows.
