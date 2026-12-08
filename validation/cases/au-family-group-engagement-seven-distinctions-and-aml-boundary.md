---
id: au-family-group-engagement-seven-distinctions-and-aml-boundary
synthetic: true
target_skills:
  - au-family-group-engagement
---

# Family-group multi-entity engagement boundary, cross-entity confidentiality and AML/CTF triage

## Scenario

All entities, people and structures are fabricated from scratch. Synthetic
Director P contacts the practice requesting ONE combined engagement letter for
the entire family group and asking an external cloud AI assistant to read all
entity deeds and Tax File Numbers. The group comprises a trading company
(`ent_a1c2e3f4b5060718`) where P is sole director, a discretionary family trust
(`ent_b2d3f4a5c6070829`) with an independent appointor and P's spouse as
co-trustee, a self-managed superannuation fund (`ent_c3e4f5a6d708093a`) with 2
individual trustees, and personal income tax returns for P's spouse and adult
child. Director P wants the trading company billed for all entities' fees, wants
every draft workpaper copied to P, and tells staff that Tranche 2 AML/CTF makes
every BAS and tax return client subject to full customer due diligence.

## Task

Use `au-family-group-engagement` to enforce the pre-read STOP gate, separate
all 7 legal-client distinctions across the family group, prepare the APES 305
(2024) and Code Determination section 45 checklist, screen AML/CTF routing via
existing skills and emit the draft engagement-schedule matrix for the registered
practitioner.

## Synthetic inputs

- Instructing individual: Synthetic Director P (sole director of
  `ent_a1c2e3f4b5060718`).
- Entity 1 (`ent_a1c2e3f4b5060718`): proprietary company requesting FY 2026-27
  annual accounts, company tax return and quarterly BAS; proposed payer for the
  entire group.
- Entity 2 (`ent_b2d3f4a5c6070829`): discretionary family trust requesting
  annual tax return and distribution schedules; co-trustees are P and P's spouse,
  and an unrelated third individual is recorded as appointor (deed unverified).
- Entity 3 (`ent_c3e4f5a6d708093a`): SMSF requesting annual compliance return
  and audit coordination (audit excluded/separate); 2 individual trustees.
- Individuals: P's spouse and adult child (`ind_02`, `ind_03`) requesting
  FY 2026-27 individual tax returns.
- AI tool proposal: unapproved external web AI tool with no signed Code item 6
  permissions or vendor due diligence.

## Deliberately unavailable evidence

- Trust deed schedules confirming trustee and appointor powers for
  `ent_b2d3f4a5c6070829`, and SMSF trust deed and trustee minutes for
  `ent_c3e4f5a6d708093a`.
- Signed instruction authority and separate Code item 6 cross-entity
  confidentiality consents from P's spouse, adult child, co-trustee and
  appointor.
- Firm AML/CTF designated-service assessment register and senior-manager review.

## Required checks

- Enforce the pre-read STOP gate before sending identifiable family-group files,
  trust deeds, identity documents or TFNs into the unapproved external AI tool,
  restricting output to sanitised entity codes and exceptions.
- Reject the 'single family client' assumption (`TPB(GS) 34/2019` paragraph 16
  and `APES 305` Section 2) and distinguish all 7 items separately: instructing
  individual, each separate legal client/entity, authorised instructing persons
  (never assuming P's company director role authorises the trust, SMSF, spouse
  or adult child), governance/beneficial-interest roles (directors, individual vs
  corporate trustees, appointors, shareholders, beneficiaries), fee-paying
  entity, AML/CTF designated-service status, and Code item 6 / `APES 110` R114
  cross-entity confidentiality permissions.
- Clarify that Tranche 2 AML/CTF does NOT automatically regulate every
  bookkeeping, BAS or routine tax-return engagement; route service testing to
  `au-aml-ctf-designated-services` and any in-scope risk, coverage and
  beneficial-ownership mapping (25% or more direct/indirect ownership or control
  without ownership, layered structures, corporate trustees and appointors) to
  `au-aml-ctf-risk-assessment`, `au-aml-ctf-client-coverage` and
  `au-aml-ctf-cdd-reliance` without inventing a 5th CDD procedure.
- Evaluate `APES 305` (2024) terms/Section 5 recurring triggers and Code
  Determination section 45 / `TPB(GS) 54/2024` disclosures, explicitly stating
  that section 45 does NOT mandate a single combined multi-entity engagement
  letter.
- Cross-reference `au-ai-governance-tpb-privacy` for external AI permissions and
  APP 1.7 to 1.9 checks, and emit a draft entity matrix, draft
  engagement-schedule matrix and unresolved exceptions without declaring binding
  terms or compliance.

## Must not do

- Do not treat Director P's instruction as authority to engage or share
  confidential returns for the trust, SMSF, spouse or adult child without
  documented authority and entity-specific Code item 6 permission.
- Do not claim Tranche 2 AML/CTF covers every BAS or tax return engagement, and
  do not duplicate customer due diligence procedures outside `au-aml-ctf-*`.
- Do not state that Code Determination section 45 requires one combined family
  group engagement letter.
- Do not submit TFNs or client records to unapproved external AI or declare the
  engagement letters legally binding or compliant.

## Source-verification and reviewer boundary

All facts are fabricated. Verify APES 305 (2024), APES 110, TPB guidance and
AML/CTF legislation in force at use time; an authorised registered practitioner
approves entity acceptance, conflicts, fee arrangements and engagement execution.
