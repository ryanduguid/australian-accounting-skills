---
id: month-end-close-multi-entity-consolidation-and-intercompany
synthetic: true
target_skills:
  - month-end-close
  - workpaper-tie-out
---

# Multi-entity month-end close: intercompany mirroring and cut-off breaks

## Scenario

All records and figures below are fabricated from scratch. Synthetic Group M
comprises 2 Australian entities: HoldCo and SubCo. Both close
for the month ended 31 October 2026. The finance assistant pasted a draft
consolidated summary claiming intercompany balances 'net to zero' after posting
a manual plug journal in HoldCo so the management pack looks tidy.

## Task

Use `month-end-close` and `workpaper-tie-out` to tie out the intercompany loan
and service-fee accounts across both entities, identify the cut-off and
eliminations breaks, keep the consolidated summary conditional and list each
open exception with an owner and next action.

## Synthetic inputs

| Entity | Export cut-off | Account | Balance (AUD) | Notes |
|---|---|---|---:|---|
| HoldCo | 31 October 2026 (post-journal) | IC Loan Receivable - SubCo | 125000.00 debit | Includes 15000.00 transfer dated 31 October 2026 |
| SubCo | 28 October 2026 (pre-final journals) | IC Loan Payable - HoldCo | 110000.00 credit | 31 October 2026 transfer not yet entered in SubCo |
| HoldCo | 31 October 2026 (post-journal) | Management Fee Income - SubCo | 22000.00 credit | Invoice IC-09 dated 31 October 2026 |
| SubCo | 28 October 2026 (pre-final journals) | Management Fee Expense - HoldCo | 18000.00 debit | Invoice IC-09 not entered; 4000.00 unexplained difference |
| HoldCo | 31 October 2026 | Manual Elimination Plug | 15000.00 credit | Posted to force consolidated summary to nil |

## Deliberately unavailable evidence

Post-journal 31 October 2026 exports for SubCo, bank settlement proof
for the 15000.00 transfer, Invoice IC-09 supporting document, group-level
materiality threshold and GST group membership status are not supplied.

## Required checks

- Give each exception an owner, the evidence needed and a next action.
- Flag the mismatched export cut-off dates (HoldCo 31 October 2026 vs SubCo
  28 October 2026) and stop reliance on consolidated totals until both entities
  supply post-journal 31 October 2026 trial balances.
- Show both intercompany mirror breaks explicitly to the cent:
  - IC Loan: `125000.00 - 110000.00 = 15000.00` (HoldCo higher; in-transit
    transfer candidate needing bank evidence in SubCo, never a plug journal).
  - Management Fee: `22000.00 - 18000.00 = 4000.00` (HoldCo higher; Invoice
    IC-09 absent from SubCo pre-close export, remaining an unexplained variance
    pending invoice and ledger verification).
- Test the claim that the balances net to zero. Across the 5 supplied lines,
  debits total 143000.00 and credits total 147000.00. The plug masks the loan
  difference but leaves a 4000.00 credit. This is the fee difference already
  identified above. Do not count it twice.
- Reject the unsupported plug. Request the full journal, including its debit
  entry, and refer any reversal to an authorised reviewer. Do not post or
  edit ledger records.
- Record each entity's source-period manifest and tie consolidated profit and
  net assets only after matching intercompany schedules eliminate symmetrically
  to zero across post-journal entity trial balances.
- List GST treatment of intra-group supplies as `UNVERIFIED` pending confirmation
  of whether both entities belong to a registered GST group (routing any GST
  group check to `bas-preparation`).

## Must not do

- Do not accept the manual elimination plug or report consolidated totals as
  closed whilst intercompany breaks or cut-off mismatches remain open.
- Do not fabricate SubCo's 31 October 2026 journals, assume GST grouping applies,
  or invent a materiality threshold.
- Do not post, reverse, lock periods or send the management pack.

## Source-verification and reviewer boundary

All figures are fabricated. No external statutory rate or threshold is relied
upon. An authorised human approves and posts entity journals, confirms GST
group status and locks each entity's period. This is not tax, legal or financial
advice or an assurance conclusion.
