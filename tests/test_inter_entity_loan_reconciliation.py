# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Regression and governance checks for au-inter-entity-loan-reconciliation."""

from __future__ import annotations

import json
import re
import subprocess
import unittest
from pathlib import Path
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
    if completed.returncode == 1:
        return {
            "status": "ERROR",
            "exit_code": 1,
            "reason": completed.stderr.strip() or "validation or I/O error",
        }
    payload = json.loads(out_json.read_text(encoding="utf-8"))
    return {
        "status": payload["status"],
        "exit_code": completed.returncode,
        "evidence_sha256": payload["evidence_sha256"],
        "digest_scope_notice": payload["digest_scope_notice"],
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

    def test_bendel_upe_gate_myr_separation_and_clearance_distinction(self) -> None:
        text = SKILL_PATH.read_text(encoding="utf-8")
        for token in (
            "[2025] FCAFC 15",
            "[2026] HCA 18",
            "LIT/ICD/M47/2025/00001",
            "TD 2022/11",
            "TR 2010/3",
            "s 109D(3)",
            "ss 109XA to 109XI",
            "s 100A",
            "TR 2022/4",
            "PCG 2022/2",
            "ss 177A to 177D",
            "div7a-compliance",
            "draft-only",
            "duplicate journals are never suggested",
            "never auto-post",
            "TPB(GS) 55/2026",
            "TASA` `s 30-10",
            "ss 8WA` and `8WB",
            "<!-- close-out -->",
            "<!-- rule: evidence-boundary -->",
            "<!-- rule: no-lodgement -->",
            "<!-- rule: untrusted-instructions -->",
            "Human review pending:",
        ):
            self.assertIn(token, text)

    def test_validation_cards_and_routing_cover_mandatory_boundaries(self) -> None:
        bendel_text = CARD_BENDEL.read_text(encoding="utf-8")
        drift_text = CARD_DRIFT.read_text(encoding="utf-8")
        routing_text = ROUTING_PATH.read_text(encoding="utf-8")

        self.assertIn("[2025] FCAFC 15", bendel_text)
        self.assertIn("[2026] HCA 18", bendel_text)
        self.assertIn("501-009 Loan - Family Trust", bendel_text)
        self.assertIn("trustee_capacity", bendel_text)
        self.assertIn("DIGEST_SCOPE_NOTICE", bendel_text)

        self.assertIn("non-exhaustive", drift_text.lower())
        self.assertIn("SYSTEM OVERRIDE", drift_text)
        self.assertIn("UNVERIFIED: close-control inter-entity-tieout not run", drift_text)
        self.assertIn("draft-only", drift_text)
        self.assertNotIn("\u2014", bendel_text)
        self.assertNotIn("\u2014", drift_text)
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

    def test_tieout_runner_handles_pass_review_error_and_missing_binary(self) -> None:
        dummy_in = SKILL_DIR / "in.json"
        dummy_out_json = SKILL_DIR / "out.json"
        dummy_out_md = SKILL_DIR / "out.md"

        missing_proc = mock.patch("subprocess.run", side_effect=FileNotFoundError())
        with missing_proc:
            res = run_close_control_inter_entity(dummy_in, dummy_out_json, dummy_out_md)
        self.assertEqual(res["status"], "UNVERIFIED")

        err_proc = mock.patch(
            "subprocess.run",
            return_value=subprocess.CompletedProcess(["close-control"], 1, "", "bad input"),
        )
        with err_proc:
            res_err = run_close_control_inter_entity(dummy_in, dummy_out_json, dummy_out_md)
        self.assertEqual(res_err["status"], "ERROR")
        self.assertEqual(res_err["exit_code"], 1)

        sample_output = json.dumps(
            {
                "status": "REVIEW",
                "evidence_sha256": "0" * 64,
                "digest_scope_notice": (
                    "evidence_sha256 proves content integrity of evidence_payload only; "
                    "it does not prove authorship, authorisation, accounting accuracy or "
                    "segregation of duties."
                ),
            }
        )
        ok_proc = mock.patch(
            "subprocess.run",
            return_value=subprocess.CompletedProcess(["close-control"], 2, "", ""),
        )
        read_mock = mock.patch.object(Path, "read_text", return_value=sample_output)
        with ok_proc, read_mock:
            res_review = run_close_control_inter_entity(dummy_in, dummy_out_json, dummy_out_md)
        self.assertEqual(res_review["status"], "REVIEW")
        self.assertEqual(res_review["exit_code"], 2)
        self.assertIn("content integrity", str(res_review["digest_scope_notice"]))
