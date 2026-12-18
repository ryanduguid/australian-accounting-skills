# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Behavioural tests for the Centrelink, Federal Budget and visa-worker skills."""

from __future__ import annotations

import unittest
from pathlib import Path

from skill_prose import (
    PENDING,
    PENDING_FACT,
    AffirmedProseAssertions,
    records,
    skill_text,
    workflow_step,
)

REPOSITORY = Path(__file__).resolve().parents[1]
CENTRELINK = "au-centrelink-entitlements"
BUDGET = "au-federal-budget-impact"
VISA = "au-visa-worker-employment"


class CentrelinkBudgetVisaSkillTests(AffirmedProseAssertions, unittest.TestCase):
    def test_centrelink_covers_tests_deeming_gifting_and_boundaries(self) -> None:
        step2 = workflow_step(CENTRELINK, 2)
        self.assert_sentence(step2, r"\bs 11A and s 1118 of the \*Social Security Act 1991\*")
        self.assert_sentence(
            step2,
            r"\bss 1123, 1124 and 1126AA to 1126AD of the \*Social Security Act 1991\*",
            r"\b5 years\b",
        )

        step3 = workflow_step(CENTRELINK, 3)
        self.assert_sentence(
            step3,
            r"\bss 1076, 1077 and 1078 of the \*Social Security Act 1991\*",
        )
        self.assert_sentence(step3, r"\bNever double-count actual interest or dividends\b", r"\bs 1083\b")
        self.assert_sentence(step3, r"\bs 1073AA of the \*Social Security Act 1991\*")

        step4 = workflow_step(CENTRELINK, 4)
        self.assert_sentence(step4, r"\bAge Pension\b", r"`s 1064` of the \*Social Security Act 1991\*")
        self.assert_sentence(step4, r"\bhard assets-value limit \(cliff\)", r"\bs 611\b")
        self.assert_sentence(
            step4,
            r"\bs 21, s 58, Schedule 1 and Schedule 3 to the \*A New Tax System \(Family Assistance\) Act 1999\*",
        )
        self.assert_sentence(step4, r"\bs 1191\b", r"\bs 1195\b")
        self.assert_sentence(
            step4,
            r"\bs 85 and Schedule 4 to the \*A New Tax System \(Family Assistance\) Act 1999\*",
        )

        for item in records(CENTRELINK).values():
            self.assertEqual(item.get("verification_status"), PENDING)
            self.assertEqual(item["fact"], PENDING_FACT)

    def test_federal_budget_separates_enacted_law_from_unenacted_measures(self) -> None:
        step1 = workflow_step(BUDGET, 1)
        self.assert_sentence(step1, r"\bEnacted law\b", r"\bRoyal Assent\b")
        self.assert_sentence(step1, r"\bBill before Parliament\b", r"\bnot law\b")

        step2 = workflow_step(BUDGET, 2)
        self.assert_sentence(step2, r"`PS LA 2007/11`", r"\bDivision 280\b", r"\bs 284-75\b")
        self.assert_sentence(
            step2,
            r"\bbase interest rate\b",
            r"\bs 284-15 of Schedule 1 to the \*Taxation Administration Act 1953\*",
        )

        step4 = workflow_step(BUDGET, 4)
        self.assert_sentence(
            step4,
            r"\bs 30-10 of the \*Tax Agent Services Act 2009\*",
            r"`APES 220`",
        )

        for item in records(BUDGET).values():
            self.assertEqual(item.get("verification_status"), PENDING)
            self.assertEqual(item["fact"], PENDING_FACT)

    def test_visa_worker_employment_routes_whm_and_checks_migration_payg_super(self) -> None:
        step1 = workflow_step(VISA, 1)
        self.assert_sentence(step1, r"`au-working-holiday-makers`")
        self.assert_sentence(step1, r"\bmigration advice\b")

        step2 = workflow_step(VISA, 2)
        self.assert_sentence(step2, r"\bs 245AB of the \*Migration Act 1958\*")
        self.assert_sentence(step2, r"\bs 245AC of the \*Migration Act 1958\*")

        step3 = workflow_step(VISA, 3)
        self.assert_sentence(step3, r"\bs 140H of the \*Migration Act 1958\*")
        self.assert_sentence(step3, r"\bs 140K of the \*Migration Act 1958\*")
        self.assert_sentence(step3, r"\breg 2\.87 of the \*Migration Regulations 1994\*")
        self.assert_sentence(step3, r"\bss 323 to 326 of the \*Fair Work Act 2009\*")

        step4 = workflow_step(VISA, 4)
        self.assert_sentence(step4, r"\bCondition 8105\b", r"\bCondition 8104\b")

        step5 = workflow_step(VISA, 5)
        self.assert_sentence(
            step5,
            r"\bs 12-35 of Schedule 1 to the \*Taxation Administration Act 1953\*",
        )
        self.assert_sentence(
            step5,
            r"\bs 12 of the \*Superannuation Guarantee \(Administration\) Act 1992\*",
        )
        self.assertIn("whole-payment WHM tainting rule", skill_text(VISA))

        for item in records(VISA).values():
            self.assertEqual(item.get("verification_status"), PENDING)
            self.assertEqual(item["fact"], PENDING_FACT)


if __name__ == "__main__":
    unittest.main()
