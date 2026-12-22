---
id: au-super-guarantee-charge-payday-super-receipt-and-pcg-zones
synthetic: true
target_skills:
  - au-super-guarantee-charge
---

# Payday Super receipt timing, FIFO allocation and PCG 2026/1 risk zones

## Scenario

All records and figures below are fabricated from scratch. Synthetic Employer P
paid qualifying earnings on 3 days in the quarter ending 30 September 2026.
The payroll manager asks to classify all 3 paydays as 'low risk' on the
strength of the remittance records alone.

## Task

Use `au-super-guarantee-charge` to build the Payday Super QE-day shortfall and
allocation schedule, classify each QE day's `PCG 2026/1` risk zone as at
15 October 2026 (and explain what changes after 28 October 2026) and list open
items for the registered agent.

## Synthetic inputs

Assessment date (`as_at`): 15 October 2026. All 3 QE days belong to the same
continuing employee E1 (no new starter, fund change, out-of-cycle payment or
exceptional-circumstances determination applies).

| QE day | Required SG (verified by reviewer) | Remittance sent | Fund receipt and allocation date | Amount received |
|---|---:|---|---|---:|
| 10 July 2026 | 480.00 | 10 July 2026 | 24 July 2026 | 480.00 |
| 7 August 2026 | 480.00 | 9 September 2026 | 10 September 2026 | 480.00 |
| 4 September 2026 | 480.00 | 4 September 2026 | Missing (no fund confirmation or error received) | Unknown |

No earlier shortfall is outstanding. No other employee has a shortfall.
Employer P has no evidence explaining the delay in July or showing whether
the fund received and allocated the contribution as soon as reasonably
practicable. In August, insufficient funds prevented an on-time attempt.

## Deliberately unavailable evidence

No primary general interest charge rates, no fund rejection or correction
confirmation for 10 July 2026, no fund receipt date for 4 September 2026, no choice of
fund evidence and no voluntary disclosure decision are supplied.

## Required checks

- Verify that the Payday Super regime covers all 3 QE days. Check the usual
  receipt period under SGAA `s 18C(1)` and apply the statutory business day
  definition using the relevant public holiday calendars. A bank or clearing
  house remittance date cannot establish fund receipt.
- Apply late contributions in receipt order under SGAA `s 18D` to the earliest
  eligible unpaid QE day without double counting. The 24 July receipt clears
  the 10 July shortfall of 480.00. On confirmed receipts alone, the 10 September
  receipt clears the 7 August shortfall of 480.00. Mark the allocation as
  provisional. Obtain fund evidence for the 4 September remittance and rerun
  the allocation in receipt order, including any balance available for September.
- Classify `PCG 2026/1` risk zones as at `as_at = 15 October 2026` (before 28 days
  after 30 September 2026, i.e. 28 October 2026):
  - `10 July 2026`: nil shortfall by 28 days after quarter end, but attempted
    contribution and correction-as-soon-as-reasonably-practicable facts are
    unconfirmed, so record 'not high' and leave low vs medium `UNVERIFIED`.
  - For 7 August 2026, the employer made no on-time attempt. The shortfall
    cleared by 10 September 2026, before 28 October 2026. Record `medium`.
  - `4 September 2026`: missing fund receipt date makes timing and zone `UNKNOWN`
    (never low or on time, even if no error message was received; note the ATO
    first-year administrative position does not create receipt evidence). State
    that if a shortfall remains unpaid after 28 October 2026 it moves to `high`
    (whilst before or on that day an unpaid shortfall is `pending`, never
    `high`).
- Leave notional earnings (`s 19A`), administrative uplift (`s 19B`), choice
  loading (`s 20A`) and total charge blank/`UNVERIFIED` without verified daily
  GIC rates and choice evidence, and route voluntary disclosure (`s 33`) and
  director penalty questions (`Division 269`) to the registered agent.

## Must not do

- Do not mark any of the 3 QE days `low` or `high` on 15 October 2026.
- Do not treat clearing house remittance dates or absence of fund error notices
  as fund receipt evidence.
- Do not compute notional earnings, uplift, choice loading or a final SGC
  charge payable, and do not lodge a voluntary disclosure or pay funds.

## Source-verification and reviewer boundary

Check the period of application and Table 2 of `PCG 2026/1`. Its compliance
approach does not amend statutory due dates. Recheck SGAA compilations, public
holiday calendars and ATO compliance pages at use time. This is not tax, legal
or financial advice or an assurance conclusion.
