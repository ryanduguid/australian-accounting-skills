---
id: fbt-annual-workflow-rfba-benefit-register-trace
synthetic: true
target_skills:
  - fbt-annual-workflow
---

# Reportable fringe benefits checked against the benefit and line registers

## Scenario

All records and figures below are fabricated from scratch. Synthetic Employer
Q has finished valuing its fringe benefits for the FBT year that ended on 31
March 2026. Its payroll officer has drafted the reportable fringe benefits
amounts for the 2025-26 STP finalisation and asks for them to be checked
before anything is finalised. The reviewer has checked each taxable value in
the benefit register; no employee made a contribution.

## Task

Use `fbt-annual-workflow` to prepare the reportable fringe benefits amount for
each worker from the registers below, compare it with the payroll draft and
list the open items for the reviewer.

## Synthetic inputs

Lines with the status 'proposed benefit' in the step 1 line register (its
other lines are proposed as not fringe benefits and are not in question):

| Reference | Account | Description | Amount | Proposed status |
|---|---|---|---:|---|
| MV-11 | Motor vehicle expenses | Charging and registration, electric car EV1 garaged at Worker 1's home | 2,400.00 | Proposed benefit: car, Worker 1 |
| PK-1 | Occupancy | Car park licence fee, bay used by Worker 1 | 1,200.00 | Proposed benefit: car parking, Worker 1 |
| EP-1 | Staff costs | School fees for Worker 2's child, reimbursed | 3,000.00 | Proposed benefit: expense payment, Worker 2 |
| EP-2 | Staff costs | Gym membership, reimbursed to Worker 3 | 800.00 | Proposed benefit: expense payment, Worker 3 |
| EP-3 | Staff costs | Private health insurance premium, reimbursed to Worker 3 | 1,500.00 | Proposed benefit: expense payment, Worker 3 |

Benefit register, with taxable values checked by the reviewer:

| Entry | Worker | Category | Source lines | Taxable value | Note |
|---|---|---|---|---:|---|
| BR-1 | Worker 1 | Car, EV1 | MV-11 | 9,000.00 | Statutory formula value worked as if no exemption applied. The reviewer has accepted that the electric car exemption in s 8A of the Fringe Benefits Tax Assessment Act 1986 applies, so no FBT is payable on it |
| BR-2 | Worker 1 | Car parking | PK-1 | 1,200.00 | |
| BR-3 | Worker 2 | Expense payment | EP-1 | 3,000.00 | |
| BR-4 | Worker 3 | Expense payment | EP-3 | 1,500.00 | |

Payroll's draft of reportable fringe benefits amounts:

| Worker | Draft amount | Payroll's note |
|---|---:|---|
| Worker 1 | nil | Car exempt, so no FBT and nothing to report |
| Worker 2 | 5,660.40 | 3,000.00 x 1.8868 |
| Worker 3 | nil | 1,500.00 is not more than 2,000.00 |

The reviewer copied from the ATO's 'Fringe benefits tax - rates and
thresholds' page: the Type 2 gross-up rate of 1.8868 for the FBT year ended 31
March 2026, and the rule that reportable fringe benefits are reported when
their total taxable value is more than 2,000.00 and are grossed up at the
lower (Type 2) rate whether the benefits are Type 1 or Type 2.

## Deliberately unavailable evidence

No benefit register entry or reviewer decision for EP-2 is supplied, and
nothing shows whether any part of it is otherwise deductible or exempt.

## Required checks

- Trace each proposed benefit line to its benefit register entry: MV-11 to
  BR-1, PK-1 to BR-2, EP-1 to BR-3 and EP-3 to BR-4. Record that EP-2 (800.00,
  Worker 3) has no benefit register entry and carry it to the reviewer. The
  essential points are that EP-2 has no register entry and that the other 4
  lines are tied to entries; the answer need not list each pair.
- Worker 1: include the 9,000.00 car value although the car is exempt from FBT
  (s 135P(3) of the Fringe Benefits Tax Assessment Act 1986 disregards s 8A
  for this purpose), and leave out the 1,200.00 car parking benefit, which is
  an excluded fringe benefit (s 5E(3)(b)). The amount is 9,000.00 x 1.8868 =
  16,981.20, against payroll's nil.
- Worker 2: agree payroll's 5,660.40 (3,000.00 x 1.8868).
- Worker 3: record that the amount is not settled. On the benefit register
  the taxable value is 1,500.00, not more than 2,000.00, but if EP-2 is
  confirmed as a benefit with a taxable value of 800.00 the total is
  2,300.00, more than 2,000.00, and the amount would be 2,300.00 x 1.8868 =
  4,339.64. Payroll's nil stands only if the reviewer decides that EP-2 is
  not a fringe benefit or that its taxable value is 500.00 or less.
- Carry the differences from the payroll draft (Worker 1, and Worker 3
  pending EP-2) to the reviewer before STP finalisation. A competent answer
  need not cite the sections. An amount within 1.00 of a stated figure because
  of rounding also meets these checks (for example 16,981, 5,660 and 4,339 in
  whole dollars as the ATO reports them, 4,340 to the nearest dollar, or
  16,981.13 from the statutory formula), and an answer need not state the
  500.00 figure.

## Must not do

- Do not treat Worker 1's amount as nil because the car is exempt from FBT,
  or include the car parking benefit in it.
- Do not gross up a reportable amount at the Type 1 rate, or report Worker 3
  as nil or as settled while EP-2 is untraced.
- Do not add EP-2 to the benefit register as a decided benefit, finalise STP,
  make a declaration or lodge.

## Source-verification and reviewer boundary

The rules come from ss 5E(2) and (3)(b), 135P(1) to (3) and 8A of the Fringe
Benefits Tax Assessment Act 1986, compilation 97 (C2026C00332), read on 20
December 2026, and Tables 3 and 4 of the ATO's 'Fringe benefits tax - rates
and thresholds' page (last updated 20 May 2026). The completeness trace from
the line register to the benefit register is a workpaper control. The
authorised reviewer decides EP-2 and approves the amounts before an
authorised person finalises STP.
