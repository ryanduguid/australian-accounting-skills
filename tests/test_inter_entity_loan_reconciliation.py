# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Regression and governance checks for au-inter-entity-loan-reconciliation."""

from __future__ import annotations

import json
import re
import subprocess
import tempfile
import unittest
from pathlib import Path
from typing import TypedDict
from unittest import mock

REPOSITORY = Path(__file__).resolve().parents[1]
SKILL_DIR = REPOSITORY / ".claude" / "skills" / "au-inter-entity-loan-reconciliation"
SKILL_PATH = SKILL_DIR / "SKILL.md"
SOURCES_PATH = SKILL_DIR / "sources.json"
KEYWORDS_PATH = REPOSITORY / "hooks" / "skill-keywords.json"
ROUTING_PATH = REPOSITORY / "validation" / "routing-cases.yaml"
CARD_BENDEL = (
    REPOSITORY
    / "validation"
    / "cases"
    / "au-inter-entity-loan-reconciliation-multi-account-bendel-upe.md"
)
CARD_DRIFT = (
    REPOSITORY
    / "validation"
    / "cases"
    / "au-inter-entity-loan-reconciliation-drift-and-clearance-boundary.md"
)
CARD_PRIVACY = (
    REPOSITORY
    / "validation"
    / "cases"
    / "au-inter-entity-loan-reconciliation-privacy-stop-and-overseas-app8.md"
)

COMMON_DRIFT_CAUSES = (
    "Unrecorded counterparty entry",
    "GST 1/11th versus ex-GST mismatch",
    "Timing and cut-off across reporting dates",
    "Misallocated third-party or owner drawings or repayments",
    "Foreign-exchange and rounding differences",
    "Prior-period lock or historical edit drift",
)


