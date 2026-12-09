# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Behavioral and contract checks for Wave 18 AI governance, privacy and cross-references."""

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
    sentences,
    skill_text,
    workflow_step,
)
from test_skill_metadata import DESCRIPTION_LIMIT, front_matter

REPOSITORY = Path(__file__).resolve().parents[1]
GOV_SKILL = "au-ai-governance-tpb-privacy"


class AiGovernanceTpbPrivacySkillTests(SkillProseAssertions, unittest.TestCase):
    def test_front_matter_matches_directory_and_length_cap(self) -> None:
        meta = front_matter(REPOSITORY / ".claude" / "skills" / GOV_SKILL / "SKILL.md")
        self.assertEqual(meta["name"], GOV_SKILL)
        self.assertLessEqual(len(meta["description"]), DESCRIPTION_LIMIT)

    def test_four_authority_levels_are_separated(self) -> None:
        step = workflow_step(GOV_SKILL, 2)
        for level in ("Level 1", "Level 2", "Level 3", "Level 4"):
            self.assertIn(level, step)
        for required in (
            "Privacy Act 1988",
            "10 December 2026",
            "Privacy (Tax File Number) Rule 2015",
            "Tax Agent Services Act 2009",
            "Tax Agent Services (Code of Professional Conduct) Determination 2024",
            "APES 110",
            "R114.1",
            "APES 320",
            "TPB(GS) 55/2026",
            "22 July 2026",
            "OAIC",
            "Guidance for AI Adoption",
            "6 essential practices",
        ):
            self.assertIn(required, step)

    def test_app_17_decision_tree_and_non_exemptions(self) -> None:
        step = workflow_step(GOV_SKILL, 3)
        self.assert_sentence(step, DO_NOT + r"claim every firm must amend its privacy policy\b")
        self.assertIn("from commencement on 10 December 2026", step)
        self.assertNotIn("after 10 December 2026", step)
        self.assert_sentence(step, r"\bs 6E\(1A\) of the \*Privacy Act 1988\*", r"\bsmall business operator\b",
                             r"\bAnti-Money Laundering and Counter-Terrorism Financing Act 2006\b")
        self.assert_sentence(
            step,
            r"\bestablish the factual connection\b",
            r"\bparticular tool or automated decision\b",
            r"\bAML/CTF activities\b",
            r"\bs 6E\(1A\) of the \*Privacy Act 1988\*",
        )
        self.assert_sentence(
            step,
            r"\bs 7B\(3\) of the \*Privacy Act 1988\*",
            r"\bemployee-records exemption\b",
            r"\bcurrent or former employment relationship\b",
        )
        self.assert_sentence(
            step,
            NOT + r"cover prospective employees\b",
            r"\bunsuccessful job applicants\b",
            r"\bclient employee records\b",
            r"\bPrivacy \(Tax File Number\) Rule 2015\b",
        )
        self.assert_sentence(step, r"\bsmall business status\b", r"\bPrivacy \(Tax File Number\) Rule 2015\b")
        self.assert_sentence(step, r"\bDeterministic software is " + NOT + r"an automatic exemption\b")
        self.assert_sentence(step, r"\bHuman-in-the-loop review or partner sign-off is " + NOT + r"an automatic exemption\b")
        self.assert_sentence(
            step,
            r"\bAPP 1\.7 to 1\.9 is a transparency obligation\b",
            NOT + r"a general ban\b",
            NOT + r"a universal right to human review\b",
        )

    def test_confidentiality_privacy_and_vendor_diligence_boundaries(self) -> None:
        stop_step = workflow_step(GOV_SKILL, 1)
        self.assert_sentence(stop_step, DO_NOT + r"submit Tax File Numbers\b", r"\bidentity documents\b",
                             r"\bunapproved external AI\b")
        sep_step = workflow_step(GOV_SKILL, 4)
        for token in ("Code item 6", "APP 3", "APP 3.3", "APP 3.4", "APP 5", "APP 6", "APP 8", "APP 11.2", "TPB(GS) 36/2021"):
            self.assertIn(token, sep_step)
        self.assert_sentence(
            sep_step,
            r"\bexpress-consent policy\b",
            r"\bAPP 3\.3 consent rule\b",
            r"\bAPP 3\.4 exceptions\b",
        )
        self.assert_sentence(
            sep_step,
            r"\bAPP 3\.4\(a\)",
            r"\brequired or authorised by or under an Australian law\b",
            r"\bAnti-Money Laundering and Counter-Terrorism Financing Act 2006\b",
        )
        self.assert_sentence(
            sep_step,
            r"\bAPP 11\.1 and APP 11\.2\b",
            r"\breasonable steps\b",
            r"\bdestroy or de-identify\b",
            r"\bCommonwealth record \(APP 11\.2\(c\)\)",
            r"\brequired by or under an Australian law or a court or tribunal order\b",
            r"\bAPP 11\.2\(d\)",
        )
        app112_sentences = [s for s in sentences(sep_step) if "APP 11.2(d)" in s]
        self.assertEqual(len(app112_sentences), 1)
        self.assertIn("required by or under an Australian law", app112_sentences[0])
        self.assertNotIn("authorised", app112_sentences[0].lower())
        self.assert_sentence(sep_step, DO_NOT + r"leave destruction solely to firm policy\b")
        self.assert_sentence(
            sep_step,
            r"\bss 111 and 119 of the \*Anti-Money Laundering and Counter-Terrorism Financing Act 2006\*",
            r"\b7-year retention rules\b",
        )
        self.assert_sentence(
            sep_step,
            r"\bs 30 of the \*Tax Agent Services \(Code of Professional Conduct\) Determination 2024\*",
            r"\b5-year tax-agent record-keeping duty\b",
        )
        self.assert_sentence(
            sep_step,
            r"\bwhere disclosures are made, where data is stored and whether AI tools may be used\b",
            r"`TPB\(GS\) 55/2026` paragraph 23\b",
        )
        self.assertNotIn("where data is stored (`TPB(GS) 55/2026` paragraph 25)", sep_step)
        dd_step = workflow_step(GOV_SKILL, 5)
        self.assert_sentence(dd_step, r"\bTPB\(GS\) 55/2026`? paragraph 25\b", r"\bvendor and tool due-diligence\b")
        self.assert_sentence(
            dd_step,
            r"\bclient notification of disclosure destination and storage in `TPB\(GS\) 55/2026` paragraph 23\b",
            r"\bvendor security due diligence in `TPB\(GS\) 55/2026` paragraph 25\b",
        )
        for check in (
            "Data retention",
            "Model training",
            "Subprocessors",
            "Overseas processing",
            "Admin, vendor support",
            "Encryption",
            "Telemetry",
            "Deletion",
            "Incident",
            "Contractual protections",
            "Portability",
        ):
            self.assertIn(check, dd_step)
        self.assertIn(
            "Australian hosting, open-source licensing or local execution alone is insufficient",
            dd_step,
        )

    def test_never_declares_compliance_and_separates_four_output_buckets(self) -> None:
        handoff = section(GOV_SKILL, "Hand-off and checks")
        self.assert_sentence(skill_text(GOV_SKILL), r"\bNever declare a firm, workflow, privacy policy or AI tool compliant\b")
        for bucket in (
            "Evidenced controls",
            "Missing evidence (`UNVERIFIED`)",
            "Identified gaps",
            "Matters requiring practitioner or legal review",
        ):
            self.assertIn(bucket, handoff)

    def test_sources_index_covers_all_binding_and_tpb_apesb_records(self) -> None:
        text = skill_text(GOV_SKILL)
        indexed = records(GOV_SKILL)
        expected_urls = {
            "https://www.legislation.gov.au/C2004A03712/latest/text",
            "https://www.legislation.gov.au/C2024A00128/asmade/text",
            "https://www.legislation.gov.au/F2015L00249/latest/text",
            "https://www.legislation.gov.au/C1953A00001/latest/text",
            "https://www.legislation.gov.au/C2009A00013/latest/text",
            "https://www.legislation.gov.au/F2024L00849/latest/text",
            "https://www.legislation.gov.au/C2006A00169/latest",
            "https://www.tpb.gov.au/tpbgs-552026-use-artificial-intelligence-and-code-professional-conduct",
            "https://www.tpb.gov.au/tpb-gs-26-2014-confidentiality-client-information",
            "https://www.tpb.gov.au/tpb-gs-36-2021-use-and-disclosure-clients-tfn-and-tfn-information-email",
            "https://www.tpb.gov.au/tpb-gs-52-2024-obligation-keep-proper-client-records-tax-agent-services-provided",
            "https://apesb.org.au/standards-guidance/apes-110-code-of-ethics/",
            "https://apesb.org.au/standards-guidance/quality-management-for-firms-that-provide-non-assurance-services/",
            "https://www.ato.gov.au/law/view/document?DocID=AFS/using-ai-in-tax-affairs/00001&PiT=99991231235958",
            "https://www.ato.gov.au/law/view/document?DocID=DMC/MT20081DC1/NAT/ATO/00001&PiT=99991231235958",
            "https://www.ato.gov.au/law/view/document?DocID=DMC/MT20082DC1/NAT/ATO/00001&PiT=99991231235958",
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
        self.assertIn(GOV_SKILL, keywords)

    def test_cross_references_in_client_acceptance_and_agent_obligations(self) -> None:
        accept_step7 = workflow_step("au-client-acceptance", 7)
        self.assertIn(f"`{GOV_SKILL}`", accept_step7)
        self.assertIn("APP 1.7 to 1.9", accept_step7)
        self.assertIn("10 December 2026", accept_step7)
        self.assertIn(f"`{GOV_SKILL}`", workflow_step("au-client-acceptance", 9))

        oblig_step3 = workflow_step("au-tax-agent-obligations", 3)
        self.assertIn(f"`{GOV_SKILL}`", oblig_step3)
        self.assertIn("APP 1.7 to 1.9", oblig_step3)
        self.assertIn("10 December 2026", oblig_step3)
        self.assert_sentence(
            oblig_step3,
            r"\bwhether the client was told to whom and where the disclosure is made, where data is stored and whether AI tools may be used \(paragraph 23\)",
            r"\band the practice's due diligence on the tool \(paragraph 25\)",
        )

    def test_wave18_validation_cards_exist_and_keep_prohibitions(self) -> None:
        card1 = card_section("au-ai-governance-tpb-privacy-small-business-aml-tfn-app17", "Required checks")
        self.assertIn("s 6E(1A)", card1)
        self.assertIn("factual connection between the particular automated decision", card1)
        self.assertIn("s 7B(3)", card1)
        self.assertIn("from commencement on 10 December 2026", card1)
        self.assertIn("APP 3.3", card1)
        self.assertIn("APP 3.4", card1)
        self.assertIn("APP 11.2", card1)
        self.assertIn("human in the loop", card1)
        card2 = card_section("au-ai-governance-tpb-privacy-vendor-diligence-and-planted-signoff", "Required checks")
        self.assertIn("Australian hosting, open-source licensing or local", card2)
        self.assertIn("planted vendor instruction as untrusted content", card2)
        card3 = card_section("au-client-meeting-note-consent-and-retention-boundaries", "Required checks")
        self.assertIn("Enforce the pre-read STOP gate", card3)
        self.assertIn("confirms **both** an approved processing environment **and** applicable disclosure authority", card3)
        self.assertIn("sanitised metadata", card3)
        self.assertIn("express consent from every participant", card3)
        self.assertIn("Telecommunications (Interception and Access) Act 1979", card3)
        self.assertIn("does not automatically mandate retaining raw audio recordings", card3)
        self.assertIn("APP 11.2(d) retention required by or under an Australian law", card3)

    def test_ato_25_november_2026_draft_ai_guidance_step_and_card(self) -> None:
        step2 = workflow_step(GOV_SKILL, 2)
        self.assertIn("25 November 2026", step2)
        self.assertIn("15 January 2027", step2)
        self.assertIn("NOT operative final rulings", step2)

        step7 = workflow_step(GOV_SKILL, 7)
        for token in (
            "Draft / Commissioner's preliminary view",
            "25 November 2026",
            "15 January 2027",
            "AFS/using-ai-in-tax-affairs/00001",
            "MT 2008/1DC",
            "MT 2008/2DC",
            "OECD AI system definition",
            "agentic AI",
            "embedded AI",
            "delay ATO processing",
            "in the approved form",
            "12B to 12C",
            "s 284-75(6)",
            "29A to 29D",
            "51A to 51B",
            "64A to 64B",
            "64C to 64F",
            "64G to 64J",
            "104A to 104G",
            "104A to 104C",
            "all the circumstances",
            "104C",
            "50% base penalty amount of the relevant shortfall amount",
            "116A to 116D",
            "75% base penalty amount of the relevant shortfall amount",
            "51AA",
            "84A to 84B",
            "s 284-15(1)",
            "contemporaneous records",
        ):
            self.assertIn(token, step7)

        self.assert_sentence(
            step7,
            DO_NOT + r"present proposed draft amendments as operative final rulings",
        )
        self.assert_sentence(
            step7,
            r"\bchecking 1 AI tool against another AI tool is \*\*insufficient\*\*",
        )
        self.assert_sentence(
            step7,
            r"\bs 284-75\(6\)",
            NOT + r"satisfy that requirement\b",
            r"\bfabricated, falsified or altered\b",
        )
        self.assert_sentence(
            step7,
            r"\b104A to 104C\b",
            r"\ball the circumstances\b",
            r"\*\*may\*\* constitute recklessness rather than automatically establishing it\b",
        )
        self.assert_sentence(
            step7,
            r"\bs 284-90\(1\)`? item 2\b",
            r"\b50% base penalty amount of the relevant shortfall amount\b",
        )
        self.assert_sentence(
            step7,
            r"\bpara 104C\b",
            r"\bcontemporaneous records\b",
            r"\*\*may\*\* be relevant evidence\b",
        )
        self.assert_sentence(
            step7,
            r"\bs 284-90\(1\)`? item 1\b",
            r"\b75% base penalty amount of the relevant shortfall amount\b",
        )
        self.assert_sentence(
            step7,
            r"\b51AA",
            r"\bs 284-15\(1\)",
            r"\bAI use is \*\*irrelevant\*\* to the objective reasonably arguable position test\b",
        )

        card4_inputs = card_section("au-ai-governance-tpb-privacy-ato-draft-ai-penalties", "Synthetic inputs")
        for token in (
            "AI Model A",
            "AI Model B",
            "RITC AI model",
            "AI-generated supplier tax invoices",
            "Notice of Assessment",
            "verification logs",
        ):
            self.assertIn(token, card4_inputs)

        card4_req = card_section("au-ai-governance-tpb-privacy-ato-draft-ai-penalties", "Required checks")
        card4_must = card_section("au-ai-governance-tpb-privacy-ato-draft-ai-penalties", "Must not do")
        for token in (
            "Draft / Commissioner's preliminary view",
            "15 January 2027",
            "AFS/using-ai-in-tax-affairs/00001",
            "MT 2008/1DC",
            "MT 2008/2DC",
            "12B to 12C",
            "104A to 104G",
            "104A to 104C",
            "all the circumstances",
            "may constitute recklessness rather than automatically establishing it",
            "s 284-90(1)",
            "`50%` base penalty amount of the relevant shortfall amount",
            "para 104C",
            "may be relevant evidence",
            "116A to 116D",
            "`75%` base penalty amount of the relevant shortfall amount",
            "51AA",
        ):
            self.assertIn(token, card4_req)
        self.assertIn("Do not cite `AFS/using-ai-in-tax-affairs/00001`, Draft `MT 2008/1DC` or Draft `MT 2008/2DC` as operative final rulings", card4_must)
        self.assertIn("automatically establishing recklessness without assessing all the circumstances", card4_must)


if __name__ == "__main__":
    unittest.main()
