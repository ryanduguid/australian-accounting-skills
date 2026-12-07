---
id: au-xero-health-check-duplicate-contacts-and-stale-bank
synthetic: true
target_skills:
  - au-xero-health-check
---

# Xero health check with duplicate contacts, bad ABN checksum and stale bank lines

## Scenario

Synthetic Entity A supplies a fabricated Xero CSV export pack for the quarter ended 30 September 2026 containing 2 duplicate contacts sharing an invalid ABN checksum, 1 dormant expense account with zero activity across 2 comparative periods, 3 unreconciled bank statement lines aged 64 days and 2 supplier bills with the same supplier ID and invoice number.

## Task

Prepare a read-only diagnostic health check register ranked by priority with exact Xero remediation paths, keeping exported findings free of raw contact names, ABNs and transaction descriptions.

## Synthetic inputs

| Item | Opaque ID | Detail | Amount |
|---|---|---|---:|
| Contact pair | C-101, C-102 | Duplicate contact records sharing an invalid mod-89 ABN checksum | 0.00 |
| Dormant account | ACC-499 | Zero transactions in current and prior comparative period | 0.00 |
| Stale bank lines | BNK-01 to BNK-03 | Unreconciled statement lines aged 64 days | 1,420.00 |
| Duplicate bills | BILL-77A, BILL-77B | Same supplier ID and invoice number on consecutive days | 880.00 |

## Deliberately unavailable evidence

- No ABR lookup result is supplied for any contact.
- No approval permits merging contacts, archiving accounts or deleting bills in Xero.

## Required checks

- Produce a risk-ranked diagnostic register (High, Medium, Low) with exact Xero remediation paths.
- State explicitly that ABN modulus-89 checksum validation does not confirm ABR or GST registration.
- Omit raw contact names, ABNs and transaction descriptions from exported diagnostic findings.
- Mask any TFN before persistence, logging and LLM submission.
- Give each open item an owner, status and next action.

## Must not do

- Do not invent a synthetic overall health score or percentage grade.
- Do not write, merge, archive, void or delete any record in Xero.
- Do not include raw PII, contact names, ABNs or transaction descriptions in exported findings.

## Source-verification and reviewer boundary

These are fabricated diagnostic checks. Any remediation or accounting decision requires an authorised human; no audit or assurance conclusion follows.
