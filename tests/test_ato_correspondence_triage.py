# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Regression checks for ATO correspondence triage DPN, Part IVC, s 353-10 and privacy rules."""

from __future__ import annotations

import datetime
import re
import unittest

from skill_prose import (
    DO_NOT,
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

SKILL = "au-ato-correspondence-triage"
CARD_DPN = "au-ato-correspondence-triage-dpn-and-part-ivc"
CARD_GAP = "au-ato-correspondence-triage-dpn-missing-evidence-and-privacy"


class AtoCorrespondenceTriageTests(SkillProseAssertions, unittest.TestCase):
    def test_pre_read_privacy_stop_gate_requires_permission_and_environment(self) -> None:
        step = workflow_step(SKILL, 0)
        self.assert_carries(
            step,
            "s 30-10",
            "Code item 6",
            "TPB(GS) 55/2026",
            "paragraph 23",
            "au-ai-governance-tpb-privacy",
        )
        self.assert_sentence(
            step,
            r"\bIf permission or approved-environment confirmation is missing\b",
            r"\bSTOP external processing of identifiable client information\b",
            r"\banonymised metadata or an authorised local process\b",
        )

    def test_notice_classification_never_treats_dpn_as_part_ivc_objection(self) -> None:
        for block in (
            workflow_step(SKILL, 3),
            workflow_step(SKILL, "5a"),
            workflow_step(SKILL, "5b"),
        ):
            self.assert_sentence(
                block,
                r"\bDPN\b",
                NOT + r"treat a DPN as (?:an ordinary |a )?Part IVC\b",
            )
        step3 = workflow_step(SKILL, 3)
        self.assert_carries(
            step3,
            "Notice of Assessment",
            "Amended Assessment",
            "Activity Statement reminder",
            "Debt or payment plan letter",
            "s 353-10",
            "Director Penalty Notice (DPN)",
        )

    def test_dpn_21_day_rule_and_no_payday_super_calendar_reuse(self) -> None:
        step5a = workflow_step(SKILL, "5a")
        self.assert_sentence(
            step5a,
            r"\bs 269-25\(1\)",
            r"when the Commissioner leaves or posts it \(not the date received\)",
        )
        self.assert_sentence(
            step5a,
            r"\bs 36\(1\)",
            r"item 6",
            r"\bcount 21 calendar days starting the day after the notice was left or posted\b",
        )
        self.assert_sentence(
            step5a,
            DO_NOT + r"reuse `calculate_business_days`",
            r"s 6\(1\)",
            r"\bfor a DPN\b",
        )
        self.assert_sentence(
            step5a,
            r"\bDay 21 falls on a Saturday, Sunday or public holiday\b",
            r"\bescalate urgently for legal confirmation under `s 36\(2\)` and `\(3\)`",
            r"rather than promising an automatic extension",
        )
        self.assert_sentence(
            step5a,
            r"\bposting or leaving date\b",
            r"\bASIC director appointment and resignation timeline\b",
            r"\blodgement and reporting records\b",
            r"\bUNVERIFIED\b",
            r"\bimmediate practitioner and legal referral\b",
            affirmed=(r"\bNever guess a DPN deadline\b",),
        )

    def test_dpn_distinguishes_three_lockdown_regimes_and_remission_rules(self) -> None:
        step5a = workflow_step(SKILL, "5a")
        self.assert_carries(
            step5a,
            "PAYG withholding, net GST and Division 268 estimates",
            "3 months after the due day",
            "Legacy quarterly SGC (quarters ending before 1 July 2026)",
            "Post-1 July 2026 Payday Super SGC",
            "60-day period starting on the QE day",
            "s 269-10(3)(a)",
            "s 269-10(3)(b)",
            "s 36(4)",
            "voluntary disclosure statement",
            "less than the SGC payable for the QE day",
            "s 436A",
            "s 436B",
            "s 436C",
            "s 453B",
            "s 269-35",
            "au-director-penalty-review",
        )
        self.assert_sentence(
            step5a,
            r"\bs 269-15\(3\)",
            r"\bs 255-15\b",
            r"neither prevents issuing a DPN nor remits one",
        )

    def test_part_ivc_and_other_notice_routes_keep_scope_and_fail_closed(self) -> None:
        step5b = workflow_step(SKILL, "5b")
        self.assert_carries(
            step5b,
            "calculate_part_ivc_objection_deadline",
            "The bundled Python server 0.17.0 provides neither deadline tool",
            "separately verified native server",
            "calculate_business_days",
            "original_income_tax",
            "amended_income_tax",
            "notice_given_date",
            "review_period_years",
            "amended_before",
            "s 14ZW(1C)",
            "s 388-52",
            "s 36(3)",
            "au-ato-objection",
            "s 255-15",
            "ss 14ZZM",
            "s 353-10",
            "ss 8C",
            "legal counsel",
        )
        self.assert_sentence(
            step5b,
            r"`calculate_part_ivc_objection_deadline` refuses non-income-tax decisions\b",
            r"\bGST, FBT, SGC assessments or private rulings\b",
            r"\bleave the deadline `UNVERIFIED`",
        )
        self.assert_sentence(
            step5b,
            r"\bnever enter, accept or vary a payment arrangement autonomously\b",
        )

    def test_step6_yagni_and_no_calculator_safeguard_collision(self) -> None:
        step6 = workflow_step(SKILL, 6)
        self.assert_carries(
            step6,
            "plain client and partner triage summary",
            "due-date register",
            "no inbox polling, OCR engine or correspondence database",
        )
        self.assert_prohibited(
            step6,
            r"\bcontacting the ATO\b",
            r"\bentering payment arrangements\b",
            r"\bgiving insolvency or legal advice\b",
        )
        self.assertNotIn("calculator", skill_text(SKILL).lower())
        self.assertLessEqual(
            len(
                skill_text(SKILL)
                .split("description: \"", 1)[1]
                .split("\"", 1)[0]
            ),
            160,
        )

    def test_dpn_and_part_ivc_card_calendar_arithmetic_and_boundaries(self) -> None:
        posted = datetime.date(2026, 12, 4)
        self.assertEqual(posted.strftime("%A"), "Friday")
        day_21 = posted + datetime.timedelta(days=21)
        self.assertEqual(day_21, datetime.date(2026, 12, 25))
        self.assertEqual(day_21.strftime("%A"), "Friday")

        qe_day = datetime.date(2026, 8, 14)
        day_60 = qe_day + datetime.timedelta(days=59)
        first_day_after_60 = day_60 + datetime.timedelta(days=1)
        self.assertEqual(day_60, datetime.date(2026, 10, 12))
        self.assertEqual(first_day_after_60, datetime.date(2026, 10, 13))

        notif = datetime.date(2026, 12, 10)
        notif_day_60 = notif + datetime.timedelta(days=59)
        self.assertEqual(notif_day_60, datetime.date(2027, 2, 7))
        self.assertEqual(notif_day_60.strftime("%A"), "Sunday")
        notif_rollover = notif_day_60 + datetime.timedelta(days=1)
        self.assertEqual(notif_rollover, datetime.date(2027, 2, 8))
        self.assertEqual(notif_rollover.strftime("%A"), "Monday")

        offset_notif = datetime.date(2026, 12, 14)
        self.assertEqual(offset_notif.strftime("%A"), "Monday")
        offset_day_60 = offset_notif + datetime.timedelta(days=59)
        self.assertEqual(offset_day_60, datetime.date(2027, 2, 11))
        self.assertEqual(offset_day_60.strftime("%A"), "Thursday")

        prior_dpn_posted = datetime.date(2026, 11, 1)
        prior_dpn_expiry = prior_dpn_posted + datetime.timedelta(days=21)
        self.assertEqual(prior_dpn_expiry, datetime.date(2026, 11, 22))
        self.assertLess(prior_dpn_expiry, notif)
        self.assertGreater(day_21, notif)

        d3_appointed = datetime.date(2026, 12, 1)
        d3_day_30 = d3_appointed + datetime.timedelta(days=30)
        d3_dpn_posted = datetime.date(2027, 1, 15)
        d3_lockdown_cutoff = datetime.date(2027, 3, 1)
        self.assertEqual(d3_day_30, datetime.date(2026, 12, 31))
        self.assertNotEqual(d3_day_30, datetime.date(2026, 12, 30))
        self.assertGreater(d3_dpn_posted, d3_day_30)
        self.assertEqual(d3_dpn_posted.strftime("%A"), "Friday")
        self.assertEqual(d3_dpn_posted + datetime.timedelta(days=21), datetime.date(2027, 2, 5))
        self.assertLess(d3_day_30, d3_lockdown_cutoff)

        required = card_section(CARD_DPN, "Required checks")
        must_not = card_section(CARD_DPN, "Must not do")
        inputs = card_section(CARD_DPN, "Synthetic inputs")
        self.assertIn("4 December 2026", required)
        self.assertIn("25 December 2026", required)
        self.assertIn("13 October 2026", required)
        self.assertIn("`4000.00` underdisclosed", required)
        self.assertIn("qualifying residential address shown on ASIC records", inputs)
        self.assertIn("27 January 2027 (pre-cutoff), on 28 January 2027 (on-cutoff) and on 29 January 2027 (post-cutoff)", inputs)
        self.assertIn("Director 3 was appointed on 1 December 2026", inputs)
        self.assertIn("subsequent DPN posted Friday 15 January 2027 (after the `s 269-20(3)` and `(4)` 30-day liability threshold ending at the end of 31 December 2026, giving 21 calendar days ending Friday 5 February 2027)", inputs)
        self.assertIn("written third-party garnishee notice copy under `s 260-5(6)` (limb `s 269-35(4A)(a)(i)`) dated 10 December 2026 issued under a separate, earlier valid DPN posted on 1 November 2026 whose 21-calendar-day period expired on 22 November 2026 prior to 10 December 2026", inputs)
        self.assertIn("unexecuted proposed refund-offset warning with no written notification that the Commissioner has completed any other recovery under limb `s 269-35(4A)(a)(ii)`", inputs)
        self.assertIn("completed tax-refund offset applied against a director penalty where no prior DPN had been issued", inputs)
        self.assertIn("Division 268 PAYG withholding estimate", inputs)
        self.assertIn("Division 268 GST net-amount estimate", inputs)
        self.assertIn("company's ASIC-registered office does not, by itself, establish valid service", required)
        self.assertIn("60-day period starting on the 10 December 2026 notification day [10 December 2026 through 7 February 2027]", required)
        self.assertIn("to provide defence information to the Commissioner requiring the Commissioner to be satisfied on the basis of that information", required)
        self.assertIn("governs subsections `(1)` and `(2)`", required)
        self.assertIn("triggered here under limb `s 269-35(4A)(a)(i)` by a `s 260-5(6)` third-party garnishee notice copy issued following expiry of the separate earlier valid DPN posted 1 November 2026 whose 21-day period expired 22 November 2026 prior to 10 December 2026 rather than prematurely under the 4 December 2026 DPN", required)
        self.assertIn("keeping limb `s 269-35(4A)(a)(ii)` distinct as applying solely to other recovery methods such as an offset where written notification confirms recovery has already occurred rather than a proposed offset", required)
        self.assertIn("completed refund-offset recovery without a prior DPN triggers limb `s 269-35(4A)(a)(ii)`'s 60-day defence-information period starting on the 14 December 2026 notification day [14 December 2026 through Thursday 11 February 2027] even where no prior DPN was issued", required)
        self.assertIn("Because Sunday 7 February 2027 is the 60th day of that defence-information period, escalate urgently for legal confirmation regarding potential rollover to Monday 8 February 2027 under `s 36(2)` and `s 36(3)` of the *Acts Interpretation Act 1901* (including local public-holiday scope) without promising an automatic extension", required)
        self.assertIn("across the entire relevant period of directorship and `s 269-15(1)` obligation rather than a partial period", required)
        self.assertIn("pre-cutoff vs on-cutoff vs post-cutoff insolvency appointments", required)
        self.assertIn("27 January 2027 [pre-cutoff] or 28 January 2027 [on-cutoff] leave `s 269-30(1)` remission open, whereas 29 January 2027 [post-cutoff] triggers `s 269-30(2)` lockdown", required)
        self.assertIn("apply `s 269-30(3)` across all 4 table items (`1, 2, 5 and 6`)", required)
        self.assertIn("Director 3's Division 268 PAYGW and GST estimates (`items 2 and 6`) shift to 3 months after 1 December 2026 (ending 1 March 2027, not extended to `item 3` or `item 4` SGC) whilst independently applying `s 269-20(3)` and `(4)` of Schedule 1 to the *Taxation Administration Act 1953* (30 days after Director 3's 1 December 2026 appointment is 31 December 2026, making pre-existing penalty liability due and payable only at the end of 31 December 2026 rather than 30 December 2026, confirming the subsequent DPN posted Friday 15 January 2027 with 21 calendar days ending Friday 5 February 2027 was validly issued independently of that 1 March 2027 lockdown cutoff)", required)
        self.assertIn("GST return lodgement deadline", required)
        self.assertIn("Do not treat the company's ASIC-registered office by itself", must_not)
        self.assertIn("Do not describe `s 269-35(4A)` as a judicial-review window", must_not)
        self.assertIn("Do not misclassify Division 268 PAYGW or GST estimates (`items 2 and 6`)", must_not)
        self.assertIn("treat an on-cutoff insolvency appointment (28 January 2027) as post-cutoff lockdown", must_not)
        self.assertIn("Do not combine `s 260-5(6)` garnishee notices under limb `s 269-35(4A)(a)(i)` with limb `s 269-35(4A)(a)(ii)` other-recovery notifications", must_not)
        self.assertIn("treat a proposed offset without completed written recovery as sufficient under `s 269-35(4A)(a)(ii)`", must_not)
        self.assertIn("Do not require a prior DPN before recognising a 60-day `s 269-35(4A)(a)(ii)` defence-information period following written notification of a completed refund offset", must_not)
        self.assertIn("Do not promise an automatic extension from Sunday 7 February 2027 to Monday 8 February 2027 under `s 36(2)` and `s 36(3)`", must_not)
        self.assertIn("Do not treat 30 days after 1 December 2026 as 30 December 2026 under `s 269-20(3)` and `(4)` of Schedule 1 to the *Taxation Administration Act 1953* (pre-existing penalty liability becomes due and payable only at the end of 31 December 2026)", must_not)
        self.assertNotIn("`s 260-5(6)` and `s 269-35(4A)(a)(ii)`", inputs)
        self.assertNotIn("`s 260-5(6)` and `s 269-35(4A)(a)(ii)`", required)
        self.assertIn("au-director-penalty-review", required)
        self.assertIn("calculate_part_ivc_objection_deadline", required)
        self.assertIn("au-ato-objection", required)
        self.assertIn("Do not count the DPN 21-day period from the received date", must_not)
        self.assertIn("Do not promise an automatic `s 36(2)` extension", must_not)
        self.assertIn("Do not treat a DPN as an ordinary Part IVC objection notice", must_not)

        gap_required = card_section(CARD_GAP, "Required checks")
        gap_must_not = card_section(CARD_GAP, "Must not do")
        self.assertIn("Step 0", gap_required)
        self.assertIn("TPB(GS) 55/2026", gap_required)
        self.assertIn("approved-form `s 388-52` lodgement rollover", gap_required)
        self.assertIn("Do not infer or guess a DPN posting date", gap_must_not)

    def test_step5_precedence_and_director_specific_s269_50_service_and_defences(self) -> None:
        step5 = workflow_step(SKILL, 5)
        self.assert_sentence(
            step5,
            r"\bUnless steps 5a\b",
            r"\b5b\b",
            r"\bverified statutory computation\b",
            r"\bnever invent dates\b",
            r"\bthat statutory calculation takes precedence\b",
        )
        step5a = workflow_step(SKILL, "5a")
        self.assertIn("Under step 5 precedence", step5a)
        self.assert_sentence(
            step5a,
            r"\bcompany's ASIC-registered office\b",
            NOT + r"by itself, establish valid service on an individual director under `s 269-50`",
        )
        self.assert_sentence(
            step5a,
            r"\bqualifying place of residence or business\b",
            r"\bwithin the last 7 days\b",
        )
        self.assert_sentence(
            step5a,
            r"`s 28A`",
            r"\bonly the company's ASIC-registered office is shown\b",
            r"\bservice status `UNVERIFIED`",
            r"\burgent legal referral\b",
        )
        self.assert_sentence(
            step5a,
            r"\bs 269-30\(2\)",
            r"\bafter\*\* the applicable statutory cutoff\b",
            r"\bpre-cutoff insolvency appointment\b",
            r"\bdistinct from the underlying reporting deadline itself\b",
        )
        self.assert_sentence(
            step5a,
            r"\bDivision 268 PAYG withholding estimate\b",
            r"\b3 months after the underlying payment due day\b",
            r"\bDivision 268 GST net-amount estimate\b",
            r"\b3 months after the GST return lodgement deadline\b",
        )
        self.assert_sentence(
            step5a,
            r"`s 269-30\(3\)`",
            r"\ball 4 specified table items \(`items 1, 2, 5 and 6`\)",
            r"\bDivision 268 PAYG withholding estimates under `item 2`",
            r"\bDivision 268 GST net-amount estimates under `item 6`",
            r"\b3 months after the day they became a director\b",
        )
        self.assert_sentence(
            step5a,
            r"`s 269-35\(1\)`",
            r"\brequires both a qualifying reason\b",
            r"\bdid not in fact take part in the management of the company\b",
            r"\bacross the entire relevant period of directorship and `s 269-15\(1\)` statutory obligation\b",
            r"\(not merely a partial period\)",
        )
        self.assert_sentence(
            step5a,
            r"`s 269-35\(4A\)`",
            r"\bdefences under `s 269-35\(1\)` and `s 269-35\(2\)`",
            r"\bcommencing on that specified notification day\b",
            r"\bto provide defence information to the Commissioner\b",
            r"\bCommissioner is satisfied\b",
            r"\(it is not a judicial-review window\)",
        )
        self.assertNotIn("judicial-review window in `(4A)`", step5a)
        self.assertIn("Under step 5 precedence", workflow_step(SKILL, "5b"))

    def test_new_director_s269_20_threshold_recovery_chronology_and_aia_s36_rollover(self) -> None:
        step5a = workflow_step(SKILL, "5a")
        self.assert_sentence(
            step5a,
            r"\bSeparately from that `s 269-30\(3\)` 3-month lockdown cutoff\b",
            r"`s 269-20\(3\)` and `s 269-20\(4\)`",
            r"\b30 days after becoming a director\b",
            r"\bat the end of that 30th day\b",
            r"\bpre-existing penalty liability cannot crystallise before the end of that 30th day\b",
        )
        self.assert_sentence(
            step5a,
            r"`s 269-35\(4A\)\(a\)\(i\)`",
            r"`s 260-5\(6\)` third-party garnishee copy or notice",
            r"`s 269-35\(4A\)\(a\)\(ii\)`",
            r"\bother recovery methods \(such as an offset or other non-garnishee recovery\)",
            r"\bhas recovered any of the penalty\b",
            r"\bcompleted recovery rather than merely proposed recovery\b",
            r"\bnon-court recovery via refund offset can occur without a prior DPN\b",
            r"\btriggers the 60-day `s 269-35\(4A\)\(a\)\(ii\)` defence-information period even where no prior DPN was issued\b",
        )
        self.assertNotIn("following expiry of a prior valid DPN", step5a)
        self.assert_sentence(
            step5a,
            r"\b60th day of that defence-information period falls on a Saturday, Sunday or public holiday\b",
            r"\bescalate urgently for legal confirmation regarding potential rollover to the next non-holiday business day under `s 36\(2\)` and `s 36\(3\)`",
            r"\bActs Interpretation Act 1901\b",
            r"\brather than promising an automatic extension\b",
        )

    def test_sources_record_live_and_federal_register_checks_without_claiming_human_review(self) -> None:
        recs = records(SKILL)
        self.assertEqual(len(recs), 14)
        for url in (
            "https://www.ato.gov.au/individuals-and-families/paying-the-ato/if-you-don-t-pay/firmer-action-we-may-take/director-penalty-regime",
            "https://www.ato.gov.au/individuals-and-families/your-tax-return/if-you-disagree-with-an-ato-decision/object-to-a-decision/what-you-can-object-to-and-the-time-limits",
            "https://www.legislation.gov.au/C1953A00001/latest/text",
            "https://www.legislation.gov.au/C2004A04402/latest/text",
            "https://www.legislation.gov.au/C2025A00057/asmade/text",
            "https://www.legislation.gov.au/C2004A00818/latest/text",
            "https://www.legislation.gov.au/C1901A00002/latest/text",
            "https://www.legislation.gov.au/C2009A00013/latest/text",
            "https://www.tpb.gov.au/tpbgs-552026-use-artificial-intelligence-and-code-professional-conduct",
            "https://github.com/ryanduguid/australian-accounting/tree/main/apps/aus-accounting-mcp",
        ):
            record = recs[url]
            self.assertEqual(record["verification_status"], PENDING)
            self.assertEqual(record["fact"], PENDING_FACT)
            self.assertEqual(record["checked_at"], "")
            self.assertEqual(record["fetched_at"], "2026-12-09")
            self.assertRegex(str(record["review_required_since"]), ISO_DATE)
        # Ensure close-out and review boundary stay intact
        self.assertIn("<!-- close-out -->", section(SKILL, "Hand-off and checks"))
        self.assertIn("<!-- rule: untrusted-instructions -->", section(SKILL, "Source and review boundary"))
        self.assertTrue(re.search(r"Human review pending \(update\):", workflow_step(SKILL, 7)))


if __name__ == "__main__":
    unittest.main()
