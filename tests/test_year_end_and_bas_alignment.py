# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Regression checks for year-end-workpapers prior-year checklist and bas-preparation bank hold / post-BAS alignment."""

from __future__ import annotations

import unittest

from skill_prose import (
    ISO_DATE,
    NOT,
    PENDING,
    PENDING_FACT,
    SkillProseAssertions,
    card_section,
    records,
    section,
    skill_text,
    workflow_step,
)

YE = "year-end-workpapers"
BAS = "bas-preparation"


class YearEndAndBasAlignmentTests(SkillProseAssertions, unittest.TestCase):
    def test_year_end_prior_year_checklist_and_starting_point_boundary(self) -> None:
        step = workflow_step(YE, 0)
        self.assert_sentence(
            step,
            r"\bPrior-year data is a \*\*starting point only\*\*",
            NOT + r"proof that circumstances are unchanged\b",
            r"\bnew or disposed assets\b",
            r"\bnew or closed accounts or entities\b",
            r"\brestructures\b",
            r"\bresidency or tax-status changes\b",
            r"\boff-ledger commitments\b",
        )
        for token in (
            "**Entities and group structure:**",
            "**Bank and loan accounts:**",
            "**Asset registers and leases:**",
            "**Dividends and distributions:**",
            "**Private company loans and related parties:**",
            "**Payroll and superannuation:**",
            "Confirmation beyond prior-year carry-forwards:",
        ):
            self.assertIn(token, step)

        checks = section(YE, "Checks before handing over")
        self.assertIn("starting point only", checks)
        self.assertIn("off-ledger commitments", checks)

        required = card_section("year-end-workpapers-records-request", "Required checks")
        self.assertIn("prior-year-driven client records request checklist", required)
        self.assertIn("starting point only", required)
        self.assertIn("off-ledger commitments", required)

    def test_bas_bank_hold_and_post_bas_review_distinctions(self) -> None:
        intro = skill_text(BAS).split("## Inputs needed", 1)[0]
        self.assert_sentence(
            intro,
            r"`HOLD_UNRECONCILED_BANK` is a conservative firm-level readiness control",
            NOT + r"automatically a statutory prohibition on lodging a BAS\b",
        )
        self.assert_sentence(
            intro,
            r"\bOmitted or unreconciled bank evidence\b",
            r"\bprevents lodgment readiness \(`ready_for_lodgment: false`\)",
            r"\bpreserving backward-compatible draft `status`",
        )
        self.assert_sentence(
            intro,
            r"\bAny unresolved `HOLD_UNRECONCILED_BANK` must be cleared before practitioner sign-off and lodgment\b",
            r"\bmust not erase the original `HOLD_UNRECONCILED_BANK` finding\b",
        )
        self.assertIn("missing_not_supplied", intro)
        self.assertIn("https://github.com/ryanduguid/accounting-review-pipeline/tree/main/packages/monthly-close-control-plane", intro)

        inputs = section(BAS, "Inputs needed")
        self.assertIn("Bank reconciliation report(s)", inputs)
        self.assertIn("HOLD_UNRECONCILED_BANK", inputs)

        step7 = workflow_step(BAS, 7)
        for label in ("**Error corrections:**", "**Subsequent adjustments:**", "**Ordinary variances:**"):
            self.assertIn(label, step7)
        self.assertIn("fuel-tax-credits", step7)
        self.assertIn("gst-error-correction", step7)
        self.assertIn("Division 19 (`ss 19-10`, `19-40` and `19-70`) of the *A New Tax System (Goods and Services Tax) Act 1999*", step7)
        self.assertIn("Division 21 (`ss 21-5` and `21-15`)", step7)
        self.assertIn("rather than error correction or BAS revision", step7)

        checks = section(BAS, "Checks before handing over")
        self.assertIn("HOLD_UNRECONCILED_BANK", checks)
        self.assertIn("**error corrections**", checks)
        self.assertIn("**subsequent adjustments**", checks)
        self.assertIn("**ordinary variances**", checks)

        indexed = records(BAS)
        for url in (
            "https://www.ato.gov.au/businesses-and-organisations/preparing-lodging-and-paying/business-activity-statements-bas/fixing-bas-mistakes-or-making-adjustments",
            "https://www.ato.gov.au/businesses-and-organisations/gst-excise-and-indirect-taxes/gst/completing-your-bas-for-gst/making-adjustments-on-your-activity-statements/when-to-make-adjustments",
        ):
            self.assertIn(f"]({url})", skill_text(BAS))
            self.assertIn(url, indexed)
            self.assertEqual(indexed[url]["verification_status"], PENDING)
            self.assertEqual(indexed[url]["fact"], PENDING_FACT)
            self.assertRegex(str(indexed[url]["review_required_since"]), ISO_DATE)

        card_req = card_section("bas-preparation-bank-hold-and-post-bas-review", "Required checks")
        self.assertIn("HOLD_UNRECONCILED_BANK", card_req)
        self.assertIn("error correction", card_req)
        self.assertIn("Division 19", card_req)
        self.assertIn("ordinary variance", card_req)


if __name__ == "__main__":
    unittest.main()
