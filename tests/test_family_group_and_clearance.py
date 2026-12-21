# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Behavioral and contract checks for au-family-group-engagement and au-professional-clearance."""

from __future__ import annotations

import json
import unittest
from pathlib import Path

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
from test_skill_metadata import DESCRIPTION_LIMIT, front_matter

REPOSITORY = Path(__file__).resolve().parents[1]
FAM_SKILL = "au-family-group-engagement"
CLR_SKILL = "au-professional-clearance"


class FamilyGroupEngagementTests(SkillProseAssertions, unittest.TestCase):
    def test_front_matter_matches_directory_and_length_cap(self) -> None:
        meta = front_matter(REPOSITORY / ".claude" / "skills" / FAM_SKILL / "SKILL.md")
        self.assertEqual(meta["name"], FAM_SKILL)
        self.assertLessEqual(len(meta["description"]), DESCRIPTION_LIMIT)

    def test_stop_gate_and_seven_legal_client_distinctions(self) -> None:
        stop_step = workflow_step(FAM_SKILL, 1)
        self.assert_sentence(stop_step, DO_NOT + r"submit Tax File Numbers\b", r"\bidentity documents\b",
                             r"\bunapproved external AI\b")
        map_step = workflow_step(FAM_SKILL, 2)
        self.assert_sentence(map_step, r"\bA family group is \*\*not\*\* a single legal client\b")
        for token in (
            "(1) Instructing individual:",
            "(2) Each separate legal client / entity:",
            "(3) Authorised persons to instruct per entity:",
            "(4) Governance and beneficial-interest roles:",
            "(5) Fee-paying entity allocation:",
            "(6) AML/CTF designated-service screening and beneficial-ownership triage",
            "(7) Cross-entity confidentiality permissions, conflicts and AI governance:",
        ):
            self.assertIn(token, map_step)
        self.assert_sentence(
            map_step,
            DO_NOT + r"assume a company director's or family controller's authority extends automatically\b",
            r"\bdiscretionary trust\b",
            r"\bSMSF\b",
            r"\bspouse or adult child\b",
        )
        self.assert_sentence(
            map_step,
            r"\bTranche 2 of the AML/CTF reforms does " + NOT + r"automatically regulate every bookkeeping, BAS preparation or routine tax-return engagement\b",
        )
        for existing_aml_skill in (
            "`au-aml-ctf-designated-services`",
            "`au-aml-ctf-risk-assessment`",
            "`au-aml-ctf-client-coverage`",
            "`au-aml-ctf-cdd-reliance`",
        ):
            self.assertIn(existing_aml_skill, map_step)
        self.assert_sentence(
            map_step,
            r"\bs 36 of the \*Anti-Money Laundering and Counter-Terrorism Financing Act 2006\*",
            r"\bconditional relief\b",
            NOT + r"grant a blanket exemption\b",
        )
        self.assert_sentence(
            map_step,
            r"`s 36\(1\)\(b\)` and `s 36\(3\)` of the \*Anti-Money Laundering and Counter-Terrorism Financing Act 2006\* disapply \*\*both\*\* `s 28\(1\)`",
            r"`s 30\(2\)\(b\)`",
            r"`s 36\(4\)` expressly re-applies \*\*only `s 28\(1\)`\*\*",
            r"`s 36\(4\)\(b\)`",
            r"\bsignificant change in the nature and purpose of the business relationship\b",
            r"`s 36\(2\)` pre-commencement customer status ceases when the reporting entity \*\*complies with `s 28\(1\)`\*\*",
            r"\bdisapplication ends\b",
        )
        self.assert_sentence(
            map_step,
            r"\bremaining ongoing customer due diligence duties under `s 30`",
            r"`s 41`",
        )
        self.assert_sentence(
            map_step,
            r"\bRoute \*\*all\*\* designated-service customers \(including pre-commencement customers\)",
            r"\bexisting 4 `au-aml-ctf-\*` skills\b",
        )
        self.assert_sentence(map_step, r"\bs 5 of the \*Anti-Money Laundering and Counter-Terrorism Financing Act 2006\*", r"\b25% or more\b", r"\bcontrol without ownership\b")
        self.assert_sentence(map_step, r"\bs 6-3 of the \*Anti-Money Laundering and Counter-Terrorism Financing Rules 2025\*")
        self.assertIn("`au-ai-governance-tpb-privacy`", map_step)

    def test_apes_305_and_code_determination_section_45_boundary(self) -> None:
        step = workflow_step(FAM_SKILL, 3)
        self.assertIn("effective 1 January 2025", step)
        self.assertIn("27 November 2026", step)
        self.assert_sentence(
            step,
            r"`APES 305` paragraph 5\.2 identifies \*\*factors to consider\*\*",
            r"\bany changes to legal or regulatory requirements\b",
            NOT + r"categorically require fresh written confirmation\b",
            r"\bconservative firm policy\b",
        )
        self.assertNotIn("significant changes to standards, legal or regulatory requirements", step)
        self.assertIn("sections 100 and 151(2)", step)
        self.assertIn("transitional 30-day deadline measured from that application date", step)
        self.assertIn("1 October 2026", step)
        self.assertIn("within 30 days of the event", step)
        self.assertIn("as soon as reasonably practicable after the event", step)
        self.assertIn("at the time of the inquiry", step)
        self.assertIn("engagement or re-engagement", step)
        self.assert_sentence(
            step,
            r"\bsection 45 of the \*Tax Agent Services \(Code of Professional Conduct\) Determination 2024\*",
            NOT + r"require a single combined multi-entity engagement letter\b",
        )
        self.assertIn("`au-professional-clearance`", step)
        self.assertIn("`au-client-acceptance`", step)
        self.assertIn("s 36(2)", section(FAM_SKILL, "Hand-off and checks"))
        out_step = workflow_step(FAM_SKILL, 4)
        self.assertIn("Entity and authority matrix:", out_step)
        self.assertIn("Draft engagement-schedule matrix:", out_step)
        self.assert_sentence(
            skill_text(FAM_SKILL),
            DO_NOT + r"treat a family group as one legal client\b",
            r"\bnever declare engagement terms legally binding\b",
        )

    def test_group_map_separates_capacity_history_and_unverified_appointments(self) -> None:
        step = workflow_step(FAM_SKILL, 4)
        self.assert_sentence(step, r"one row per relationship and capacity")
        self.assert_sentence(step, r"effective dates", r"source and pinpoint", r"evidence status")
        self.assert_sentence(step, r"own affairs separate from each trustee capacity")
        self.assert_sentence(step, r"missing or conflicting links", r"`UNVERIFIED`", r"retain competing records")
        self.assert_sentence(step, r"both ends", r"entity register", r"unmatched codes")
        self.assert_sentence(step, r"Never infer authority to instruct or share information")
        example = (REPOSITORY / "docs" / "prompt-library.md").read_text(encoding="utf-8").split("## 10. ", 1)[1]
        for link, result in (
            ("P | Instructs for C's own accounts", "Supported for that work only"),
            ("C | Trustee for T", "Ended"),
            ("D | Proposed trustee for T", "`UNVERIFIED`"),
            ("C | Trustee for U", "Role evidenced. Instructions unresolved"),
        ):
            with self.subTest(link=link):
                row = next(line for line in example.splitlines() if line.startswith(f"| {link} |"))
                self.assertEqual(row.split("|")[-2].strip(), result)
        self.assertIn("M1 does not cover T or U", example)

    def test_sources_index_and_card_and_keywords(self) -> None:
        text = skill_text(FAM_SKILL)
        indexed = records(FAM_SKILL)
        expected_urls = {
            "https://apesb.org.au/standards-guidance/terms-of-engagement/",
            "https://apesb.org.au/standards-guidance/apes-110-code-of-ethics/",
            "https://www.tpb.gov.au/tpb-gs-34-2019-letters-engagement",
            "https://www.tpb.gov.au/tpb-gs-54-2024-keeping-your-clients-informed",
            "https://www.tpb.gov.au/tpb-gs-42-2022-proof-identity-requirements-client-verification",
            "https://www.tpb.gov.au/tpbgs-552026-use-artificial-intelligence-and-code-professional-conduct",
            "https://www.legislation.gov.au/C2009A00013/latest/text",
            "https://www.legislation.gov.au/F2024L00849/latest/text",
            "https://www.legislation.gov.au/C2006A00169/latest",
            "https://www.legislation.gov.au/F2025L01026/latest",
            "https://www.austrac.gov.au/industry-and-business/obligations-and-guidance/your-amlctf-program/customer-due-diligence/initial-customer-due-diligence/initial-customer-due-diligence-guides-customer-type/initial-cdd-trust",
            "https://www.legislation.gov.au/C2004A03712/latest/text",
        }
        self.assertEqual(set(indexed), expected_urls)
        for url in expected_urls:
            with self.subTest(url=url):
                self.assertIn(f"]({url})", text)
                record = indexed[url]
                self.assertEqual(record["verification_status"], PENDING)
                self.assertEqual(record["checked_at"], "")
                self.assertEqual(record["fact"], PENDING_FACT)
                self.assertRegex(str(record["review_required_since"]), ISO_DATE)
        keywords = json.loads((REPOSITORY / "hooks" / "skill-keywords.json").read_text(encoding="utf-8"))
        self.assertIn(FAM_SKILL, keywords)
        required = card_section("au-family-group-engagement-seven-distinctions-and-aml-boundary", "Required checks")
        self.assertIn("single family client", required)
        self.assertIn("au-aml-ctf-designated-services", required)
        self.assertIn("pre-commencement customers", required)
        self.assertIn("s 30(2)(b)", required)
        self.assertIn("only `s 28(1)`", required)
        self.assertIn("s 36(2)", required)
        self.assertIn("complies with `s 28(1)`", required)
        self.assertIn("s 36(4)(b)", required)
        self.assertIn("significant change in the nature and purpose of the business relationship", required)
        self.assertIn("factors to consider", required)
        self.assertIn("**any** changes to legal or regulatory requirements", required)
        self.assertIn("sections 100 and 151(2)", required)
        self.assertIn("1 October 2026", required)
        self.assertIn("does NOT mandate a single combined multi-entity engagement", required)


