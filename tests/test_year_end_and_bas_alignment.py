# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Regression checks for year-end-workpapers prior-year checklist and bas-preparation bank hold / post-BAS alignment."""

from __future__ import annotations

import re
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
BANK_CARD = "bas-preparation-bank-hold-and-post-bas-review"


def _run_block(required_checks: str, run_label: str) -> str:
    pattern = rf"(?:^|\s)-\s+(?:Separately\s+)?[Oo]n\s+{re.escape(run_label)}\b.*?(?=\s-\s+(?:On|Separately|Classify)\b|\Z)"
    match = re.search(pattern, required_checks)
    assert match, f"missing run block for {run_label}"
    return match.group(0)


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

    def test_bas_bank_hold_states_distinguish_omitted_emitted_and_complete(self) -> None:
        intro = skill_text(BAS).split("## Inputs needed", 1)[0]
        self.assert_sentence(
            intro,
            r"`missing_not_supplied` \(`hold_active: false`",
            r"no `HOLD_UNRECONCILED_BANK` finding emitted",
            r"backward-compatible draft `status`",
            r"`verified_zero_unreconciled` and `ready_for_lodgment` remain `false`",
        )
        self.assert_sentence(
            intro,
            r"`--bank-reconciliation` is supplied in state `missing`, `incomplete`, `unreconciled_lines` or `timing_differences_only`",
            r"emits `HOLD_UNRECONCILED_BANK` \(`hold_active: true`, `verified_zero_unreconciled: false`, `ready_for_lodgment: false`\)",
            r"only state `complete`",
            r"sets `verified_zero_unreconciled: true` \(`hold_active: false`\)",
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
        self.assertIn("`missing_not_supplied`, `hold_active: false`, `verified_zero_unreconciled: false`", checks)
        self.assertIn("emit `HOLD_UNRECONCILED_BANK` (`hold_active: true`, `verified_zero_unreconciled: false`, `ready_for_lodgment: false`)", checks)

        card_inputs = card_section(BANK_CARD, "Synthetic inputs")
        card_req = card_section(BANK_CARD, "Required checks")
        card_no = card_section(BANK_CARD, "Must not do")
        for run_name in ("Bank run A:", "Bank run B:", "Bank run C:", "Bank run D:"):
            self.assertIn(run_name, card_inputs)

        # Scope hold_active, verified_zero_unreconciled and ready_for_lodgment independently per run block
        run_a = _run_block(card_req, "Run A")
        self.assertIn("missing_not_supplied", run_a)
        self.assertIn("`hold_active: false`", run_a)
        self.assertIn("`verified_zero_unreconciled: false`", run_a)
        self.assertIn("`ready_for_lodgment: false`", run_a)
        self.assertNotIn("`hold_active: true`", run_a)
        self.assertNotIn("`verified_zero_unreconciled: true`", run_a)

        run_b = _run_block(card_req, "Run B")
        self.assertIn("unreconciled_lines", run_b)
        self.assertIn("`hold_active: true`", run_b)
        self.assertIn("`verified_zero_unreconciled: false`", run_b)
        self.assertIn("`ready_for_lodgment: false`", run_b)
        self.assertNotIn("`verified_zero_unreconciled: true`", run_b)

        run_c = _run_block(card_req, "Run C")
        self.assertIn("timing_differences_only", run_c)
        self.assertIn("`hold_active: true`", run_c)
        self.assertIn("`verified_zero_unreconciled: false`", run_c)
        self.assertIn("`ready_for_lodgment: false`", run_c)
        self.assertNotIn("`verified_zero_unreconciled: true`", run_c)

        run_d = _run_block(card_req, "Run D")
        self.assertIn("complete", run_d)
        self.assertIn("`hold_active: false`", run_d)
        self.assertIn("`verified_zero_unreconciled: true`", run_d)
        self.assertIn("`ready_for_lodgment: true` (when `status` is `PASS`)", run_d)
        self.assertNotIn("`verified_zero_unreconciled: false`", run_d)

        self.assertIn("Do not lump `missing_not_supplied` (`hold_active: false`) into emitted `HOLD_UNRECONCILED_BANK` (`hold_active: true`)", card_no)
        self.assertIn("bundle `unreconciled_lines` and `timing_differences_only`", card_no)

    def test_a_price_cut_is_a_decreasing_adjustment_only_for_the_supplier(self) -> None:
        # GST Act ss 19-55 and 19-80: a supplier's price cut lowers its GST, a purchaser's lowers its credit.
        inputs = card_section("bas-preparation-li-2023-32-error-correction-and-unclaimed-credits", "Synthetic inputs")
        self.assertIn("for a June 2026 taxable sale | 120.00 decreasing adjustment |", inputs)

    def test_bas_post_bas_review_distinctions_and_citations(self) -> None:
        step7 = workflow_step(BAS, 7)
        for label in ("**Error corrections:**", "**Subsequent adjustments:**", "**Ordinary variances:**"):
            self.assertIn(label, step7)
        self.assertNotIn("omitted or duplicated lines", step7)

        # Unclaimed GST credits: s 29-10(3), s 29-10(4)-(6) approved-form irrevocable election, s 93-5(1) assessment & GST instalment payers
        self.assert_sentence(
            step7,
            r"eligible GST credit missed on an earlier BAS is " + NOT + r"a GST error\b",
        )
        self.assert_sentence(
            step7,
            r"Hold a valid tax invoice where required \(`s 29-10\(3\)` of the GST Act\)",
            r"elect \*\*in the approved form\*\* under `s 29-10\(4\)` and `\(5\)` of the GST Act",
            r"under `s 29-10\(6\)` of the GST Act",
            r"\*\*cannot be revoked or amended\*\* once made",
            r"\*\*taken into account in an assessment\*\*",
            r"\b4-year\*\* entitlement period under `s 93-5\(1\)` of the GST Act",
        )
        self.assert_sentence(
            step7,
            r"commences after the due date of the GST return for the earliest tax period",
            r"`s 29-10\(1\)` or `\(2\)`",
            r"\*\*GST instalment payers\*\* under Division 162, the annual GST return due date for the instalment tax period under `s 162-60`",
            r"`s 93-10` exceptions",
        )

        # Division 19: cash-basis s 29-20(2) across both increasing and decreasing; s 29-20(3) BAS-lodgment timing; exact AUD 75 inequalities
        self.assert_sentence(
            step7,
            r"`s 29-20\(1\)` of the GST Act",
            r"cash-basis taxpayers, `s 29-20\(2\)` of the GST Act applies to \*\*both\*\* increasing and decreasing adjustments",
            r"liable to provide consideration",
            r"to the extent consideration is provided in that tax period rather than merely on awareness",
        )
        self.assert_sentence(
            step7,
            r"\*\*increasing adjustment\*\* does " + NOT + r"require holding an adjustment note\b",
            r"GSTR 2013/2",
            r"\*\*decreasing adjustment\*\* is subject to `s 29-20\(3\)` of the GST Act",
            r"\*\*when giving the GST return \(BAS lodgment\)\*\* for that period",
            r"distinct from merely holding it during the reporting period itself",
            r"first tax period for which the taxpayer gives a GST return at a time when that adjustment note is held",
        )
        self.assert_sentence(
            step7,
            r"decreasing adjustment exceeding AUD 75 requires holding a valid adjustment note at BAS lodgment",
            r"Commissioner determination under `s 29-20\(3\)`",
            r"under `s 29-80\(2\)` of the GST Act no adjustment note is required where the decreasing adjustment amount does " + NOT + r"exceed AUD 75\b",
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
        self.assertIn("`s 29-10(4)` and `(5)`", checks)
        self.assertIn("irrevocable under `s 29-10(6)`", checks)
        self.assertIn("taken into account in an assessment within the 4-year `s 93-5(1)`", checks)
        self.assertIn("`s 162-60` annual return for GST instalment payers", checks)
        self.assertIn("`s 29-20(2)` cash-basis rules across both increasing and decreasing adjustments", checks)
        self.assertIn("when giving the BAS under `s 29-20(3)`", checks)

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

        card_inputs = card_section(BANK_CARD, "Synthetic inputs")
        card_req = card_section(BANK_CARD, "Required checks")
        card_no = card_section(BANK_CARD, "Must not do")
        # Concrete cash-basis s 29-20(2), lodgment vs period s 29-20(3), s 29-10(5)-(6) and s 93-5(1)/s 162-60 checks
        self.assertIn("20 September where consideration is provided 10 October (`s 29-20(2)`", card_inputs)
        self.assertIn("28 October when giving Quarter 1 BAS vs variant (ii) note received 5 November", card_inputs)
        self.assertIn("approved-form later-period election under `s 29-10(4)` and `(5)` (irrevocable under `s 29-10(6)`)", card_req)
        self.assertIn("**taken into account in an assessment** within the 4-year `s 93-5(1)`", card_req)
        self.assertIn("`s 162-60` annual GST return for GST instalment payers", card_req)
        self.assertIn(
            "Item 4c concrete cash-basis timing under `s 29-20(2)`: both increasing and decreasing adjustments "
            "where the taxpayer is liable to provide consideration attribute when consideration is provided "
            "(10 October, Quarter 2) rather than merely upon 20 September awareness (`s 29-20(1)`)",
            card_req,
        )
        self.assertIn("when giving the GST return (BAS lodgment)** rather than only during the reporting period (item 4b variant (i) held 28 October attributes to Quarter 1 vs variant (ii) received 5 November attributes to Quarter 2)", card_req)
        self.assertIn("item 4a (does not exceed AUD 75, `AUD 60.00 <= AUD 75`) needs no adjustment note", card_req)
        self.assertIn("whereas item 4b (exceeds AUD 75, `AUD 120.00 > AUD 75`) requires holding an adjustment note at BAS lodgment", card_req)
        self.assertIn("non-cash (accruals) basis taxpayers (excluding cash-basis taxpayers)", card_req)
        self.assertIn("assume an unclaimed credit survives 4 years without being taken into account in an assessment", card_no)
        self.assertIn("revoke or amend an approved-form `s 29-10(5)` election prohibited by `s 29-10(6)`", card_no)
        self.assertIn("confine `s 29-20(2)` to increasing adjustments", card_no)
        self.assertIn("equate holding an adjustment note during a period with holding it at BAS lodgment", card_no)


if __name__ == "__main__":
    unittest.main()
