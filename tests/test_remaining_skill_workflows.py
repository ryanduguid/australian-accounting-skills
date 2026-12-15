# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Behavioural workflow tests for the 10 remaining Australian accounting skills.

Each test reads the relevant workflow step or section and checks the statutory
provisions, domain invariants, boundary conditions, prohibitions and sibling
routes it must carry, using the shared helpers in skill_prose.py. Positive
workflow requirements are passed via `affirmed=` so a negated rule fails.
"""

from __future__ import annotations

import re
import unittest

from skill_prose import (
    DO_NOT,
    SKILLS,
    SkillProseAssertions,
    affirms,
    section,
    workflow_step,
)

AWARD = "au-award-underpayment-review"
DSSP = "au-dssp"
GST_REG = "au-gst-registration-review"
PRIVATE_RULING = "au-private-ruling-application"
PROP_DEV = "au-property-development-income"
ROLLOVERS = "au-restructure-rollovers"
TRANSFER_PRICING = "au-transfer-pricing"
TRAVEL = "au-travel-expenses"
TRUST_DEED = "au-trust-deed-review"
CONTRACTING_EXPORTS = "contracting-exports"


class _RoutingMixin(SkillProseAssertions):
    def assert_routes_to(self, text: str, *routes: str) -> None:
        """Each route is an affirmatively routed backticked sibling skill in `text` whose SKILL.md exists."""
        for route in routes:
            with self.subTest(route=route):
                self.assert_sentence(
                    text,
                    affirmed=(rf"\b(?:route|send|pass|carry|feed|feeds|go|goes|using)\b[^.]*?{re.escape(route)}",),
                )
                self.assertTrue((SKILLS / route.strip("`") / "SKILL.md").is_file())


class AwardUnderpaymentReviewTests(_RoutingMixin, unittest.TestCase):
    def test_records_coverage_and_classification_without_deciding(self) -> None:
        step1 = workflow_step(AWARD, 1)
        self.assert_carries(step1, "clause 4", "Fair Work Commission")
        self.assert_sentence(step1, DO_NOT + r"decide\b", r"\bcoverage\b")
        self.assert_sentence(
            step1,
            affirmed=(r"\bcarry the alternatives side by side\b", r"\bconditional\b"),
        )

        step2 = workflow_step(AWARD, 2)
        self.assert_carries(step2, "Schedule A")
        self.assert_sentence(step2, affirmed=(r"\bperson decides the classification\b",))
        self.assert_sentence(step2, affirmed=(r"\bschedule each level as a labelled alternative\b",))

    def test_sources_rates_per_period_and_forbids_extrapolation(self) -> None:
        step3 = workflow_step(AWARD, 3)
        self.assert_carries(step3, "FWO pay guide", "UNVERIFIED")
        self.assert_sentence(
            step3,
            r"\bmissing\b",
            affirmed=(r"\bmark that period `UNVERIFIED`", r"\bleave its amounts blank\b"),
        )
        self.assert_sentence(step3, DO_NOT + r"extrapolate from a later table\b")

    def test_recalculates_entitlements_and_isolates_set_off_without_netting_periods(self) -> None:
        step4 = workflow_step(AWARD, 4)
        self.assert_carries(step4, "casual loading", "penalty rates", "overtime", "leave loading")
        self.assert_sentence(step4, r"\broster is not evidence of hours worked\b")

        step5 = workflow_step(AWARD, 5)
        self.assert_sentence(step5, affirmed=(r"\blegal question for the lawyer\b",))
        self.assert_sentence(step5, affirmed=(r"\bShow the schedule before any set-off\b", r"\bconditional column\b"))
        self.assert_sentence(step5, DO_NOT + r"net one pay period's overpayment against another pay period's shortfall\b")

    def test_routes_downstream_obligations_and_flags_criminal_exposure_without_concluding(self) -> None:
        step6 = workflow_step(AWARD, 6)
        self.assert_sentence(step6, affirmed=(r"\bShow overpayments separately\b",))
        self.assert_sentence(step6, affirmed=(r"\bemployer's act\b",))

        step7 = workflow_step(AWARD, 7)
        self.assert_routes_to(
            step7,
            "`au-super-guarantee-charge`",
            "`stp-finalisation`",
            "`au-payroll-review`",
            "`au-payroll-tax-states`",
        )
        self.assert_sentence(step7, affirmed=(r"\bPass each amount\b", r"\bpay period it relates to\b", r"\bproposed payment date\b"))

        step8 = workflow_step(AWARD, 8)
        self.assert_carries(step8, "1 January 2025", "s 327A", "s 327B", "Voluntary Small Business Wage Compliance Code")
        self.assert_sentence(step8, r"\bhonest mistake is not\b")
        self.assert_sentence(step8, r"\bgive no view on intent, contravention or liability\b")


class DsspWorkflowTests(_RoutingMixin, unittest.TestCase):
    def test_separates_plans_and_checks_ruling_and_division_230_scope(self) -> None:
        step1 = workflow_step(DSSP, 1)
        self.assert_sentence(step1, affirmed=(r"\bKeep cash dividends, DRP purchases and DSSP or bonus-share allotments separate\b",))
        self.assert_sentence(step1, r"\bregistry label does not establish the tax treatment\b")

        step2 = workflow_step(DSSP, 2)
        self.assert_carries(step2, "Division 230", "CR 2023/61", "Argo")
        self.assert_sentence(step2, affirmed=(r"\bUnknown applicability prevents reliance\b",))
        self.assert_sentence(step2, r"\bdoes not establish every issuer's treatment\b")

    def test_keeps_drp_franking_separate_and_pro_rata_allocates_dssp_parcels(self) -> None:
        step3 = workflow_step(DSSP, 3)
        self.assert_carries(step3, "TD 2000/3")
        self.assert_sentence(step3, r"\bfranking credit is not additional reinvestment consideration\b")
        self.assert_sentence(step3, DO_NOT + r"transfer dividend franking credits into a DSSP row by analogy\b")

        step4 = workflow_step(DSSP, 4)
        self.assert_sentence(step4, affirmed=(r"\bAllocate DSSP bonus quantities\b", r"\bpro-rata basis\b", r"\binherited dates\b"))
        self.assert_sentence(step4, affirmed=(r"\bKeep pre-CGT parcels\b", r"\bfractional cash separate\b"))
        self.assert_sentence(step4, r"\bNeither foregone dividends nor market value automatically creates additional acquisition cost\b")

    def test_rolls_forward_balances_and_keeps_reduced_cost_base_distinct(self) -> None:
        step5 = workflow_step(DSSP, 5)
        self.assert_sentence(step5, affirmed=(r"\bRetain a rounding bridge\b", r"\bkeep reduced cost base distinct from cost base\b"))
        self.assert_sentence(step5, affirmed=(r"\bLabel these as arithmetic illustrations\b", r"\bkeep approved tax fields unverified\b"))


class GstRegistrationReviewTests(_RoutingMixin, unittest.TestCase):
    def test_reconciles_current_and_projected_turnover_with_statutory_exclusions(self) -> None:
        step1 = workflow_step(GST_REG, 1)
        self.assert_carries(step1, "ss 188-10 to 188-25", "s 188-25")
        self.assert_sentence(
            step1,
            affirmed=(r"\bReconcile separate current and projected GST turnover schedules\b",),
        )
        self.assert_sentence(
            step1,
            affirmed=(r"\b12 months ending that month\b", r"\bthat month and the next 11\b"),
        )
        self.assert_sentence(step1, affirmed=(r"\bSeparate input-taxed supplies from GST-free supplies\b",))
        self.assert_sentence(
            step1,
            affirmed=(r"\bApply the GST Act s 188-25 capital-asset and closure exclusions to projected turnover only\b",),
        )
        self.assert_sentence(step1, r"\bfinancial-year revenue total alone is insufficient\b")

    def test_leaves_elections_to_human_and_blocks_inferred_credits(self) -> None:
        step2 = workflow_step(GST_REG, 2)
        self.assert_sentence(step2, affirmed=(r"\bLeave any application or election to an authorised human\b",))

        step3 = workflow_step(GST_REG, 3)
        self.assert_sentence(step3, affirmed=(r"\bDistinguish supplier statements from established entitlement\b",))

        step4 = workflow_step(GST_REG, 4)
        self.assert_sentence(step4, affirmed=(r"\bReview tax invoices, adjustments and creditable purpose\b",))
        self.assert_sentence(step4, affirmed=(r"\bRoute property transactions to specialist review\b",))

        hand_off = section(GST_REG, "Hand-off and checks")
        self.assert_sentence(hand_off, DO_NOT + r"infer a GST credit solely from a ledger code or supplier ABN\b")


class PrivateRulingApplicationTests(_RoutingMixin, unittest.TestCase):
    def test_screens_eligibility_declining_grounds_and_routes(self) -> None:
        step1 = workflow_step(PRIVATE_RULING, 1)
        self.assert_carries(
            step1,
            "section 359-5",
            "section 357-55",
            "section 359-35(2) and (3)",
            "section 357-105",
            "section 357-110",
            "PS LA 2008/3 paragraph 101",
        )
        self.assert_sentence(step1, affirmed=(r"\bConfirm that a private ruling is the right product\b",))
        self.assert_routes_to(step1, "`au-return-amendment`", "`au-ato-objection`")

    def test_requires_full_fact_document_matrix_and_related_entity_map(self) -> None:
        step2 = workflow_step(PRIVATE_RULING, 2)
        self.assert_carries(step2, "PS LA 2008/3 paragraph 116")
        self.assert_sentence(step2, r"\bwill not rule on a hypothetical\b")
        self.assert_sentence(step2, affirmed=(r"\bBuild a fact-to-document matrix\b",))
        self.assert_sentence(step2, r"\bAdd no fact the documents do not support\b")

        step3 = workflow_step(PRIVATE_RULING, 3)
        self.assert_carries(step3, "section 359-30")
        self.assert_sentence(
            step3,
            r"\bindirect tax or excise ruling\b",
            affirmed=(r"\bapplies to the beneficiaries\b", r"\breplacement trustee\b"),
        )

    def test_frames_neutral_questions_and_routes_contention_research(self) -> None:
        step4 = workflow_step(PRIVATE_RULING, 4)
        self.assert_sentence(step4, affirmed=(r"\bWrite one issue per question\b", r"\byes or no answer\b"))
        self.assert_sentence(step4, affirmed=(r"\bTest each question for a premise that assumes the answer\b",))
        self.assert_sentence(step4, affirmed=(r"\bRewrite it as a neutral question\b",))

        step5 = workflow_step(PRIVATE_RULING, 5)
        self.assert_sentence(step5, affirmed=(r"\brecord any contrary view\b",))
        self.assert_routes_to(step5, "`au-tax-research`")

    def test_records_binding_effect_approved_form_and_objection_limits(self) -> None:
        step6 = workflow_step(PRIVATE_RULING, 6)
        self.assert_carries(step6, "section 359-25", "section 357-60", "section 359-20", "PS LA 2008/3 paragraph 94")
        self.assert_sentence(step6, affirmed=(r"\breturns and activity statements must still be lodged by their due dates\b",))

        step7 = workflow_step(PRIVATE_RULING, 7)
        self.assert_carries(step7, "section 359-10", "PS LA 2008/3 paragraph 90")
        self.assert_sentence(step7, affirmed=(r"\bapplicant's written declaration\b", r"\btrue and correct\b"))

        step8 = workflow_step(PRIVATE_RULING, 8)
        self.assert_carries(step8, "section 359-50", "section 359-60", "section 14ZVA")
        self.assert_sentence(step8, r"\bnot available once an assessment exists\b")
        self.assert_routes_to(step8, "`au-ato-objection`")


class PropertyDevelopmentIncomeTests(_RoutingMixin, unittest.TestCase):
    def test_builds_chronology_and_tests_all_three_characterisations_without_choosing(self) -> None:
        step1 = workflow_step(PROP_DEV, 1)
        self.assert_sentence(step1, affirmed=(r"\bBuild a dated chronology\b",))
        self.assert_sentence(step1, r"\bnone overrides another\b", affirmed=(r"\bconflict goes to the reviewer\b",))

        step2 = workflow_step(PROP_DEV, 2)
        self.assert_carries(step2, "TR 92/3", "TD 92/124")
        self.assert_sentence(
            step2,
            r"\bwithout choosing one\b",
            affirmed=(
                r"\bSet out the 3 characterisations\b",
                r"\bmere realisation of a capital asset\b",
                r"\bisolated profit-making undertaking or plan\b",
                r"\bbusiness of property development\b",
            ),
        )

    def test_builds_lot_factors_matrix_and_splits_changed_intention_without_estimating(self) -> None:
        step3 = workflow_step(PROP_DEV, 3)
        self.assert_carries(step3, "TR 92/3", "Commissioner of Taxation v Morton [2026] FCAFC 31")
        self.assert_sentence(step3, affirmed=(r"\bPrepare a separate factors matrix for each sold lot\b",))
        self.assert_sentence(step3, r"\bWeigh nothing in isolation and record no conclusion\b")
        self.assert_sentence(step3, r"\breviewer question, not support\b")

        step4 = workflow_step(PROP_DEV, 4)
        self.assert_sentence(
            step4,
            DO_NOT + r"estimate a value\b",
            affirmed=(r"\bsplit between a capital gain and ordinary income\b",),
        )
        self.assert_sentence(step4, affirmed=(r"\bkeep sold and retained lots on separate rows\b",))

    def test_prepares_conditional_workpapers_and_routes_indirect_taxes(self) -> None:
        step5 = workflow_step(PROP_DEV, 5)
        self.assert_carries(step5, "s 70-10")
        self.assert_sentence(step5, r"\bCGT discount, small business concessions and main residence exemption do not apply to trading stock\b")
        self.assert_sentence(step5, affirmed=(r"\bavoid taxing the same amount twice\b",))
        self.assert_routes_to(step5, "`au-capital-gains`", "`au-small-business-cgt`")

        step6 = workflow_step(PROP_DEV, 6)
        self.assert_routes_to(step6, "`au-gst-property`", "`au-transfer-duty`", "`au-land-tax`")
        self.assert_sentence(step6, DO_NOT + r"apply for one\b")


class RestructureRolloversTests(_RoutingMixin, unittest.TestCase):
    def test_maps_structure_and_compares_pathways_without_choosing(self) -> None:
        step1 = workflow_step(ROLLOVERS, 1)
        self.assert_sentence(step1, affirmed=(r"\bMap the structure before and after each step\b", r"\bultimate economic ownership\b"))
        self.assert_sentence(step1, DO_NOT + r"infer a step the documents do not show\b")

        step2 = workflow_step(ROLLOVERS, 2)
        self.assert_sentence(step2, affirmed=(r"\bspecialist tax adviser chooses\b",))
        self.assert_sentence(step2, r"\bnever as passed on the client's statement\b", DO_NOT + r"restate a numeric test from memory\b")

    def test_covers_subdivision_328_g_122_a_122_b_and_division_615(self) -> None:
        step3 = workflow_step(ROLLOVERS, 3)
        self.assert_carries(step3, "Subdivision 328-G", "section 328-430", "LCR 2016/3", "section 328-435")
        self.assert_sentence(step3, affirmed=(r"\bexclusion of exempt and complying superannuation entities\b",))

        step4 = workflow_step(ROLLOVERS, 4)
        self.assert_carries(
            step4,
            "Subdivision 122-A",
            "Subdivision 122-B",
            "section 122-15 or 122-125",
            "section 122-20",
            "section 122-25",
            "sections 122-130 to 122-140",
        )
        self.assert_sentence(step4, affirmed=(r"\bnon-redeemable shares\b", r"\bsame capacity\b"))

        step5 = workflow_step(ROLLOVERS, 5)
        self.assert_carries(step5, "Division 615", "section 615-5", "section 615-20", "Subdivision 615-B")

    def test_keeps_missing_values_unknown_flags_part_iva_and_excludes_unenacted_budget_rollover(self) -> None:
        step6 = workflow_step(ROLLOVERS, 6)
        self.assert_carries(step6, "subsection 40-340(1)")
        self.assert_sentence(step6, r"\bmissing cost or market value is unknown, not zero\b")

        step8 = workflow_step(ROLLOVERS, 8)
        self.assert_carries(step8, "Part IVA", "Subdivision 126-Z", "1 July 2027 to 30 June 2030")
        self.assert_sentence(step8, affirmed=(r"\bflag Part IVA for the specialist on every pathway\b",))
        self.assert_sentence(step8, r"\b2 December 2026\b", r"\b1 January 2027\b")
        self.assert_sentence(step8, DO_NOT + r"use Subdivision 126-Z in a current-law matrix for transfers before 1 July 2027\b")

        step9 = workflow_step(ROLLOVERS, 9)
        self.assert_routes_to(
            step9,
            "`au-transfer-duty`",
            "`au-gst-property`",
            "`au-gst-registration-review`",
            "`div7a-compliance`",
            "`au-small-business-cgt`",
            "`au-capital-gains`",
            "`au-trust-deed-review`",
            "`au-trust-distributions`",
        )


class TransferPricingTests(_RoutingMixin, unittest.TestCase):
    def test_reconciles_dealings_and_compares_agreements_with_actual_conduct(self) -> None:
        step1 = workflow_step(TRANSFER_PRICING, 1)
        self.assert_sentence(
            step1,
            affirmed=(r"\bReconcile related-party dealings\b", r"\bcounterparty, type, currency and period\b", r"\bledger and financial statements\b"),
        )
        self.assert_sentence(step1, affirmed=(r"\bSeparate domestic transactions and unrelated dealings\b",))

        step2 = workflow_step(TRANSFER_PRICING, 2)
        self.assert_sentence(step2, affirmed=(r"\bCompare agreements with actual conduct\b", r"\bfunctions, assets and risks\b"))
        self.assert_sentence(step2, affirmed=(r"\bRecord discrepancies before relying on a pricing method\b",))

    def test_forbids_inventing_comparables_and_preserves_specialist_boundary(self) -> None:
        step3 = workflow_step(TRANSFER_PRICING, 3)
        self.assert_sentence(step3, DO_NOT + r"invent comparable transactions, database results or an arm's-length margin\b")

        step4 = workflow_step(TRANSFER_PRICING, 4)
        self.assert_sentence(
            step4,
            affirmed=(r"\binternational-dealings and country-by-country\b", r"\breconcile proposed disclosures to the transaction register\b"),
        )
        self.assert_sentence(step4, affirmed=(r"\bFinancing, intangibles and restructures remain specialist decisions\b",))

        hand_off = section(TRANSFER_PRICING, "Hand-off and checks")
        self.assert_sentence(hand_off, r"\bgives no compliance certification\b")


class TravelExpensesTests(_RoutingMixin, unittest.TestCase):
    def test_characterises_trips_and_separates_living_away_from_home(self) -> None:
        step1 = workflow_step(TRAVEL, 1)
        self.assert_carries(step1, "TR 2021/1", "TR 2021/4", "Commissioner of Taxation v Hall [2026] FCAFC 43")
        self.assert_sentence(step1, affirmed=(r"\bCharacterise each trip before scheduling costs\b",))
        self.assert_sentence(step1, affirmed=(r"\bkeep any home-to-work trip argued from working at home unresolved\b",))
        self.assert_routes_to(step1, "`au-car-expenses`")

        step2 = workflow_step(TRAVEL, 2)
        self.assert_carries(step2, "TR 2021/4", "PCG 2021/3")
        self.assert_sentence(step2, affirmed=(r"\bSeparate travelling on work from living away from home\b",))
        self.assert_sentence(step2, r"\bname of an allowance does not decide\b")

    def test_removes_reimbursements_and_apportions_mixed_trips(self) -> None:
        step3 = workflow_step(TRAVEL, 3)
        self.assert_sentence(step3, affirmed=(r"\bremove amounts the employer paid or reimbursed\b",))
        self.assert_sentence(step3, affirmed=(r"\bKeep unsupported lines open rather than estimating them\b",))

        step4 = workflow_step(TRAVEL, 4)
        self.assert_carries(step4, "TR 2021/4", "TR 2024/3")
        self.assert_sentence(step4, r"\bPrivate days, add-on holidays and an accompanying person's costs are not work costs\b")
        self.assert_sentence(step4, r"\bsome work during a trip does not by itself support the full airfare\b")

    def test_tests_allowance_substantiation_diaries_and_standard_deduction_comparison(self) -> None:
        step5 = workflow_step(TRAVEL, 5)
        self.assert_carries(step5, "TD 2026/4", "TR 2004/6", "s 900-50", "s 900-55")
        self.assert_sentence(step5, r"\breasonable amount is not an automatic deduction\b")
        self.assert_sentence(step5, affirmed=(r"\boverseas accommodation must be substantiated\b",))

        step6 = workflow_step(TRAVEL, 6)
        self.assert_carries(step6, "s 900-150", "UNVERIFIED")
        self.assert_sentence(step6, DO_NOT + r"create or backdate a diary\b")

        step7 = workflow_step(TRAVEL, 7)
        self.assert_routes_to(
            step7,
            "`au-payroll-review`",
            "`stp-finalisation`",
            "`fbt-annual-workflow`",
            "`div7a-compliance`",
        )

        step8 = workflow_step(TRAVEL, 8)
        self.assert_carries(step8, "2026-27", "Item 17 of Schedule 4", "Treasury Laws Amendment (Tax Reform No. 1) Act 2026")
        self.assert_sentence(step8, affirmed=(r"\bcompare all itemised claims\b", r"\bmaximum standard deduction\b"))
        self.assert_routes_to(step8, "`au-car-expenses`", "`au-wfh-deductions`", "`au-individual-return`", "`au-sole-trader`")


class TrustDeedReviewTests(_RoutingMixin, unittest.TestCase):
    def test_abstracts_deed_and_tests_variations_and_vesting(self) -> None:
        step1 = workflow_step(TRUST_DEED, 1)
        self.assert_sentence(
            step1,
            DO_NOT + r"assume it\b",
            affirmed=(r"\bRecord a missing page, schedule, variation or signature as missing\b",),
        )

        step2 = workflow_step(TRUST_DEED, 2)
        self.assert_sentence(step2, affirmed=(r"\bQuote the clause number and paraphrase without interpreting\b",))
        self.assert_sentence(step2, affirmed=(r"\bambiguous\b", r"\brecord a question rather than a reading\b"))
        self.assert_routes_to(step2, "`au-transfer-duty`", "`au-land-tax`")

        step3 = workflow_step(TRUST_DEED, 3)
        self.assert_carries(step3, "TD 2012/21", "CGT events E1 and E2")
        self.assert_sentence(
            step3,
            affirmed=(r"\bvariation without execution evidence stays unverified\b", r"\bshows both the earlier and the varied clause\b"),
        )

        step4 = workflow_step(TRUST_DEED, 4)
        self.assert_carries(step4, "TR 2018/6")
        self.assert_sentence(step4, r"\btoo late to change the vesting date or clause once the trust has vested\b", r"\bno longer has discretionary powers\b")

    def test_records_elections_checks_streaming_readiness_and_keeps_scope_tight(self) -> None:
        step5 = workflow_step(TRUST_DEED, 5)
        self.assert_sentence(step5, r"\btrust's name establishes nothing\b")
        self.assert_sentence(step5, DO_NOT + r"repeat that screen here\b")
        self.assert_routes_to(step5, "`au-trust-distributions`")

        step6 = workflow_step(TRUST_DEED, 6)
        self.assert_carries(step6, "Subdivision 115-C", "Subdivision 207-B")
        self.assert_sentence(step6, affirmed=(r"\bwhere the deed sets an earlier date\b", r"\bcomply with the deed\b"))

        step7 = workflow_step(TRUST_DEED, 7)
        self.assert_routes_to(step7, "`au-smsf-year-end`", "`au-trust-distributions`", "`div7a-compliance`")

        hand_off = section(TRUST_DEED, "Hand-off and checks")
        self.assert_sentence(hand_off, DO_NOT + r"draft, date or sign a resolution or variation\b")


class ContractingExportsTests(_RoutingMixin, unittest.TestCase):
    def test_fixes_cutoff_and_routes_each_export_to_owning_sibling_skill(self) -> None:
        step1 = workflow_step(CONTRACTING_EXPORTS, 1)
        self.assert_sentence(step1, affirmed=(r"\bshare one period end and one basis\b",))
        self.assert_sentence(step1, affirmed=(r"\bre-export rather than reconcile the gap\b",))

        step2 = workflow_step(CONTRACTING_EXPORTS, 2)
        self.assert_routes_to(
            step2,
            "`contract-cost-tracking`",
            "`wip-over-under-billing`",
            "`progress-claim-preparation`",
            "`retention-schedule`",
            "`plant-and-equipment-costing`",
            "`fuel-tax-credits`",
            "`payroll-tax-contractors`",
            "`coal-lsl-levy`",
            "`contractor-super-tpar`",
        )

    def test_enforces_explicit_csv_parsing_and_detail_row_filtering(self) -> None:
        step3 = workflow_step(CONTRACTING_EXPORTS, 3)
        self.assert_sentence(step3, affirmed=(r"\bParse dates against a stated format\b",))
        self.assert_sentence(step3, affirmed=(r"\bForce text on job codes, cost codes, asset IDs and ABNs\b",))
        self.assert_sentence(step3, affirmed=(r"\bStrip any byte order mark\b",))

        step4 = workflow_step(CONTRACTING_EXPORTS, 4)
        self.assert_sentence(step4, affirmed=(r"\bfilter to detail rows or you will double count\b",))

    def test_enforces_completeness_hygiene_manifest_and_reexport_boundary(self) -> None:
        step5 = workflow_step(CONTRACTING_EXPORTS, 5)
        self.assert_sentence(step5, affirmed=(r"\bPayroll by employee total equals payroll by job total\b", r"\bto the cent\b"))
        self.assert_sentence(step5, affirmed=(r"\bCompare each export's row count to the on-screen count\b",))

        step6 = workflow_step(CONTRACTING_EXPORTS, 6)
        self.assert_sentence(step6, affirmed=(r"\bList unassigned or blank job codes\b", r"\bflagged closed\b"))
        self.assert_sentence(step6, DO_NOT + r"reallocate them yourself\b")

        step7 = workflow_step(CONTRACTING_EXPORTS, 7)
        self.assert_sentence(step7, affirmed=(r"\bmissing timestamp leaves the manifest incomplete\b",))
        self.assert_sentence(step7, r"\bsmall difference is not evidence of rounding\b")
        self.assert_sentence(step7, affirmed=(r"\bfilter change requires a re-export\b",))

        step8 = workflow_step(CONTRACTING_EXPORTS, 8)
        self.assert_carries(step8, "{entity}-{export}-{period-end YYYY-MM-DD}-{basis}.csv", "outside any git repository")

        boundaries = section(CONTRACTING_EXPORTS, "Boundaries")
        self.assert_sentence(boundaries, DO_NOT + r"patch numbers, re-key totals or fill a gap with an estimate\b")


class PolarityGuardTests(SkillProseAssertions, unittest.TestCase):
    def test_inverted_positive_rules_fail_affirmed_assertions(self) -> None:
        cases = [
            (
                "Apply the GST Act s 188-25 capital-asset and closure exclusions to projected turnover only.",
                "Do not apply the GST Act s 188-25 capital-asset and closure exclusions to projected turnover only.",
                r"\bApply the GST Act s 188-25 capital-asset and closure exclusions to projected turnover only\b",
            ),
            (
                "Tie each line to its receipt and remove amounts the employer paid or reimbursed.",
                "Do not remove amounts the employer paid or reimbursed.",
                r"\bremove amounts the employer paid or reimbursed\b",
            ),
            (
                "Parse dates against a stated format.",
                "Never parse dates against a stated format.",
                r"\bParse dates against a stated format\b",
            ),
            (
                "Show overpayments separately.",
                "Do not show overpayments separately.",
                r"\bShow overpayments separately\b",
            ),
        ]
        for positive, inverted, pattern in cases:
            with self.subTest(pattern=pattern):
                self.assertTrue(affirms(positive, pattern))
                self.assertFalse(affirms(inverted, pattern))
                self.assert_sentence(positive, affirmed=(pattern,))

                class _Check(SkillProseAssertions, unittest.TestCase):
                    def runTest(self) -> None:
                        self.assert_sentence(inverted, affirmed=(pattern,))

                result = unittest.TestResult()
                _Check().run(result)
                self.assertFalse(result.wasSuccessful(), f"inverted text unexpectedly passed: {inverted!r}")

    def test_negated_route_fails_assert_routes_to(self) -> None:
        negated = "Do not route to `au-car-expenses`."

        class _RouteCheck(_RoutingMixin, unittest.TestCase):
            def runTest(self) -> None:
                self.assert_routes_to(negated, "`au-car-expenses`")

        result = unittest.TestResult()
        _RouteCheck().run(result)
        self.assertFalse(result.wasSuccessful(), f"negated route unexpectedly passed: {negated!r}")


if __name__ == "__main__":
    unittest.main()
