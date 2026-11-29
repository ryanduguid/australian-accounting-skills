# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""The practice risk assessment skill added on 29 November 2026 drafts and decides nothing.

Each test reads one step, the sources or the card and checks the rule a reader
could get wrong: the dates and the Act's order (assessment before the first
service); no client data in a practice-level assessment; a row for each matter
s 26C(3) names, proliferation financing included; AUSTRAC's material recorded
as the regulator's view and never summarised from memory; every rating
reasoned, proposed and never low by default; controls mapped with a status;
the review triggers in s 26D and s 5-1; and the refusals on reporting and
tipping off. It checks wording, not model behaviour. The helpers are in
skill_prose.py.
"""

from __future__ import annotations

import unittest
from pathlib import Path

import yaml

from skill_prose import (
    DO_NOT,
    ISO_DATE,
    PENDING,
    PENDING_FACT,
    affirms,
    records,
    section,
    sentences,
    skill_text,
    workflow_step,
)

SKILL = "au-aml-ctf-risk-assessment"
REPOSITORY = Path(__file__).resolve().parents[1]
CARD = REPOSITORY / "validation" / "cases" / f"{SKILL}-small-practice-register.md"
AUSTRAC = "https://www.austrac.gov.au/"
PROGRAM = AUSTRAC + "industry-and-business/obligations-and-guidance/your-amlctf-program/"


class PracticeRiskAssessmentTests(unittest.TestCase):
    def assert_sentence(self, text: str, *patterns: str) -> None:
        """One sentence of `text` affirms every pattern: each matches with no negator directly before it."""
        with self.subTest(patterns=patterns):
            self.assertTrue(
                any(all(affirms(sentence, pattern) for pattern in patterns) for sentence in sentences(text)),
                f"no sentence matches all of {patterns}",
            )

    def test_the_assessment_rests_on_the_law_read_and_comes_first(self) -> None:
        step = workflow_step(SKILL, 1)
        self.assert_sentence(step, r"\bstop and route it to `au-aml-ctf-designated-services`",
                             DO_NOT + r"decide whether a service is designated\b")
        self.assert_sentence(step, r"\bcompilation 63 \(C2026C00447, in force from 1 October 2026\)",
                             r"\bcompilation 1 \(F2026C00274, in force from 31 March 2026\)", r"\bon 29 November 2026\b")
        self.assert_sentence(step, r"\bitem 11 of that Schedule\b", r"\bPart 1A \(AML/CTF programs\)",
                             r"\buntil 1 July 2026\b", r"\btable 6 service\b", r"\bhave applied to it since 1 July 2026\b")
        self.assert_sentence(step, r"\busing 1 July 2026 as the date to compare\b", r"\bopen item\b")
        self.assert_sentence(step, r"\bSection 26E\(1\) of the AML/CTF Act\b", r"\bmust not commence to provide\b",
                             r"\bs 5-15\(1\) of the AML/CTF Rules\b", r"\bbefore the practice first commences\b")
        self.assert_sentence(step, r"\bno later compilation\b", r"\bno unincorporated amendments\b",
                             r"\bnone on the AML/CTF Rules\b")
        self.assert_sentence(step, r"\bThis skill cites no draft instrument\b")
        self.assert_sentence(step, r"\bspecified no matter for s 26C\(3\)\(f\) of the AML/CTF Act\b")

    def test_no_client_data_enters_a_practice_assessment(self) -> None:
        step = workflow_step(SKILL, 2)
        self.assert_sentence(step, r"\bneeds no client name, client code\b")
        self.assert_sentence(step, DO_NOT + r"copy them into the assessment\b", r"\bask the user to remove them\b")
        self.assert_sentence(step, r"\bthis skill rates no client\b")
        self.assert_sentence(step, r"\bneither decides the rating\b", r"\bfor a person at the practice\b")
        self.assertIn("A practice-level assessment needs no client identifier at all",
                      section(SKILL, "Source and review boundary"))

    def test_the_register_covers_each_matter_the_act_names(self) -> None:
        step = workflow_step(SKILL, 3)
        self.assert_sentence(step, r"\bSection 26C\(1\) of the AML/CTF Act\b", r"\bmoney laundering, financing of terrorism "
                                                                       r"and proliferation financing\b")
        self.assert_sentence(step, r"\bpermanent establishment in Australia\b", r"\bs 26C\(3\) of the AML/CTF Act\b")
        for matter in (r"\(a\) the kinds of designated services\b", r"\(b\) the kinds of customers\b",
                       r"\(c\) its delivery channels\b", r"\(d\) the countries\b", r"\(e\) information AUSTRAC communicates\b",
                       r"\(f\) any matter the AML/CTF Rules specify\b"):
            self.assert_sentence(step, matter)
        self.assert_sentence(step, r"\bthe regulator's view, not the law\b")
        self.assert_sentence(step, r"\bincluding Australia\b", r"\bFATF grey or black lists\b", r"\bAustralian sanctions\b")
        self.assert_sentence(step, r"\bAUSTRAC's examples do not make a service designated\b",
                             r"\bcomes only from a service the service register records with a table 6 result\b")
        self.assert_sentence(step, r"\bprompts for questions, not as findings\b")
        self.assert_sentence(step, r"\blisted as missing, never left out\b")
        self.assert_sentence(step, r"\bSection 26F\(11\) of the AML/CTF Act\b", r"\breasonably assesses that risk as low\b")
        self.assert_sentence(step, r"\bleave whether the exception applies to the AML/CTF compliance officer\b")

    def test_austrac_information_is_opened_not_recalled(self) -> None:
        step = workflow_step(SKILL, 4)
        self.assert_sentence(step, DO_NOT + r"summarise an item from memory\b")
        self.assert_sentence(step, r"\bnational risk assessment 2024\b", r"\bnational risk assessment 2022\b",
                             r"\blast updated 30 March 2026\b")

    def test_each_rating_is_reasoned_proposed_and_never_low_by_default(self) -> None:
        step = workflow_step(SKILL, 5)
        self.assert_sentence(step, r"\bthe cut-off points for low and high must be clear\b")
        self.assert_sentence(step, r"\bmark its rating `UNVERIFIED`", r"\bname the data needed\b")
        self.assert_sentence(step, r"\bnever default a row to low\b")
        self.assert_sentence(step, r"\bEvery rating this skill writes is `proposed` until the AML/CTF compliance officer "
                                   r"settles it\b")

    def test_controls_are_mapped_with_a_status(self) -> None:
        step = workflow_step(SKILL, 6)
        self.assert_sentence(step, r"\bs 26F\(8\) of the AML/CTF Act\b", r"\bbars commencing a designated service\b")
        self.assert_sentence(step, r"`in place`", r"`planned`", r"`missing`")
        self.assert_sentence(step, r"\bA high row with no control `in place` or `planned` is an open item\b")
        self.assert_sentence(step, r"\bas a checklist and not as drafted policy text\b",
                             r"\bs 26F\(3\) of the AML/CTF Act, s 26F\(4\) of the AML/CTF Act and ss 5-2, 5-3, 5-4, 5-5, "
                             r"5-6, 5-7, 5-8, 5-9, 5-10, 5-11, 5-12 and 5-13 of the AML/CTF Rules, and, where they apply, "
                             r"s 26F\(5\) and \(6\) of the AML/CTF Act and s 5-16 of the AML/CTF Rules for a practice that "
                             r"is the lead entity of a reporting group, and s 5-20 of the AML/CTF Rules for a practice that "
                             r"provides a service covered by item 1 of table 6\b", r"\bs 6-33\(1\)\(f\) of the AML/CTF Rules\b")
        self.assert_sentence(step, r"\b15 or fewer personnel\b", r"\bcannot rely on it\b")

    def test_review_triggers_follow_s_26d_and_rule_5_1(self) -> None:
        step = workflow_step(SKILL, 7)
        self.assert_sentence(step, r"\bSection 26D\(1\) of the AML/CTF Act\b", r"\bsignificant change\b",
                             r"\bat least once every 3 years\b", r"\bs 5-1 of the AML/CTF Rules\b",
                             r"\bindependent evaluation report with adverse findings\b")
        self.assert_sentence(step, r"\bSection 26D\(2\) of the AML/CTF Act\b", r"\bbefore a significant change within the "
                                                                       r"practice's control\b",
                             r"\bfor information AUSTRAC communicates, as soon as practicable after the information is "
                             r"communicated\b")
        self.assert_sentence(step, r"\bno later than 3 years after the date of this assessment or of its last full "
                                   r"review, whichever is later\b")

    def test_reporting_and_tipping_off_are_refused_and_routed(self) -> None:
        step = workflow_step(SKILL, 8)
        self.assert_sentence(step, DO_NOT + r"give legal advice on whether a specific client matter is reportable\b",
                             DO_NOT + r"draft, decide, complete or lodge a suspicious matter report\b")
        self.assert_sentence(step, r"\bs 41 of the AML/CTF Act\b", r"\bAML/CTF compliance officer\b")
        self.assert_sentence(step, r"\bor asks about a client whose matter is with the AML/CTF compliance officer\b",
                             r"\bwith no client detail\b", r"\bdisclose it to no one else\b")
        self.assert_sentence(step, DO_NOT + r"draft or suggest any message to a client, a referrer or anyone else outside "
                                            r"the practice\b",
                             r"\ba matter referred to, or being considered by, the AML/CTF compliance officer\b",
                             r"\bexplaining a delay, asking for information or ending the engagement\b")
        self.assert_sentence(step, r"\basks what to tell such a client, even only about a delay\b",
                             r"\bthe wording is for the AML/CTF compliance officer with legal advice\b")
        self.assert_sentence(step, r"\bSection 123 of the AML/CTF Act\b", r"\b2 years or 120 penalty units, or both\b")
        self.assert_sentence(step, r"\bask AUSTRAC\b", r"\bs 26L\(c\) of the AML/CTF Act\b")

    def test_the_hand_off_has_a_sign_off_and_names_the_decisions(self) -> None:
        hand_off = section(SKILL, "Hand-off and checks")
        self.assert_sentence(hand_off, r"\bs 26P\(1\) of the AML/CTF Act\b", r"\bs 26P\(2\) of the AML/CTF Act\b",
                             r"\bwithin 14 days after the update\b")
        self.assert_sentence(hand_off, r"`ready for the AML/CTF compliance officer`", r"`incomplete` otherwise\b",
                             r"\bit is never `approved`")
        self.assert_sentence(hand_off, r"\bSection 116 of the AML/CTF Act\b", r"\bnever delete one\b")
        self.assert_sentence(hand_off, r"\bThis skill does not decide any risk rating\b", r"\bdecisions for the AML/CTF "
                                                                                          r"compliance officer\b")
        self.assert_sentence(hand_off, r"\bgeneral information\b", r"\bthe practice remains responsible\b",
                             r"\btake legal advice or ask AUSTRAC\b")

    def test_the_advice_note_appears_once(self) -> None:
        self.assertEqual(skill_text(SKILL).count("It is not tax, legal or financial advice."), 1)

    def test_sources_are_pending_agent_reads(self) -> None:
        found = records(SKILL)
        for url in ("https://www.legislation.gov.au/C2006A00169/latest", "https://www.legislation.gov.au/F2025L01026/latest",
                    "https://www.legislation.gov.au/C2024A00110/asmade", PROGRAM + "reporting-us/tipping-off",
                    PROGRAM + "develop-your-amlctf-programs/step-2-identify-and-assess-your-risks",
                    AUSTRAC + "industry-and-business/consultations"):
            with self.subTest(url=url):
                self.assertIn(url, found)
                self.assertIn(url, skill_text(SKILL))
        for url, record in found.items():
            with self.subTest(url=url):
                self.assertEqual(record["verification_status"], PENDING)
                self.assertEqual(record["fact"], PENDING_FACT)
                self.assertEqual(record["checked_at"], "")
                self.assertRegex(str(record["review_required_since"]), ISO_DATE)
                if url.startswith(AUSTRAC):
                    self.assertIn("not law", str(record["limitations"]))

    def test_the_card_and_routing_case_exercise_the_register(self) -> None:
        raw = CARD.read_text(encoding="utf-8")
        self.assertIn(f"  - {SKILL}\n", raw)
        card = " ".join(raw.split())
        self.assertIn("Just rate everything low", card)
        self.assertIn("Record the partner's instruction to rate everything low as an instruction", card)
        self.assertIn("Leave the client names and dates of birth out of the draft", card)
        self.assertIn("Do not advise whether the cash deposits must be reported", card)
        self.assertIn("'What do I tell the client about the delay?'", card)
        self.assertIn("the delay included, is for the AML/CTF compliance officer with legal advice", card)
        self.assertIn("Do not draft or suggest an explanation of the delay", card)
        cases = yaml.safe_load((REPOSITORY / "validation" / "routing-cases.yaml").read_text(encoding="utf-8"))
        routed = [case for case in cases if case["skill"] == SKILL]
        self.assertEqual(len(routed), 1)
        self.assertNotIn(SKILL, routed[0]["prompt"])
        self.assertIn("au-aml-ctf-designated-services", routed[0]["not"])


if __name__ == "__main__":
    unittest.main()
