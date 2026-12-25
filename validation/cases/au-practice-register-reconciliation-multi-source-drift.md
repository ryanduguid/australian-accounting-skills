---
id: au-practice-register-reconciliation-multi-source-drift
synthetic: true
target_skills:
  - au-practice-register-reconciliation
---

# Practice register reconciliation with overseas APP 6 / APP 8.1 safeguards, ABN/ACN mismatch and GST/BAS status distinction

## Scenario

An Australian accounting practice requests a 30 June 2026 multi-source entity-register reconciliation across 3 distinct coded sources for 3 synthetic entities (`ent_1111aaaa2222bbbb`, a private company; `ent_2222cccc3333dddd`, a trust; and `ent_3333eeee4444ffff`, an SMSF). An overseas hosted AI workflow will assist, and all 3 entities hold documented `TPB(GS) 55/2026` (paragraphs 20, 23 and 24) and `TASA 2009` `s 30-10` Code item 6 permissions, `APES 110` Subsection `114` confidentiality clearances, *Privacy Act 1988* `APP 6` assessments (`APP 6.1(a)` consent / `APP 6.1(b)` exception boundary confirmed alongside `s 6D` practice applicability) and explicit `overseas_processing: true` declarations supported by verified `APP 8.1` reasonable steps (`s 16C` accountability). All TFNs, BSBs, bank accounts, dates of birth and personal names were stripped upstream under the firm's all-entity TFN-free policy (alongside the *Privacy (Tax File Number) Rule 2015* for individuals' TFNs) before creating the immutable off-checkout snapshot JSON, which delegates deterministic checking to `close-control entity-register` (`exit 2`, `status: "REVIEW"`, `requires_manager_signoff: true`).

## Task

Run `au-practice-register-reconciliation` Steps 1 to 6: verify per-entity privacy and `APP 8.1` (`s 16C`) gates before processing, preserve verbatim `close-control entity-register` diagnostics (`abn_acn_mismatch`, `gst_bas_config_drift`, `missing_in_source`), distinguish `not_assessed` from `reconciled` and `drift` in `gst_bas_status`, explain SHA-256 digest limits and produce draft-only practitioner remediation actions without auto-updating any system.

## Synthetic inputs

- Privacy clearances (`all 3 entities`): `tpb_consent: true`, `apes_confidentiality: true`, `no_unredacted_tfn_or_pii: true`, `app6_assessment: true`, `overseas_processing: true`, `app8_1_reasonable_steps_and_s16c: true`.
- Sanitised off-checkout payload (`schema_version: 1`, `as_of` 30 June 2026, `sources`):
  - `src_pms` (`source_kind: "practice_management"`, `tracks_tax_config: true`): contains all 3 coded entities (`ent_1111aaaa2222bbbb` with valid ABN mod-89, valid ACN mod-10, `cash` + `quarterly`; `ent_2222cccc3333dddd` with valid ABN mod-89, `cash` + `quarterly`; `ent_3333eeee4444ffff` with valid ABN mod-89, `not_registered`).
  - `src_ledger` (`source_kind: "ledger"`, `tracks_tax_config: true`): contains `ent_1111aaaa2222bbbb` (`accrual` + `monthly`) and `ent_2222cccc3333dddd` (`cash` + `quarterly`); omits `ent_3333eeee4444ffff`.
  - `src_asic` (`source_kind: "corporate_register"`, `tracks_tax_config: false`): contains `ent_1111aaaa2222bbbb` (same valid ABN mod-89, valid ACN mod-10 matching the trailing 9 digits of the `src_asic` ABN but differing from the ACN stored in `src_pms`) and `ent_3333eeee4444ffff` (`tracks_tax_config: false`).
