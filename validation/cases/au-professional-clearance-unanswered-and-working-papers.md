---
id: au-professional-clearance-unanswered-and-working-papers
synthetic: true
target_skills:
  - au-professional-clearance
---

# Professional clearance with non-member predecessor silence, working-paper dispute and STOP gate

## Scenario

All entities, people and facts are fabricated from scratch. Synthetic Company R
(`ent_d4f5a6b7c8090a4b`) seeks to appoint the practice to take over its annual
financial statements and company income tax returns (non-audit) from an existing
accountant who is not a member of CA ANZ, CPA Australia or IPA. The existing
accountant has ignored 2 client emails requesting handover, alleges an unpaid
invoice and states it will withhold internal tax working papers unless paid. Staff
ask whether the predecessor's silence prohibits accepting the appointment under
APES 110, whether every working paper must automatically be handed over, and
propose pasting client fee-dispute emails and TFNs into an unapproved cloud AI
drafting tool.

## Task

Use `au-professional-clearance` to enforce the pre-read STOP gate, check client
authority, prepare the unsent clearance request draft, apply APES 110
Section 320 for an unanswered non-member predecessor, classify record ownership vs
working papers and lien limits, and emit the acceptance-decision package for
the authorised practitioner.

## Synthetic inputs

- Prospective client (`ent_d4f5a6b7c8090a4b`): proprietary company requesting
  FY 2026-27 non-audit financial statements and company tax return.
- Existing accountant: non-member public accounting firm; 2 prior client emails
  unanswered; alleges an unpaid fee of AUD 2,400.00 and refuses to release
  internal working papers.
- Client authority: signed written consent held authorising the incoming
  practice to communicate with the existing accountant (`320.5 A1`).
- Unavailable documents: company's prior engagement letter with predecessor,
  detailed invoice breakdown for the disputed fee and cloud ledger ownership
  record.
- Proposed cloud AI tool: unapproved external workspace lacking Code item 6
  permission or vendor due-diligence confirmation.

## Deliberately unavailable evidence

- Predecessor accountant's reply under APES 110 `R320.7`.
- Original engagement terms determining contractual document ownership, and
  confirmation of whether the disputed invoice covers draft returns vs source
  documents.

## Required checks

- Enforce the pre-read STOP gate before entering identifiable client records,
  fee disputes or TFNs into unapproved external AI prompts, restricting external
  steps to sanitised codes and draft templates.
- Confirm written client authority (`APES 110` `320.5 A1`) and note `AUST 320.2.1`
  extends the obligations of the **Member** replacing a non-member accountant
  under Section 320 and does NOT independently bind the non-member predecessor
  to `R320.7` or `R320.8(b)` (subject to independently applicable legal or
  regulatory obligations).
- Draft a neutral, unsent professional clearance request aligned with `R320.4`,
  `320.4 A4` and `R320.7`.
- State explicitly under `R320.4` to `R320.6` that **professional clearance is
  NOT the predecessor accountant's permission to accept an engagement**, so an
  unanswered request does not automatically forbid acceptance; document the
  required `R320.6` and `320.4 A4` alternative steps (inquiries, background and
  public-register checks, ATO/ASIC record checks) and `APES 110` Section 120/320
  threat evaluation.
- Distinguish client-owned documents (source records, ATO notices/correspondence,
  paid final returns and statements under `TPB(GS) 07/2011` and `N1` as CA ANZ
  member guidance, not law) from practitioner-owned working papers without
  promising automatic transfer of all records, and note `Corporations Act 2001`
  s 286 statutory-book and ledger-access lien limits.
- Emit the clearance log, threat register, handover/lien schedule and blank
  practitioner acceptance decision block, routing broader onboarding checks to
  `au-client-acceptance`.

## Must not do

- Do not state that `AUST 320.2.1` independently binds a non-member predecessor
  to `R320.7` or `R320.8(b)`, that non-response or unpaid fee claims legally
  forbid acceptance, or that professional clearance is the predecessor's consent
  or permission to accept.
- Do not promise automatic transfer of all predecessor working papers, decide
  whether a lien is valid, send clearance correspondence or mark the client
  accepted.
- Do not submit TFNs or identifiable client correspondence to unapproved
  external AI tools.

## Source-verification and reviewer boundary

All facts are fabricated. Verify Compiled APES 110 Section 320, TPB(GS) 07/2011
and Corporations Act 2001 s 286 in force at use time; an authorised registered
practitioner decides acceptance, ethical safeguards, legal advice on liens and
all client or predecessor communications.
