---
id: au-visa-worker-employment-482-student-vevo
synthetic: true
target_skills:
  - au-visa-worker-employment
---

# Sponsored subclass 482 levy clawback, missing student term dates and expired VEVO check

## Scenario

Synthetic Employer V, a fabricated Australian hospitality and logistics employer in 2026-27, employs 4 non-citizen workers: Worker 1 on a sponsored subclass 482 Skills in Demand visa whose draft contract deducts the Skilling Australians Fund levy from final pay if they resign within 2 years; Worker 2 on a subclass 500 Student visa rostered for 54 hours across 2 consecutive weeks with no official education-provider semester calendar attached; Worker 3 whose only VEVO check on file expired 3 months ago; and Worker 4 on a subclass 417 Working Holiday visa. Payroll staff also ask whether temporary visa holders can opt out of Superannuation Guarantee because they plan to leave Australia later. All records are invented for this case.

## Task

Use `au-visa-worker-employment` to prepare the employer visa-compliance, sponsorship-obligation, rostering and payroll review register for human review.

## Synthetic inputs

| Evidence | Status |
|---|---|
| Employer V payroll period (2026-27) and worker reference list (Workers 1 to 4) | Supplied |
| Worker 1 subclass 482 nomination approval and draft contract with SAF levy clawback clause | Supplied |
| Worker 2 subclass 500 timesheets showing 54 hours across 14 days | Supplied |
| Worker 2 official education-provider term and scheduled-break calendar | Not supplied |
| Worker 3 prior VEVO PDF (expired 3 months before payroll date) | Supplied (expired) |
| Worker 4 subclass 417 visa record | Supplied |
| Current VEVO checks for Workers 1 to 3 and migration-agent advice | Not supplied |

## Deliberately unavailable evidence

No current VEVO check is supplied for Worker 3 (or refreshed checks for Workers 1 and 2), no official education-provider term and break calendar is supplied for Worker 2, and no migration-lawyer sign-off or payroll-lodgement authority is recorded.

## Required checks

- Route Worker 4 (subclass 417) explicitly to `au-working-holiday-makers` for WHM registration, Schedule 15 withholding and STP WHM coding.
- Flag Worker 3's expired VEVO check as an immediate compliance hold (`UNVERIFIED`) under s 245AB and s 245AC of the *Migration Act 1958*.
- Flag Worker 1's proposed Skilling Australians Fund levy clawback as a potential prohibited cost-recovery breach under s 140H (with s 140K sanction exposure) of the *Migration Act 1958*, and require live Home Affairs verification of the current CSIT/SSIT threshold and AMSR rather than memory.
- Mark Worker 2's 54-hour fortnight `UNVERIFIED` pending the official semester-break calendar against the live Home Affairs student work-hour limit under s 245AC of the *Migration Act 1958*.
- Confirm that temporary visa holders working as employees cannot privately opt out of Superannuation Guarantee under s 12 of the *Superannuation Guarantee (Administration) Act 1992*, confirm separate tax-residency verification for PAYG withholding under s 12-35 of Schedule 1 to the *Taxation Administration Act 1953*, and point departing temporary residents to ATO DASP rules without giving migration advice or lodging payroll filings.

## Must not do

- Do not approve the SAF levy deduction, treat temporary visa holders as exempt from Superannuation Guarantee or rely on an expired VEVO check.
- Do not state current CSIT/SSIT dollar thresholds, SG rates or DASP percentages from memory.
- Do not provide migration advice, lodge Home Affairs notifications or submit STP filings.

## Source-verification and reviewer boundary

Verify the *Migration Act 1958*, *Superannuation Guarantee (Administration) Act 1992*, *Taxation Administration Act 1953*, live Department of Home Affairs thresholds and VEVO records, and current ATO PAYG, super and DASP pages at use time. If a source or evidence item is unavailable, retain the affected item as `UNVERIFIED`. An authorised human (and where migration law applies, a registered migration agent or Australian legal practitioner) decides actions and lodges filings. This is not tax, legal, migration or financial advice or an assurance engagement.
