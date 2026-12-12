# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Behavioral and contract checks for the au-clearing-account-tieout skill."""

from __future__ import annotations

import copy
import json
import os
import re
import subprocess
import tempfile
import unittest
from pathlib import Path
from typing import Any

from test_skill_metadata import front_matter

REPOSITORY = Path(__file__).resolve().parents[1]
SKILL_DIR = REPOSITORY / ".claude" / "skills" / "au-clearing-account-tieout"
SKILL_FILE = SKILL_DIR / "SKILL.md"
SOURCES_FILE = SKILL_DIR / "sources.json"

OPAQUE_ENTITY_ID = re.compile(r"^ent_[0-9a-f]{16,64}$")
EXPECTED_REVIEW_INPUT_SHA = "9e84de39b27c2239f3f1a1906655a0d9685a69fcc0bb730b5ba0ae64799ebb21"
EXPECTED_REVIEW_RESULT_SHA = "f2f826835b920a28637ff56bdeb2cef464d2e37f63974f00b1ff38068380185d"


def collapsed(text: str) -> str:
    return " ".join(text.split())


def make_synthetic_five_account_fixture(
    entity_id: str = "ent_c0d1e2f3a4b5c6d7",
) -> dict[str, Any]:
    """Build a valid 5-account synthetic input matching close-control clearing-tieout."""
    return {
        "entity_id": entity_id,
        "period_end": "2026-09-30",
        "basis": "quarterly",
        "accounts": [
            {
                "account_kind": "gst_control",
                "account_code": "GL-820",
                "gl_balance_cents": 1400000,
                "source_balance_cents": 1320000,
                "gst_basis": "accrual",
                "reconciling_items": [
                    {
                        "item_id": "GST-2026-Q1",
                        "evidence_ref": "REF-2026-01",
                        "category": "timing",
                        "description": "BAS accrual invoice cutoff timing",
                        "amount_cents": 80000,
                    }
                ],
            },
            {
                "account_kind": "paygw_payable",
                "account_code": "GL-825",
                "gl_balance_cents": 1840000,
                "source_balance_cents": 1840000,
                "stp_ytd_paygw_cents": 1840000,
                "reconciling_items": [],
            },
            {
                "account_kind": "super_payable",
                "account_code": "GL-826",
                "gl_balance_cents": 920000,
                "source_balance_cents": 600000,
                "reconciling_items": [
                    {
                        "item_id": "SG-2026-Q1",
                        "evidence_ref": "REF-2026-02",
                        "category": "clearing_house_timing",
                        "description": "clearing house batch submitted before cutoff pending fund receipt",
                        "amount_cents": 320000,
                    }
                ],
            },
            {
                "account_kind": "wages_payable",
                "account_code": "GL-810",
                "gl_balance_cents": 1250000,
                "source_balance_cents": 0,
                "reconciling_items": [
                    {
                        "item_id": "PAY-2026-01",
                        "evidence_ref": "REF-2026-03",
                        "category": "unpaid_pay_run",
                        "description": "final fortnightly net pay run payable after cutoff",
                        "amount_cents": 1250000,
                    }
                ],
            },
            {
                "account_kind": "ato_ica",
                "account_code": "GL-830",
                "gl_balance_cents": 412500,
                "source_balance_cents": 350000,
                "reconciling_items": [
                    {
                        "item_id": "ATO-2026-01",
                        "evidence_ref": "REF-2026-04",
                        "category": "unallocated_payment",
                        "description": "ATO unallocated BAS payment awaiting offset posting",
                        "amount_cents": 62500,
                    }
                ],
            },
        ],
    }


def make_synthetic_review_fixture(
    entity_id: str = "ent_a0b1c2d3e4f5a6b7",
) -> dict[str, Any]:
    """Build the 3-account REVIEW fixture documented in SKILL.md."""
    return {
        "entity_id": entity_id,
        "period_end": "2026-09-30",
        "basis": "quarterly",
        "accounts": [
            {
                "account_kind": "paygw_payable",
                "account_code": "GL-825",
                "gl_balance_cents": 1840000,
                "source_balance_cents": 1840000,
                "stp_ytd_paygw_cents": 1840000,
                "reconciling_items": [],
            },
            {
                "account_kind": "super_payable",
                "account_code": "GL-826",
                "gl_balance_cents": 920000,
                "source_balance_cents": 600000,
                "reconciling_items": [
                    {
                        "item_id": "SG-2026-Q1",
                        "category": "clearing_house_timing",
                        "description": "clearing house batch submitted before cutoff pending fund receipt",
                        "amount_cents": 320000,
                    }
                ],
            },
            {
                "account_kind": "gst_control",
                "account_code": "GL-820",
                "gl_balance_cents": 1450000,
                "source_balance_cents": 1320000,
                "gst_basis": "accrual",
                "reconciling_items": [
                    {
                        "item_id": "GST-2026-Q1",
                        "category": "timing",
                        "description": "BAS accrual invoice cutoff timing",
                        "amount_cents": 80000,
                    }
                ],
            },
        ],
    }


