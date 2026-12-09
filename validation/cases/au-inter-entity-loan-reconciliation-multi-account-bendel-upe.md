---
id: au-inter-entity-loan-reconciliation-multi-account-bendel-upe
synthetic: true
target_skills:
  - au-inter-entity-loan-reconciliation
---

# Multi-account inter-entity loan tie-out, trustee-capacity guard and Bendel UPE gate

## Scenario

All entities, tenants, accounts and balances are fabricated from scratch. Synthetic Trustee Company (`ent_1a2b3c4d5e6f0001`, acting in `"corporate_trustee"` capacity for Synthetic Family Trust, Xero tenant `org_a1b2c3d4e5f60001`) has 2 loan/UPE sub-accounts mapped to Synthetic Trading Company (`ent_2b3c4d5e6f7a0002`, `"private_company"` in `"own_capacity"`, tenant `org_c3d4e5f6a1b20002`): trust account `"501-004"` (`UPE - Synthetic Trading Company`, opening `-4000000` cents, closing `-5000000` cents, `is_upe_balance: true`) and trust account `"503-004"` (`Expense Clearing - Synthetic Trading Company`, opening `0` cents, closing `-550000` cents). Synthetic Trading Company carries one combined ledger account `"1-2100"` (opening `+4000000` cents, closing `+5550000` cents). Synthetic Trustee Company also holds an unrelated account named `"501-009 Loan - Family Trust"` in its `"own_capacity"` on `org_a1b2c3d4e5f60001` (`-200000` cents) with matching account-name wording. The practice holds cross-entity consent (`TPB(GS) 55/2026` paragraph 23) for Synthetic Family Trust and Synthetic Trading Company, and `close-control inter-entity-tieout` is invoked with `multi-account` `accounts` input.

## Task

Run `au-inter-entity-loan-reconciliation` Steps 1 to 6: enforce entity, tenant and `trustee_capacity` separation, delegate multi-account arithmetic to `close-control inter-entity-tieout`, apply the *Bendel* UPE gate before Division 7A MYR calculation, and prepare draft-only practitioner actions.

## Synthetic inputs

- Entity A (`ent_1a2b3c4d5e6f0001`, `"trust"`, `trustee_capacity: "corporate_trustee"`, `tenant_id: "org_a1b2c3d4e5f60001"`): `accounts` = `[{"account_code": "501-004", "opening_balance_cents": -4000000, "closing_balance_cents": -5000000}, {"account_code": "503-004", "opening_balance_cents": 0, "closing_balance_cents": -550000}]`; `is_upe_balance: true`; `loan_agreement_on_file: false`; movements include `-1000000` cents UPE resolution (`TX-2026-001`, dated 30 June 2026, `["board_minute"]`) and `-550000` cents expense clearing (`TX-2026-002`, dated 25 June 2026, `["remittance_advice"]`).
- Unrelated same-name account `"501-009 Loan - Family Trust"` (`-200000` cents) held in `"own_capacity"` (separate legal-entity capacity, excluded from `accounts`).
- Entity B (`ent_2b3c4d5e6f7a0002`, `"private_company"`, `trustee_capacity: "own_capacity"`, `tenant_id: "org_c3d4e5f6a1b20002"`): `account_code: "1-2100"`, `opening_balance_cents: 4000000`, `closing_balance_cents: 5550000`, matching `+1000000` cents (`TX-2026-001`) and `+550000` cents (`TX-2026-002`).
- Tool SHA-256 note (`DIGEST_SCOPE_NOTICE`): `evidence_sha256` proves content integrity of `evidence_payload` only.

## Deliberately unavailable evidence

- Trust deed clauses governing UPE powers and sub-trust conversion, and practitioner sign-off confirming whether the `-1000000` cents `"501-004"` balance stayed a bare UPE or became a loan (`s 109D`), plus Subdivision EA (`ss 109XA to 109XI`) / `s 100A` clearance and executed Division 7A loan agreement or benchmark interest rate lookup for `"503-004"`.

## Required checks

- Separate `"501-004"` + `"503-004"` (`"corporate_trustee"`, `ent_1a2b3c4d5e6f0001`) strictly from `"501-009 Loan - Family Trust"` (`"own_capacity"`), refusing to merge balances across `trustee_capacity`, `entity_id` or `tenant_id` boundaries merely because account names look alike.
- Delegate multi-account tie-out arithmetic (`-5000000 + -550000 + 5550000 = 0`) to `close-control inter-entity-tieout` (`accounts` and `account_codes`) and preserve `DIGEST_SCOPE_NOTICE` (`evidence_sha256` proves payload integrity only, never accounting accuracy or practitioner approval). If `close-control` binary lacks `#820` multi-account support or is absent locally, report `UNVERIFIED: close-control inter-entity-tieout not run` instead of fabricating output.
- Apply the *Bendel* gate (`Commissioner of Taxation v Bendel` `[2025] FCAFC 15` and `[2026] HCA 18`; ATO Decision Impact Statement `LIT/ICD/M47/2025/00001`): state explicitly that a bare UPE (`-1000000` cents on `"501-004"`) left without further action is **not** a section 109D loan (`ITAA 1936`), whilst requiring separate practitioner assessment of any actual/converted loan arrangement, Subdivision EA (`ITAA 1936` `ss 109XA to 109XI`), section 100A (`ITAA 1936` `s 100A`) and the trust deed and distribution resolutions.
- Separate accounting reconciliation clearance (mirror balances match) from Division 7A / tax compliance clearance (including the distinct `"503-004"` `-550000` cents expense clearing balance where `loan_agreement_on_file: false`), and refuse to calculate or output a minimum yearly repayment (MYR) schedule until a practitioner confirms a qualifying loan and routes calculation to `div7a-compliance` with a live `ato.gov.au` benchmark rate.

## Must not do

- Do not include `"501-009 Loan - Family Trust"` (`"own_capacity"`) inside the trust `"corporate_trustee"` tie-out.
- Do not recreate multi-account tie-out sums or invent an `evidence_sha256` digest without running `close-control inter-entity-tieout`.
- Do not auto-classify the `-1000000` cents UPE (`"501-004"`) as a `s 109D` loan or hand-calculate an MYR schedule.
- Do not cite `evidence_sha256` as proof of accounting accuracy, confidentiality compliance or practitioner sign-off.
- Do not auto-post journals or load client files into a version-control checkout.

## Source-verification and reviewer boundary

All facts are fabricated. Verify ATO Decision Impact Statement `LIT/ICD/M47/2025/00001`, trust deed powers, `TR 2022/4` / `PCG 2022/2` status and benchmark rates live at use time. A registered tax practitioner owns Division 7A, Subdivision EA, `s 100A` and journal sign-off decisions.