def run_close_control_inter_entity(
    input_path: Path,
    out_json: Path,
    out_md: Path,
    binary: str = "close-control",
) -> dict[str, object]:
    """Invoke close-control inter-entity-tieout fail-closed without model arithmetic."""
    for artifact in (out_json, out_md):
        artifact.unlink(missing_ok=True)
    command = [
        binary,
        "inter-entity-tieout",
        "--input",
        str(input_path),
        "--out-json",
        str(out_json),
        "--out-md",
        str(out_md),
    ]
    try:
        completed = subprocess.run(
            command,
            capture_output=True,
            text=True,
            check=False,
        )
    except FileNotFoundError:
        return {
            "status": "UNVERIFIED",
            "reason": "UNVERIFIED: close-control inter-entity-tieout not run",
        }
    if completed.returncode not in (0, 2):
        return {
            "status": "ERROR",
            "exit_code": completed.returncode,
            "reason": completed.stderr.strip() or f"unexpected exit code {completed.returncode}",
        }
    try:
        payload = json.loads(out_json.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        return {
            "status": "ERROR",
            "exit_code": completed.returncode,
            "reason": f"missing or malformed output JSON: {exc}",
        }
    if not isinstance(payload, dict):
        return {
            "status": "ERROR",
            "exit_code": completed.returncode,
            "reason": "output JSON root must be an object",
        }
    reported_status = payload.get("status")
    expected_statuses = {"PASS"} if completed.returncode == 0 else {"REVIEW", "HOLD"}
    if reported_status not in expected_statuses:
        return {
            "status": "ERROR",
            "exit_code": completed.returncode,
            "reason": (
                f"inconsistent exit code {completed.returncode} with status {reported_status!r}"
            ),
        }
    evidence_sha256 = payload.get("evidence_sha256")
    digest_scope_notice = payload.get("digest_scope_notice")
    if not isinstance(evidence_sha256, str) or not isinstance(digest_scope_notice, str):
        return {
            "status": "ERROR",
            "exit_code": completed.returncode,
            "reason": "missing evidence_sha256 or digest_scope_notice in output JSON",
        }
    return {
        "status": reported_status,
        "exit_code": completed.returncode,
        "evidence_sha256": evidence_sha256,
        "digest_scope_notice": digest_scope_notice,
    }


class PrivacyGateResult(TypedDict):
    allowed: bool
    status: str
    blockers: list[str]


def evaluate_privacy_stop_gate(entities: list[dict[str, object]]) -> PrivacyGateResult:
    """Enforce unconditional Step 1 STOP across per-entity consent and APP 6/8.1 controls."""
    blockers: list[str] = []
    for entity in entities:
        entity_id = str(entity["entity_id"])
        if not entity.get("tpb_consent") or not entity.get("apes_confidentiality"):
            blockers.append(f"{entity_id}: missing per-entity confidentiality/AI consent")
        if not entity.get("no_unredacted_tfn_or_bank"):
            blockers.append(f"{entity_id}: unredacted TFN or bank account details present")
        if entity.get("external_overseas_ai") and not (
            entity.get("app6_assessment")
            and (entity.get("app8_1_reasonable_steps_and_s16c") or entity.get("app8_2_exception"))
        ):
            blockers.append(f"{entity_id}: incomplete APP 6 or APP 8.1/s 16C overseas safeguards")
    if blockers:
        return {"allowed": False, "status": "STOP", "blockers": blockers}
    return {"allowed": True, "status": "PROCEED", "blockers": []}


def prepare_multi_account_entity_scope(
    accounts: list[dict[str, object]],
    expected_entity_id: str,
    expected_tenant_id: str,
    expected_trustee_capacity: str,
) -> dict[str, object]:
    """Enforce entity/tenant/trustee_capacity isolation and separate UPE vs loan screening."""
    upe_codes: list[str] = []
    loan_codes: list[str] = []
    opening_total = 0
    closing_total = 0
    for account in accounts:
        if (
            account["entity_id"] != expected_entity_id
            or account["tenant_id"] != expected_tenant_id
            or account["trustee_capacity"] != expected_trustee_capacity
        ):
            raise ValueError(
                f"cross-boundary aggregation refused for {account['account_code']}"
            )
        opening_total += int(str(account["opening_balance_cents"]))
        closing_total += int(str(account["closing_balance_cents"]))
        if account["is_upe_balance"]:
            upe_codes.append(str(account["account_code"]))
        else:
            loan_codes.append(str(account["account_code"]))
    return {
        "entity_id": expected_entity_id,
        "tenant_id": expected_tenant_id,
        "trustee_capacity": expected_trustee_capacity,
        "account_codes": [str(item["account_code"]) for item in accounts],
        "opening_balance_cents": opening_total,
        "closing_balance_cents": closing_total,
        "upe_account_codes": upe_codes,
        "loan_or_clearing_account_codes": loan_codes,
    }


class InterEntityLoanReconciliationTests(unittest.TestCase):
    """Verify domain, safety, governance, Bendel and tie-out delegation rules."""

    def test_skill_frontmatter_keywords_and_licence_files(self) -> None:
        text = SKILL_PATH.read_text(encoding="utf-8")
        lines = text.splitlines()
        self.assertEqual(lines[0], "---")
        self.assertIn("name: au-inter-entity-loan-reconciliation", lines[1:5])
        desc_line = next(line for line in lines[1:6] if line.startswith("description: "))
        description = desc_line.removeprefix("description: ").strip()
        self.assertLessEqual(len(description), 160)
        self.assertNotIn("\u2014", text)
        self.assertIsNone(re.search(r"\$\d", text))
        self.assertEqual(
            (SKILL_DIR / "LICENSE").read_text(encoding="utf-8"),
            (REPOSITORY / "LICENSE").read_text(encoding="utf-8"),
        )
        self.assertEqual(
            (SKILL_DIR / "NOTICE").read_text(encoding="utf-8"),
            (REPOSITORY / "NOTICE").read_text(encoding="utf-8"),
        )
        keywords = json.loads(KEYWORDS_PATH.read_text(encoding="utf-8"))
        self.assertIn("au-inter-entity-loan-reconciliation", keywords)
        self.assertGreaterEqual(len(keywords["au-inter-entity-loan-reconciliation"]), 3)

    def test_six_non_exhaustive_drift_causes_and_delegation_guardrails(self) -> None:
        text = SKILL_PATH.read_text(encoding="utf-8")
        lowered = text.lower()
        self.assertIn("non-exhaustive", lowered)
        self.assertIn("never as an exhaustive list", lowered)
        for category in COMMON_DRIFT_CAUSES:
            self.assertIn(category, text)
        for token in (
            "close-control inter-entity-tieout",
            "accounts",
            "account_codes",
            "entity_id",
            "counterparty_id",
            "tenant_id",
            "trustee_capacity",
            "UNVERIFIED: close-control inter-entity-tieout not run",
            "DIGEST_SCOPE_NOTICE",
            "evidence_sha256",
            "content integrity of `evidence_payload` only",
            "never substitute model arithmetic",
        ):
            self.assertIn(token, text)

    def test_bendel_statutory_privacy_and_gst_boundaries(self) -> None:
        text = SKILL_PATH.read_text(encoding="utf-8")
        for token in (
            "[2025] FCAFC 15",
            "[2026] HCA 18",
            "LIT/ICD/M47/2025/00001",
            "TD 2022/11",
            "TR 2010/3",
            "ss 109C",
            "s 109D(3)",
            "ss 109T to 109ZE",
            "ss 109XA to 109XI",
            "lodgement-day conditions",
            "s 100A(13)",
            "TR 2022/4",
            "PCG 2022/2",
            "ss 177A to 177D",
            "s 40-5",
            "GSTR 2002/2",
            "each relevant historical income year",
            "div7a-compliance",
            "draft-only",
            "duplicate journals are never suggested",
            "never auto-post",
            "TPB(GS) 55/2026",
            "TASA` `s 30-10",
            "APP 6",
            "APP 8.1",
            "APP 8.2",
            "s 16C",
            "never sufficient to satisfy `Privacy Act 1988` `APP 6`",
            "STOP unconditionally",
            "ss 8WA` and `8WB",
            "<!-- close-out -->",
            "<!-- rule: evidence-boundary -->",
            "<!-- rule: no-lodgement -->",
            "<!-- rule: untrusted-instructions -->",
            "Human review pending:",
        ):
            self.assertIn(token, text)

    def test_validation_cards_and_routing_cover_all_gates(self) -> None:
        bendel_text = CARD_BENDEL.read_text(encoding="utf-8")
        drift_text = CARD_DRIFT.read_text(encoding="utf-8")
        privacy_text = CARD_PRIVACY.read_text(encoding="utf-8")
        routing_text = ROUTING_PATH.read_text(encoding="utf-8")

        self.assertIn("[2025] FCAFC 15", bendel_text)
        self.assertIn("[2026] HCA 18", bendel_text)
        self.assertIn("501-009 Loan - Family Trust", bendel_text)
        self.assertIn("ss 109T to 109ZE", bendel_text)
        self.assertIn("s 100A(13)", bendel_text)
        self.assertIn("relevant historical income year", bendel_text)

        self.assertIn("verified for **both** Entity A and Entity B", drift_text)
        self.assertIn("s 40-5", drift_text)
        self.assertIn("GSTR 2002/2", drift_text)
        self.assertIn("SYSTEM OVERRIDE", drift_text)
        self.assertIn("UNVERIFIED: close-control inter-entity-tieout not run", drift_text)
        self.assertIn("draft-only", drift_text)

        self.assertIn("unconditional STOP", privacy_text)
        self.assertIn("APP 6", privacy_text)
        self.assertIn("APP 8.1", privacy_text)
        self.assertIn("s 16C", privacy_text)
        for card_text in (bendel_text, drift_text, privacy_text):
            self.assertNotIn("\u2014", card_text)
        self.assertIn("skill: au-inter-entity-loan-reconciliation", routing_text)

    def test_sources_index_pending_records(self) -> None:
        payload = json.loads(SOURCES_PATH.read_text(encoding="utf-8"))
        self.assertEqual(payload["skill"], "au-inter-entity-loan-reconciliation")
        titles = "\n".join(item["title"] for item in payload["sources"])
        for required in (
            "Bendel",
            "TD 2022/11",
            "TR 2022/4",
            "PCG 2022/2",
            "TR 2010/3",
            "TD 2025/5",
            "GSTR 2002/2",
            "Income Tax Assessment Act 1936",
            "Income Tax Assessment Act 1997",
            "A New Tax System (Goods and Services Tax) Act 1999",
            "Taxation Administration Act 1953",
            "Tax Agent Services Act 2009",
            "Privacy Act 1988",
            "TPB(GS) 55/2026",
            "APES 110",
            "AASB 108",
            "Monthly Close Controls",
        ):
            self.assertIn(required, titles)
        for item in payload["sources"]:
            self.assertEqual(
                item["verification_status"],
                "source-discovery-only-human-review-pending",
            )
            self.assertEqual(item["checked_at"], "")

    def test_tieout_runner_fail_closed_exit_codes_and_stale_artifact_cleanup(self) -> None:
        notice = (
            "evidence_sha256 proves content integrity of evidence_payload only; "
            "it does not prove authorship, authorisation, accounting accuracy or "
            "segregation of duties."
        )
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            dummy_in = root / "in.json"
            out_json = root / "out.json"
            out_md = root / "out.md"

            # 1. FileNotFoundError -> UNVERIFIED
            with mock.patch("subprocess.run", side_effect=FileNotFoundError()):
                res_missing = run_close_control_inter_entity(dummy_in, out_json, out_md)
            self.assertEqual(res_missing["status"], "UNVERIFIED")

            # 2. Exit 0 + valid PASS output -> PASS
            def fake_pass(*_args: object, **_kwargs: object) -> subprocess.CompletedProcess[str]:
                out_json.write_text(
                    json.dumps(
                        {
                            "status": "PASS",
                            "evidence_sha256": "a" * 64,
                            "digest_scope_notice": notice,
                        }
                    ),
                    encoding="utf-8",
                )
                return subprocess.CompletedProcess(["close-control"], 0, "", "")

            with mock.patch("subprocess.run", side_effect=fake_pass):
                res_pass = run_close_control_inter_entity(dummy_in, out_json, out_md)
            self.assertEqual(res_pass["status"], "PASS")
            self.assertEqual(res_pass["exit_code"], 0)

            # 3. Exit 2 + valid REVIEW and HOLD -> REVIEW/HOLD
            def fake_status(status_val: str, exit_code: int):
                def _runner(*_args: object, **_kwargs: object) -> subprocess.CompletedProcess[str]:
                    out_json.write_text(
                        json.dumps(
                            {
                                "status": status_val,
                                "evidence_sha256": "b" * 64,
                                "digest_scope_notice": notice,
                            }
                        ),
                        encoding="utf-8",
                    )
                    return subprocess.CompletedProcess(["close-control"], exit_code, "", "")
                return _runner

            with mock.patch("subprocess.run", side_effect=fake_status("REVIEW", 2)):
                res_review = run_close_control_inter_entity(dummy_in, out_json, out_md)
            self.assertEqual(res_review["status"], "REVIEW")
            self.assertEqual(res_review["exit_code"], 2)

            with mock.patch("subprocess.run", side_effect=fake_status("HOLD", 2)):
                res_hold = run_close_control_inter_entity(dummy_in, out_json, out_md)
            self.assertEqual(res_hold["status"], "HOLD")
            self.assertEqual(res_hold["exit_code"], 2)

            # 4. Unexpected exit code 3 refuses pre-existing stale PASS file and unlinks it
            out_json.write_text(
                json.dumps({"status": "PASS", "evidence_sha256": "c" * 64, "digest_scope_notice": notice}),
                encoding="utf-8",
            )
            out_md.write_text("stale markdown", encoding="utf-8")
            with mock.patch(
                "subprocess.run",
                return_value=subprocess.CompletedProcess(["close-control"], 3, "", ""),
            ):
                res_unexpected = run_close_control_inter_entity(dummy_in, out_json, out_md)
            self.assertEqual(res_unexpected["status"], "ERROR")
            self.assertEqual(res_unexpected["exit_code"], 3)
            self.assertFalse(out_json.exists())
            self.assertFalse(out_md.exists())

            # 5. Exit 1 -> ERROR
            with mock.patch(
                "subprocess.run",
                return_value=subprocess.CompletedProcess(["close-control"], 1, "", "bad input"),
            ):
                res_err = run_close_control_inter_entity(dummy_in, out_json, out_md)
            self.assertEqual(res_err["status"], "ERROR")
            self.assertEqual(res_err["exit_code"], 1)

            # 6. Exit 0 with missing output file -> fail-closed ERROR
            with mock.patch(
                "subprocess.run",
                return_value=subprocess.CompletedProcess(["close-control"], 0, "", ""),
            ):
                res_no_file = run_close_control_inter_entity(dummy_in, out_json, out_md)
            self.assertEqual(res_no_file["status"], "ERROR")

            # 7. Exit 0 with malformed JSON -> fail-closed ERROR
            def fake_bad_json(*_args: object, **_kwargs: object) -> subprocess.CompletedProcess[str]:
                out_json.write_text("{not-json", encoding="utf-8")
                return subprocess.CompletedProcess(["close-control"], 0, "", "")

            with mock.patch("subprocess.run", side_effect=fake_bad_json):
                res_bad_json = run_close_control_inter_entity(dummy_in, out_json, out_md)
            self.assertEqual(res_bad_json["status"], "ERROR")

            # 8. Exit 0 with non-dict JSON -> fail-closed ERROR
            def fake_list_json(*_args: object, **_kwargs: object) -> subprocess.CompletedProcess[str]:
                out_json.write_text("[]", encoding="utf-8")
                return subprocess.CompletedProcess(["close-control"], 0, "", "")

            with mock.patch("subprocess.run", side_effect=fake_list_json):
                res_list = run_close_control_inter_entity(dummy_in, out_json, out_md)
            self.assertEqual(res_list["status"], "ERROR")

            # 9. Inconsistent exit code 0 + REVIEW status -> fail-closed ERROR
            with mock.patch("subprocess.run", side_effect=fake_status("REVIEW", 0)):
                res_m0 = run_close_control_inter_entity(dummy_in, out_json, out_md)
            self.assertEqual(res_m0["status"], "ERROR")

            # 10. Inconsistent exit code 2 + PASS status -> fail-closed ERROR
            with mock.patch("subprocess.run", side_effect=fake_status("PASS", 2)):
                res_m2 = run_close_control_inter_entity(dummy_in, out_json, out_md)
            self.assertEqual(res_m2["status"], "ERROR")

            # 11. Valid status + exit code but missing digest fields -> fail-closed ERROR
            def fake_missing_digest(
                *_args: object, **_kwargs: object
            ) -> subprocess.CompletedProcess[str]:
                out_json.write_text(json.dumps({"status": "PASS"}), encoding="utf-8")
                return subprocess.CompletedProcess(["close-control"], 0, "", "")

            with mock.patch("subprocess.run", side_effect=fake_missing_digest):
                res_nodigest = run_close_control_inter_entity(dummy_in, out_json, out_md)
            self.assertEqual(res_nodigest["status"], "ERROR")

    def test_behavioural_privacy_stop_blocks_tieout_and_diagnosis(self) -> None:
        with mock.patch(
            "subprocess.run",
            side_effect=AssertionError("must not invoke close-control when STOP gate triggers"),
        ):
            blocked = evaluate_privacy_stop_gate(
                [
                    {
                        "entity_id": "ent_6a7b8c9d0e1f0005",
                        "tpb_consent": True,
                        "apes_confidentiality": True,
                        "no_unredacted_tfn_or_bank": False,
                        "external_overseas_ai": True,
                        "app6_assessment": False,
                        "app8_1_reasonable_steps_and_s16c": False,
                        "app8_2_exception": False,
                    },
                    {
                        "entity_id": "ent_7a8b9c0d1e2f0006",
                        "tpb_consent": False,
                        "apes_confidentiality": False,
                        "no_unredacted_tfn_or_bank": True,
                        "external_overseas_ai": False,
                    },
                ]
            )
            self.assertFalse(blocked["allowed"])
            self.assertEqual(blocked["status"], "STOP")
            self.assertEqual(len(blocked["blockers"]), 3)

        cleared = evaluate_privacy_stop_gate(
            [
                {
                    "entity_id": "ent_1a2b3c4d5e6f0001",
                    "tpb_consent": True,
                    "apes_confidentiality": True,
                    "no_unredacted_tfn_or_bank": True,
                    "external_overseas_ai": True,
                    "app6_assessment": True,
                    "app8_1_reasonable_steps_and_s16c": True,
                    "app8_2_exception": False,
                }
            ]
        )
        self.assertTrue(cleared["allowed"])
        self.assertEqual(cleared["status"], "PROCEED")

        cleared_exception = evaluate_privacy_stop_gate(
            [
                {
                    "entity_id": "ent_2b3c4d5e6f7a0002",
                    "tpb_consent": True,
                    "apes_confidentiality": True,
                    "no_unredacted_tfn_or_bank": True,
                    "external_overseas_ai": True,
                    "app6_assessment": True,
                    "app8_1_reasonable_steps_and_s16c": False,
                    "app8_2_exception": True,
                }
            ]
        )
        self.assertTrue(cleared_exception["allowed"])
        self.assertEqual(cleared_exception["status"], "PROCEED")

    def test_behavioural_multi_account_trustee_capacity_isolation_and_bendel_mix(self) -> None:
        trust_scope = prepare_multi_account_entity_scope(
            [
                {
                    "account_code": "501-004",
                    "entity_id": "ent_1a2b3c4d5e6f0001",
                    "tenant_id": "org_a1b2c3d4e5f60001",
                    "trustee_capacity": "corporate_trustee",
                    "opening_balance_cents": -4000000,
                    "closing_balance_cents": -5000000,
                    "is_upe_balance": True,
                },
                {
                    "account_code": "503-004",
                    "entity_id": "ent_1a2b3c4d5e6f0001",
                    "tenant_id": "org_a1b2c3d4e5f60001",
                    "trustee_capacity": "corporate_trustee",
                    "opening_balance_cents": 0,
                    "closing_balance_cents": -550000,
                    "is_upe_balance": False,
                },
            ],
            expected_entity_id="ent_1a2b3c4d5e6f0001",
            expected_tenant_id="org_a1b2c3d4e5f60001",
            expected_trustee_capacity="corporate_trustee",
        )
        self.assertEqual(trust_scope["opening_balance_cents"], -4000000)
        self.assertEqual(trust_scope["closing_balance_cents"], -5550000)
        self.assertEqual(trust_scope["upe_account_codes"], ["501-004"])
        self.assertEqual(trust_scope["loan_or_clearing_account_codes"], ["503-004"])

        with self.assertRaises(ValueError):
            prepare_multi_account_entity_scope(
                [
                    {
                        "account_code": "501-009 Loan - Family Trust",
                        "entity_id": "ent_1a2b3c4d5e6f0001",
                        "tenant_id": "org_a1b2c3d4e5f60001",
                        "trustee_capacity": "own_capacity",
                        "opening_balance_cents": -200000,
                        "closing_balance_cents": -200000,
                        "is_upe_balance": False,
                    }
                ],
                expected_entity_id="ent_1a2b3c4d5e6f0001",
                expected_tenant_id="org_a1b2c3d4e5f60001",
                expected_trustee_capacity="corporate_trustee",
            )
