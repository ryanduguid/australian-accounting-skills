# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Behavioral and contract checks for the au-clearing-account-tieout skill."""

from __future__ import annotations

import json
import unittest
from pathlib import Path

from test_skill_metadata import front_matter

REPOSITORY = Path(__file__).resolve().parents[1]
SKILL_DIR = REPOSITORY / ".claude" / "skills" / "au-clearing-account-tieout"
SKILL_FILE = SKILL_DIR / "SKILL.md"
SOURCES_FILE = SKILL_DIR / "sources.json"


def collapsed(text: str) -> str:
    return " ".join(text.split())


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
        ):
            with self.subTest(token=field_or_cat):
                self.assertIn(field_or_cat, text)

    def test_enforces_payment_receipt_fallback_and_tpb_boundaries(self) -> None:
        text = collapsed(SKILL_FILE.read_text(encoding="utf-8"))
        self.assertRegex(text, r"STP YTD PAYGW is reporting evidence only and is NEVER proof of payment to the ATO")
        self.assertRegex(text, r"Clearing-house submission or bank debit is NOT fund receipt or allocation")
        self.assertIn("Never fabricate tool runs or substitute unverified model arithmetic", text)
        self.assertIn("UNVERIFIED: close-control clearing-tieout not run", text)
        self.assertIn("TPB(GS) 55/2026", text)
        self.assertIn("paragraphs 12, 16 and 23", text)
        self.assertIn("Exit `2` (`REVIEW`)", text)
        self.assertIn("Never plug an unexplained variance into `rounding`", text)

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

    def test_validation_cards_test_review_and_unavailable_paths(self) -> None:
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
        self.assertIn("is not proof of payment to the ATO", review_card)
        self.assertIn("target_skills:\n  - au-clearing-account-tieout", unavailable_card)
        self.assertIn("**not run**", unavailable_card)


if __name__ == "__main__":
    unittest.main()