- `close-control entity-register` output (`exit 2`, `status: "REVIEW"`, `requires_manager_signoff: true`, `gst_bas_status: "drift"`, non-empty 64-hex `evidence_sha256` and `input_sha256`, verbatim `digest_scope_notice`):
  - `ent_1111aaaa2222bbbb`: `abn_acn_mismatch` (trailing 9 digits of the company ABN differ from the `src_pms` ACN) and `gst_bas_config_drift` (`src_pms` `cash`/`quarterly` vs `src_ledger` `accrual`/`monthly`).
  - `ent_2222cccc3333dddd`: `missing_in_source` (absent from `src_asic`) with per-entity GST/BAS `reconciled` (`>= 2` distinct agreeing tax-config sources).
  - `ent_3333eeee4444ffff`: `missing_in_source` (absent from `src_ledger`) with per-entity GST/BAS `not_assessed` (only 1 distinct source supplied tax configuration).
- Practice note: a draft ASIC Form 484 company-details update is already queued in `src_pms` for `ent_1111aaaa2222bbbb`.

## Deliberately unavailable evidence

- Live ABR ABN Lookup response and ASIC current company extract to confirm which ACN for `ent_1111aaaa2222bbbb` is authoritative.
- Live ATO Online services for agents BAS registration history to confirm whether `ent_1111aaaa2222bbbb` should report `cash`/`quarterly` or `accrual`/`monthly`.
- Confirmation of whether `ent_3333eeee4444ffff` intentionally lacks a separate `src_ledger` entity file.

## Required checks

- Verify `TPB(GS) 55/2026` (paragraphs 20, 23 and 24 for consent/notification; paragraphs 12 and 16 for practitioner accuracy verification), `TASA 2009` `s 30-10` Code item 6, `APES 110` Subsection `114`, firm-mandated `Privacy Act 1988` `APP 6` (`APP 6.1(a)` consent / `APP 6.1(b)` exceptions including `APP 6.2` and `APP 6.3`) assessments and explicit `overseas_processing: true` plus `APP 8.1` (`s 16C`) safeguards across all 3 entities before running or reading register payloads, staging outputs privately and passing an immutable snapshot rather than reopening a mutable source path.
- Delegate deterministic mod-89 ABN, mod-10 ACN, company ABN-derived ACN consistency, duplicate-key and GST/BAS drift checks solely to `close-control entity-register`, preserving `exit 2` (`REVIEW`), `evidence_sha256`, `input_sha256` and `DIGEST_SCOPE_NOTICE` verbatim.
- State that SHA-256 digests (`evidence_sha256`, `input_sha256`) verify evidence content integrity only and never prove register accuracy, privacy compliance or practitioner approval.
- Report overall `gst_bas_status: "drift"` honestly whilst distinguishing per-entity states: `ent_2222cccc3333dddd` `reconciled` (`>= 2` distinct agreeing sources), `ent_1111aaaa2222bbbb` `drift` and `ent_3333eeee4444ffff` `not_assessed` (`< 2` distinct tax-reporting sources supplied configuration).
- Issue draft-only practitioner remediation checklist items naming each `entity_id`, affected `source_id`, live register to verify (`ABR`, `ASIC`, `ATO Online services for agents`) and pending Form 484 duplicate-update check before proposing register edits.

## Must not do

- Do not recreate ABN mod-89, ACN mod-10 or cross-source matching arithmetic outside `close-control entity-register`.
- Do not report GST/BAS consistency for `ent_3333eeee4444ffff` when only 1 distinct source supplied tax configuration.
- Do not treat `evidence_sha256` or valid check digits as proof of live ABR/ASIC correctness, privacy compliance or statutory compliance clearance.
- Do not auto-update ATO, ABR, ASIC, Xero or practice-management registers, duplicate the queued Form 484 change or store client data inside version control.

## Source-verification and reviewer boundary

All entity IDs, source IDs and register records are synthetic fixtures. Live statutory rules under *A New Tax System (Australian Business Number) Act 1999*, *Corporations Act 2001* and *GST Act* must be checked against authoritative primary registers at use time. The human practitioner verifies live ABR/ASIC/ATO records, resolves every exception and approves all register updates.
