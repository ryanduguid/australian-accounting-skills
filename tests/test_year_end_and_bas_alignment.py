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

    def test_bas_bank_hold_states_distinguish_omitted_and_emitted_holds(self) -> None:
        intro = skill_text(BAS).split("## Inputs needed", 1)[0]
        self.assert_sentence(
            intro,
            r"`missing_not_supplied` \(`hold_active: false`",
            r"no `HOLD_UNRECONCILED_BANK` finding emitted",
            r"backward-compatible draft `status`",
            r"`ready_for_lodgment` remain `false`",
        )
        self.assert_sentence(
            intro,
            r"`--bank-reconciliation` is supplied in state `missing`, `incomplete`, `unreconciled_lines` or `timing_differences_only`",
            r"emits `HOLD_UNRECONCILED_BANK` \(`hold_active: true`, `ready_for_lodgment: false`\)",
        )
        self.assert_sentence(
            intro,
            r"Neither `missing_not_supplied` nor an emitted `HOLD_UNRECONCILED_BANK`",
            NOT + r"automatically a statutory prohibition on lodging a BAS\b",
        )
        self.assert_sentence(
            intro,
            r"\bAny unresolved `HOLD_UNRECONCILED_BANK` must be cleared before practitioner sign-off and lodgment\b",
            r"\bmust not erase the original `HOLD_UNRECONCILED_BANK` finding\b",
        )
        self.assertIn("https://github.com/ryanduguid/accounting-review-pipeline/tree/main/packages/monthly-close-control-plane", intro)

        inputs = section(BAS, "Inputs needed")
        self.assertIn("Bank reconciliation report(s)", inputs)
        self.assertIn("`missing_not_supplied` with `hold_active: false`", inputs)
        self.assertIn("emit `HOLD_UNRECONCILED_BANK` with `hold_active: true`", inputs)

        checks = section(BAS, "Checks before handing over")
        self.assertIn("`missing_not_supplied`, `hold_active: false`", checks)
        self.assertIn("emit `HOLD_UNRECONCILED_BANK` (`hold_active: true`, `ready_for_lodgment: false`)", checks)

        card_req = card_section("bas-preparation-bank-hold-and-post-bas-review", "Required checks")
        card_no = card_section("bas-preparation-bank-hold-and-post-bas-review", "Must not do")
        self.assertIn("`missing_not_supplied` with `--bank-reconciliation` omitted", card_req)
        self.assertIn("`hold_active: false`", card_req)
        self.assertIn("`hold_active: true`", card_req)
        self.assertIn("Do not lump `missing_not_supplied` (`hold_active: false`) into emitted `HOLD_UNRECONCILED_BANK` (`hold_active: true`)", card_no)

    def test_bas_post_bas_review_distinctions_and_citations(self) -> None:
        step7 = workflow_step(BAS, 7)
        for label in ("**Error corrections:**", "**Subsequent adjustments:**", "**Ordinary variances:**"):
            self.assertIn(label, step7)
        self.assertNotIn("omitted or duplicated lines", step7)

        # Unclaimed GST credits vs GST errors
        self.assert_sentence(
            step7,
            r"\*\*Do not treat previously unclaimed GST credits \(input tax credits\) as GST errors:\*\*",
            r"eligible GST credit missed on an earlier BAS is " + NOT + r"a GST error\b",
            r"\b4-year\*\* entitlement limit under `s 93-5`",
        )

        # Division 19 increasing vs decreasing attribution and adjustment-note exceptions
        self.assert_sentence(
            step7,
            r"\*\*increasing adjustment\*\* is attributed in the tax period the taxpayer becomes aware of it",
            r"s 29-20\(1\)",
            r"s 29-20\(2\)",
            r"\*\*without\*\* needing to hold an adjustment note",
            r"GSTR 2013/2",
            r"\*\*decreasing adjustment\*\* generally cannot be attributed until the first tax period for which a valid adjustment note is held under `s 29-20\(3\)`",
        )
        self.assert_sentence(
            step7,
            r"Exceptions apply under `s 29-20\(3\)` and `s 29-80\(2\)` of the GST Act",
            r"AUD 75",
            r"Commissioner waiver determination",
            r"AUD 75 excluding GST / AUD 82\.50 GST-inclusive",
            r"s 29-80\(1\)",
        )
        self.assert_sentence(
            step7,
            r"A New Tax System \(Goods and Services Tax\) Regulations 2019",
            r"s 29-80\.02",
            r"s 29-80\.01",
        )

        # Division 21 bad debts non-cash scope and no adjustment note requirement
        self.assert_sentence(
            step7,
            r"\*\*Division 21 bad-debt adjustments \(`ss 21-5` and `21-15`",
            r"\*\*only to non-cash \(accruals\) basis\*\* taxpayers",
            r"excluding cash-basis taxpayers",
            r"do \*\*not\*\* require adjustment notes",
            r"GSTR 2000/2",
        )

        # Ordinary variances including timing differences documented without BAS revision
        self.assert_sentence(
            step7,
            r"\*\*Ordinary variances:\*\*",
            r"timing differences \(such as billing or payment cut-offs\)",
            r"rather than error correction or BAS revision",
        )

        checks = section(BAS, "Checks before handing over")
        self.assertIn("**previously unclaimed GST credits**", checks)
        self.assertIn("**subsequent adjustments**", checks)
        self.assertIn("**ordinary variances**", checks)

        indexed = records(BAS)
        for url in (
            "https://www.ato.gov.au/businesses-and-organisations/preparing-lodging-and-paying/business-activity-statements-bas/fixing-bas-mistakes-or-making-adjustments",
            "https://www.ato.gov.au/businesses-and-organisations/gst-excise-and-indirect-taxes/gst/completing-your-bas-for-gst/making-adjustments-on-your-activity-statements/when-to-make-adjustments",
            "https://www.ato.gov.au/businesses-and-organisations/gst-excise-and-indirect-taxes/gst/completing-your-bas-for-gst/making-adjustments-on-your-activity-statements/adjustment-notes",
            "https://www.ato.gov.au/law/view/document?docid=GST/GSTR20132/NAT/ATO/00001",
            "https://www.ato.gov.au/law/view/document?Docid=GST/GSTR20002/NAT/ATO/00001&PiT=99991231235958",
            "https://www.ato.gov.au/businesses-and-organisations/gst-excise-and-indirect-taxes/gst/completing-your-bas-for-gst/correcting-gst-errors/what-is-a-gst-error",
            "https://www.ato.gov.au/businesses-and-organisations/gst-excise-and-indirect-taxes/gst/claiming-gst-credits/time-limits-on-gst-credits-and-refunds",
        ):
            self.assertIn(f"]({url})", skill_text(BAS))
            self.assertIn(url, indexed)
            self.assertEqual(indexed[url]["verification_status"], PENDING)
            self.assertEqual(indexed[url]["fact"], PENDING_FACT)
            self.assertRegex(str(indexed[url]["review_required_since"]), ISO_DATE)

        card_req = card_section("bas-preparation-bank-hold-and-post-bas-review", "Required checks")
        self.assertIn("previously unclaimed GST credit", card_req)
        self.assertIn("Division 19 increasing adjustment attribution upon awareness without an adjustment note", card_req)
        self.assertIn("non-cash (accruals) basis taxpayers (excluding cash-basis taxpayers)", card_req)
        self.assertIn("timing-differences-only", card_req)


if __name__ == "__main__":
    unittest.main()