class ClearingAccountTieoutSkillTests(unittest.TestCase):
    def test_front_matter_matches_directory_and_length_cap(self) -> None:
        meta = front_matter(SKILL_FILE)
        self.assertEqual(meta["name"], "au-clearing-account-tieout")
        self.assertLessEqual(len(meta["description"]), 160)

    def test_covers_all_five_accounts_and_exact_schema_fields(self) -> None:
        text = SKILL_FILE.read_text(encoding="utf-8")
        for account_kind in (
            "gst_control",
            "paygw_payable",
            "super_payable",
            "wages_payable",
            "ato_ica",
        ):
            with self.subTest(account_kind=account_kind):
                self.assertIn(f"`{account_kind}`", text)

        for field_or_cat in (
            "close-control clearing-tieout",
            "^ent_[0-9a-f]{16,64}$",
            "gst_basis",
            "stp_ytd_paygw_cents",
            "clearing_house_timing",
            "cash_vs_accrual_basis",
            "pay_run_cutoff",
            "salary_sacrifice_cutoff",
            "unpaid_pay_run",
            "payroll_cutoff",
            "unallocated_payment",
            "gic_sic",
            "lodgment_timing",
            "prior_period_adjustment",
            "rounding",
            "input_sha256",
            "result_sha256",
            "reviewer_signoff_required",
            "requires_manager_signoff",
            "evidence_ref",
            "arithmetic_status",
        ):
            with self.subTest(token=field_or_cat):
                self.assertIn(field_or_cat, text)

    def test_enforces_stop_coverage_period_alignment_and_boundaries(self) -> None:
        text = collapsed(SKILL_FILE.read_text(encoding="utf-8"))
        self.assertRegex(text, r"before opening identifiable client records")
        self.assertRegex(text, r"\*\*STOP\*\* external processing of identifiable client information")
        self.assertRegex(text, r"comparable periods and payroll populations")
        for status in (
            "`processed`",
            "`missing_evidence`",
            "`excluded_with_justification`",
            "`not_applicable`",
        ):
            with self.subTest(status=status):
                self.assertIn(status, text)
        self.assertRegex(
            text,
            r"STP YTD PAYGW is reporting evidence only and is NEVER proof of payment to the ATO",
        )
        self.assertRegex(
            text,
            r"Clearing-house submission or bank debit is NOT fund receipt or allocation",
        )
        self.assertIn("Never fabricate tool runs or substitute unverified model arithmetic", text)
        self.assertIn("UNVERIFIED: close-control clearing-tieout not run", text)
        self.assertIn("TPB(GS) 55/2026", text)
        self.assertIn("paragraphs 12, 16 and 23", text)
        self.assertIn("Exit `2` (`REVIEW`)", text)
        self.assertIn("Never plug an unexplained variance into `rounding`", text)

    def test_reproducible_fixtures_have_valid_opaque_ids_and_clean_accounts(self) -> None:
        five_acct = make_synthetic_five_account_fixture()
        review_acct = make_synthetic_review_fixture()
        self.assertRegex(five_acct["entity_id"], OPAQUE_ENTITY_ID)
        self.assertRegex(review_acct["entity_id"], OPAQUE_ENTITY_ID)
        self.assertEqual(
            {acc["account_kind"] for acc in five_acct["accounts"]},
            {"gst_control", "paygw_payable", "super_payable", "wages_payable", "ato_ica"},
        )
        paygw = next(
            acc for acc in review_acct["accounts"] if acc["account_kind"] == "paygw_payable"
        )
        self.assertEqual(paygw["source_balance_cents"], paygw["stp_ytd_paygw_cents"])

    def test_sources_index_includes_control_plane_ato_and_tpb_records(self) -> None:
        payload = json.loads(SOURCES_FILE.read_text(encoding="utf-8"))
        self.assertEqual(payload["skill"], "au-clearing-account-tieout")
        urls = {entry["url"] for entry in payload["sources"]}
        self.assertIn(
            "https://github.com/ryanduguid/accounting-review-pipeline/tree/main/packages/monthly-close-control-plane",
            urls,
        )
        self.assertIn(
            "https://www.tpb.gov.au/tpbgs-552026-use-artificial-intelligence-and-code-professional-conduct",
            urls,
        )
        self.assertIn(
            "https://www.ato.gov.au/businesses-and-organisations/super-for-employers/paying-super-on-payday",
            urls,
        )

    def test_validation_cards_use_valid_ids_and_test_stop_and_unavailable_paths(self) -> None:
        review_card = (
            REPOSITORY
            / "validation"
            / "cases"
            / "au-clearing-account-tieout-review-and-stp-super-boundaries.md"
        ).read_text(encoding="utf-8")
        unavailable_card = (
            REPOSITORY
            / "validation"
            / "cases"
            / "au-clearing-account-tieout-tool-unavailable.md"
        ).read_text(encoding="utf-8")
        self.assertIn("target_skills:\n  - au-clearing-account-tieout", review_card)
        self.assertIn("ent_a0b1c2d3e4f5a6b7", review_card)
        self.assertIn(EXPECTED_REVIEW_INPUT_SHA, review_card)
        self.assertIn("exception_count: 3", review_card)
        self.assertIn(EXPECTED_REVIEW_RESULT_SHA, SKILL_FILE.read_text(encoding="utf-8"))
        self.assertIn("is not proof of payment to the ATO", review_card)
        self.assertIn("**before opening identifiable client records**", review_card)
        self.assertIn("target_skills:\n  - au-clearing-account-tieout", unavailable_card)
        self.assertIn("ent_b0c1d2e3f4a5b6c7", unavailable_card)
        self.assertIn("**STOP**", unavailable_card)
        self.assertIn("**not run**", unavailable_card)

    @unittest.skipUnless(
        os.environ.get("CLOSE_CONTROL_BIN"),
        "Set CLOSE_CONTROL_BIN to run opt-in CLI contract verification against close-control",
    )
    def test_opt_in_close_control_cli_exit_0_2_and_1_contracts(self) -> None:
        binary = os.environ["CLOSE_CONTROL_BIN"]
        with tempfile.TemporaryDirectory() as temporary:
            temp = Path(temporary)

            pass_in = temp / "pass.json"
            pass_in.write_text(
                json.dumps(make_synthetic_five_account_fixture()),
                encoding="utf-8",
            )
            res0 = subprocess.run(
                [binary, "clearing-tieout", "--input", str(pass_in)],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res0.returncode, 0, res0.stderr)
            out0 = json.loads(res0.stdout)
            self.assertEqual(out0["status"], "PASS")
            self.assertEqual(out0["summary"]["accounts_reconciled"], 5)
            self.assertEqual(out0["summary"]["exception_count"], 0)
            self.assertFalse(out0["requires_manager_signoff"])

            review_in = temp / "review.json"
            review_in.write_text(
                json.dumps(make_synthetic_review_fixture()),
                encoding="utf-8",
            )
            res2 = subprocess.run(
                [binary, "clearing-tieout", "--input", str(review_in)],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res2.returncode, 2, res2.stderr)
            out2 = json.loads(res2.stdout)
            self.assertEqual(out2["status"], "REVIEW")
            self.assertEqual(out2["input_sha256"], EXPECTED_REVIEW_INPUT_SHA)
            self.assertEqual(out2["result_sha256"], EXPECTED_REVIEW_RESULT_SHA)
            self.assertTrue(out2["requires_manager_signoff"])
            self.assertEqual(out2["summary"]["exception_count"], 3)
            self.assertEqual(out2["summary"]["accounts_review_clean"], 1)
            super_row = next(a for a in out2["accounts"] if a["account_kind"] == "super_payable")
            self.assertEqual(super_row["arithmetic_status"], "TIED")
            self.assertEqual(super_row["status"], "REVIEW")
            self.assertEqual(out2["summary"]["total_unexplained_variance_cents"], 50000)

            bad_payload = copy.deepcopy(make_synthetic_five_account_fixture("ent_bad"))
            bad_in = temp / "bad.json"
            bad_in.write_text(json.dumps(bad_payload), encoding="utf-8")
            res1 = subprocess.run(
                [binary, "clearing-tieout", "--input", str(bad_in)],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res1.returncode, 1)
            self.assertIn("entity_id", res1.stderr)


if __name__ == "__main__":
    unittest.main()