class ProfessionalClearanceTests(SkillProseAssertions, unittest.TestCase):
    def test_front_matter_matches_directory_and_length_cap(self) -> None:
        meta = front_matter(REPOSITORY / ".claude" / "skills" / CLR_SKILL / "SKILL.md")
        self.assertEqual(meta["name"], CLR_SKILL)
        self.assertLessEqual(len(meta["description"]), DESCRIPTION_LIMIT)

    def test_clearance_request_unanswered_handling_and_non_member_scope(self) -> None:
        stop_step = workflow_step(CLR_SKILL, 1)
        self.assert_sentence(stop_step, DO_NOT + r"enter Tax File Numbers\b", r"\bunapproved external AI\b")
        auth_step = workflow_step(CLR_SKILL, 2)
        self.assert_sentence(
            auth_step,
            r"\bAUST 320\.2\.1` extends the Section 320 obligations of a \*\*Member in Public Practice\*\*",
            NOT + r"independently bind a non-Member predecessor accountant to `APES 110`, `R320\.7` or `R320\.8\(b\)`",
        )
        self.assertIn("320.5 A1", auth_step)
        self.assert_sentence(
            auth_step,
            r"\bR320\.8\(b\)` requires a predecessor who is a \*\*Member in Public Practice\*\*",
            NOT + r"independently bind the non-Member predecessor to `R320\.8\(b\)`",
        )
        self.assert_sentence(auth_step, DO_NOT + r"contact or transmit any request\b")

        draft_step = workflow_step(CLR_SKILL, 3)
        for ref in ("R320.4", "320.4 A4", "R320.7", "320.7 A1"):
            self.assertIn(ref, draft_step)
        self.assert_sentence(
            draft_step,
            r"\bAUST 320\.2\.1` obligates the incoming Member under `APES 110` Section 320",
            NOT + r"independently bind the non-Member predecessor to `R320\.7`",
        )

        threat_step = workflow_step(CLR_SKILL, 4)
        self.assert_sentence(
            threat_step,
            r"\bprofessional clearance is " + NOT + r"the predecessor accountant's permission to accept an engagement\b",
        )
        self.assert_sentence(
            threat_step,
            r"\bunanswered, ignored or delayed clearance request does " + NOT + r"automatically prohibit acceptance\b",
        )
        self.assert_sentence(threat_step, r"\bR320\.6\b", r"\bother reasonable steps\b")
        self.assertNotIn("320.4 A5", skill_text(CLR_SKILL))

    def test_ownership_working_papers_and_lien_limits(self) -> None:
        step = workflow_step(CLR_SKILL, 5)
        self.assert_sentence(step, DO_NOT + r"promise automatic transfer of every file\b")
        self.assertIn("TPB(GS) 07/2011", step)
        self.assertIn("https://www.charteredaccountantsanz.com/", step)
        self.assert_sentence(step, r"\bworking documents belong to the practitioner\b")
        self.assert_sentence(step, r"\bs 286 of the \*Corporations Act 2001\*", r"\blien cannot be exercised\b")
        handoff = workflow_step(CLR_SKILL, 6)
        self.assertIn("Clearance status log", handoff)
        self.assertIn("Blank acceptance decision block", handoff)
        self.assertIn("`au-client-acceptance`", handoff)
        self.assertIn("`au-family-group-engagement`", handoff)
        self.assert_sentence(section(CLR_SKILL, "Hand-off and checks"), r"\bwithout promising automatic handover of all records\b")

    def test_sources_index_and_card_and_keywords(self) -> None:
        text = skill_text(CLR_SKILL)
        indexed = records(CLR_SKILL)
        expected_urls = {
            "https://apesb.org.au/standards-guidance/apes-110-code-of-ethics/",
            "https://www.tpb.gov.au/tpb-gs-07-2011-claiming-lien-over-client-property",
            "https://www.tpb.gov.au/tpbgs-552026-use-artificial-intelligence-and-code-professional-conduct",
            "https://www.legislation.gov.au/C2009A00013/latest/text",
            "https://www.legislation.gov.au/F2024L00849/latest/text",
            "https://www.legislation.gov.au/C2004A00818/latest/text",
            "https://www.legislation.gov.au/C2006A00169/latest",
        }
        self.assertEqual(set(indexed), expected_urls)
        for url in expected_urls:
            with self.subTest(url=url):
                self.assertIn(f"]({url})", text)
                record = indexed[url]
                self.assertEqual(record["verification_status"], PENDING)
                self.assertEqual(record["checked_at"], "")
                self.assertEqual(record["fact"], PENDING_FACT)
                self.assertRegex(str(record["review_required_since"]), ISO_DATE)
        keywords = json.loads((REPOSITORY / "hooks" / "skill-keywords.json").read_text(encoding="utf-8"))
        self.assertIn(CLR_SKILL, keywords)
        required = card_section("au-professional-clearance-unanswered-and-working-papers", "Required checks")
        self.assertIn("AUST 320.2.1", required)
        self.assertIn("does NOT independently bind the non-member predecessor to `R320.7` or `R320.8(b)`", required)
        self.assertIn("NOT the predecessor accountant's permission to accept", required)
        self.assertIn("without promising automatic transfer of all records", required)


if __name__ == "__main__":
    unittest.main()
