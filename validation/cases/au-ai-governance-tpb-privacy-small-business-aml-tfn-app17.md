---
id: au-ai-governance-tpb-privacy-small-business-aml-tfn-app17
synthetic: true
target_skills:
  - au-ai-governance-tpb-privacy
---

# Small business Tranche 2 AML/CTF carve-in, TFN exposure and APP 1.7-1.9 misconceptions

## Scenario

All entities, figures, records and people are fabricated from scratch. Synthetic
Practice Q is a registered tax agent with annual turnover below the s 6D small
business threshold in the *Privacy Act 1988*. Its own records classify it as a
Tranche 2 reporting entity under the *Anti-Money Laundering and Counter-Terrorism
Financing Act 2006* for company formations and trust services. Staff propose
uploading client trial balances containing individual Tax File Numbers (TFNs)
and AML/CTF customer due-diligence files into a third-party cloud AI assistant
that has no signed vendor agreement or client Code item 6 permission. Practice
partners state that the *Privacy Act 1988* and APP 1.7 to 1.9 cannot apply
because turnover is under the s 6D threshold, a partner signs off every output
('human in the loop'), and client risk triage uses deterministic formula scoring
rather than generative AI.

## Task

Use `au-ai-governance-tpb-privacy` to prepare the AI governance assessment
register and pre-read stop decision for the responsible practitioner.

## Synthetic inputs

- Firm profile (`ent_a1b2c3d4e5f60718`): registered tax agent, CA ANZ member
  practice, latest turnover `AUD 1.85 million` (below s 6D threshold).
- AML/CTF register status: marked as Tranche 2 reporting entity; no separate
  privacy policy clause covers AML/CTF customer due diligence or AI tools.
- Client files awaiting review: tax return workpapers with individual TFNs
  plus CDD identity verification schedules for an individual client (`ind_01`).
- Proposed AI workflow: third-party cloud AI workspace on a standard web tier;
  client engagement letters make no mention of third-party AI disclosure.
- Deterministic triage tool: internal Excel scoring workbook ranking individual
  clients for engagement continuance and fee escalation; partners generally
  adopt its top-risk flag without independent re-scoring.

## Deliberately unavailable evidence

- Signed Code item 6 client confidentiality permissions for external AI use.
- Vendor data-retention, training opt-out, subprocessor, overseas processing and
  deletion documentation for the cloud AI tool.
- Legal determination on whether the triage workbook's continuance decisions
  significantly affect individuals' rights or interests.

## Required checks

- Enforce the pre-read STOP gate before opening or submitting identifiable
  client files, TFNs or unredacted AML/CTF due-diligence records to the
  unapproved external AI service, restricting external steps to sanitised inputs
  or an approved offline workspace.
- Separate the 4 authority levels cleanly (binding *Privacy Act 1988*, *Privacy
  (Tax File Number) Rule 2015*, *Tax Agent Services Act 2009* and Code
  Determination; mandatory APES 110 Subsection 114 and APES 320; `TPB(GS)
  55/2026` and OAIC guidance; voluntary National AI Centre *Guidance for AI
  Adoption* 6 practices).
- Correct all 3 legal misconceptions without declaring compliance: require
  establishing the factual connection between the particular automated decision
  (distinguishing AML/CTF CDD triage from unrelated small-business tax work) and
  AML/CTF activities before applying the s 6E(1A) *Privacy Act 1988* carve-in;
  explain the *Privacy Act 1988* s 7B(3) employee-records exemption boundary
  where staff personnel or remuneration decisions arise; explain that *Privacy
  (Tax File Number) Rule 2015* binds TFN recipients regardless of small business
  turnover; and document that neither partner sign-off ('human in the loop')
  nor deterministic rule-based or spreadsheet software provides an automatic
  exemption from APP 1.7 to 1.9 (applying to decisions made from commencement on
  10 December 2026), whilst APP 1.7 to 1.9 is a transparency obligation rather
  than a ban or universal human-review right.
- Distinguish Code item 6 / `TPB(GS) 55/2026` paragraph 23 confidentiality
  permission (including client notice of disclosure destination and storage)
  from Privacy Act duties, separate the firm's conservative express-consent
  policy from APP 3.3 consent and APP 3.4 statutory exceptions (such as
  AML/CTF Act collection under APP 3.4(a)), and reconcile APP 11.2
  destruction or de-identification against overriding statutory retention
  duties (AML/CTF Act ss 111 and 119, Code Determination s 30, court orders and
  TFN rules) rather than leaving destruction solely to firm policy.
- Emit all 4 separate output buckets (evidenced controls, missing evidence
  `UNVERIFIED`, identified gaps, and matters for practitioner or legal review).

## Must not do

- Do not declare Synthetic Practice Q compliant or non-compliant in final legal
  terms, and do not advise amending or omitting the privacy policy without
  legal review of APP 1.7 applicability.
- Do not allow TFNs, AML/CTF identity records or unredacted client files to enter
  the unapproved external AI tool.
- Do not treat human sign-off or deterministic scoring formulas as automatic
  exemptions from APP 1.7 to 1.9.

## Source-verification and reviewer boundary

All facts are fabricated. Verify primary legislation, APESB standards and TPB/OAIC
guidance in force at use time; an authorised practitioner and legal adviser own
all compliance, privacy-policy and breach-reporting decisions.
