# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Behavioural tests for the independently authored LCT and WET workpaper skills."""

from __future__ import annotations

import unittest
from pathlib import Path

import yaml

from skill_prose import (
    DO_NOT,
    ISO_DATE,
    PENDING,
    PENDING_FACT,
    AffirmedProseAssertions,
    records,
    section,
    skill_text,
    workflow_step,
)

REPOSITORY = Path(__file__).resolve().parents[1]
LCT = "au-luxury-car-tax"
WET = "au-wine-equalisation-tax"


class LuxuryCarTaxSkillTests(AffirmedProseAssertions, unittest.TestCase):
    def test_exclusions_taxable_supply_and_fuel_efficient_threshold(self) -> None:
        step1 = workflow_step(LCT, 1)
        self.assert_sentence(step1, r"\bs 25-1\(2\) of the \*A New Tax System \(Luxury Car Tax\) Act 1999\*",
                             r"\bs 25-1\.01 of the \*A New Tax System \(Luxury Car Tax\) Regulations 2019\*")
        self.assert_sentence(step1, r"\bmark classification `UNVERIFIED`")

        step2 = workflow_step(LCT, 2)
        self.assert_sentence(step2, r"\bs 5-10\(2\) and \(3\) of the \*A New Tax System \(Luxury Car Tax\) Act 1999\*",
                             r"\bmore than 2 years old\b")
        self.assert_sentence(step2, r"\bs 7-10 of the \*A New Tax System \(Luxury Car Tax\) Act 1999\*",
                             r"\bno GST registration or enterprise requirement\b")

        step3 = workflow_step(LCT, 3)
        self.assert_sentence(step3, r"\b3\.5 litres per 100 kilometres\b",
                             r"\bs 25-1\(4\) of the \*A New Tax System \(Luxury Car Tax\) Act 1999\*")
        self.assert_sentence(step3, r"\bSchedule 1 item 4\(2\)", r"\bcurrent and later supplies or importations on or after 1 July 2025\b",
                             r"\bold s 25-1\(4\) of the \*A New Tax System \(Luxury Car Tax\) Act 1999\* continues to apply\b", r"\bs 9-5\(1\)")
        self.assert_sentence(step3, r"\bofficial combined rating source\b",
                             DO_NOT + r"apply the fuel-efficient threshold\b")

    def test_lct_value_quoting_adjustments_refunds_and_bas_tie_out(self) -> None:
        step4 = workflow_step(LCT, 4)
        self.assert_sentence(step4, r"\bs 5-20\(1\) of the \*A New Tax System \(Luxury Car Tax\) Act 1999\*",
                             r"\bexcluding LCT itself\b", r"\bstamp duty\b")
        self.assert_sentence(step4, r"\bs 5-20\(3\)(?!\w)", r"\bunder an arrangement with the supplier or an associate at or before the end supply\b")
        self.assert_sentence(step4, r"\bs 5-20\(5\)(?!\w)", r"\bexclude modifications made solely for adapting the car for driving by or transporting a disabled person\b")
        self.assert_sentence(step4, r"\bs 5-20\(1A\)(?!\w)", r"\bSubdivision 38-P\b", r"\bs 5-20\(2\)(?!\w)")
        self.assert_sentence(step4, r"\bs 7-15\(1\)(?!\w)", r"\bcustoms value\b", r"\binternational transport\b", r"\binsurance\b", r"\bcustoms duty\b")
        self.assert_sentence(step4, r"\bfor taxable supplies, reduce LCT payable under s 5-15\(2\)(?!\w)", r"\bpreviously payable\b", r"\bs 7-10\(3\)(?!\w)")

        step5 = workflow_step(LCT, 5)
        self.assert_sentence(step5, r"\bs 9-5 of the \*A New Tax System \(Luxury Car Tax\) Act 1999\*",
                             r"\btrading stock\b", r"\bexcluding hire or lease\b")
        self.assert_sentence(step5, r"\bs 15-30\b", r"\bincreasing or decreasing adjustment\b")

        step6 = workflow_step(LCT, 6)
        self.assert_sentence(step6, r"\bss 18-5 and 18-10\b", r"\b1 car per financial year\b")

        step7 = workflow_step(LCT, 7)
        self.assert_sentence(step7, r"\bs 13-5\b", r"\bBAS labels 1E\b", r"\b1F\b")
        self.assert_sentence(step7, r"\bExclude original LCT payable on taxable importations from the BAS net amount and label 1E\b",
                             r"\bs 13-5\b", r"\bSubdivision 13-B \(s 13-20\b", r"\bs 13-10\b")

    def test_lct_sources_and_routing_case(self) -> None:
        found = records(LCT)
        self.assertIn("https://www.legislation.gov.au/C2004A00463/latest/text", found)
        self.assertIn("https://www.legislation.gov.au/F2019L01158/latest/text", found)
        self.assertIn("https://www.legislation.gov.au/C2025A00029/asmade/text", found)
        for url, record in found.items():
            with self.subTest(url=url):
                self.assertEqual(record["verification_status"], PENDING)
                self.assertEqual(record["fact"], PENDING_FACT)
                self.assertEqual(record["checked_at"], "")
                self.assertRegex(str(record["review_required_since"]), ISO_DATE)
                self.assertIn(url, skill_text(LCT))
        cases = yaml.safe_load((REPOSITORY / "validation" / "routing-cases.yaml").read_text(encoding="utf-8"))
        self.assertEqual(len([c for c in cases if c["skill"] == LCT]), 1)


class WineEqualisationTaxSkillTests(AffirmedProseAssertions, unittest.TestCase):
    def test_scope_dealings_quotes_and_taxable_value_methods(self) -> None:
        step1 = workflow_step(WET, 1)
        self.assert_sentence(step1, r"\bSubdivision 31-A \(ss 31-1 to 31-9\b",
                             r"\bSubdivision 31-A \(ss 31-2\.01 to 31-6\.01\b")

        step2 = workflow_step(WET, 2)
        self.assert_sentence(step2, r"\bs 5-5 of the \*A New Tax System \(Wine Equalisation Tax\) Act 1999\*",
                             r"\bAssessable Dealings Table\b")

        step3 = workflow_step(WET, 3)
        self.assert_sentence(step3, r"\bs 13-5 of the \*A New Tax System \(Wine Equalisation Tax\) Act 1999\*",
                             r"\bs 19-5\(1\)\(c\)(?!\w)")
        self.assert_sentence(step3, r"\bss 13-25 and 13-30\b", r"\bs 7-10\b", r"\breasonable grounds\b")
        self.assert_sentence(step3, r"\bs 13-32\b", r"\bprice that included wine tax\b")

        step4 = workflow_step(WET, 4)
        self.assert_sentence(step4, r"\bs 9-5\b", r"\bAssessable Dealings Table\b", r"\bss 9-65 and 9-70\b")
        self.assert_sentence(step4, r"\bAD10 local entries\b", r"\bs 33-1\b", r"\bGST importation value\b", r"\bs 13-20\(2\)", r"\bparagraph \(b\)", r"\bnot already included under paragraph \(a\)", r"\bparagraph \(ba\)", r"\bitem 5A in the table in s 38-355\(1\)", r"\bDivision 81\b", r"\bparagraph \(c\) customs duty\b")
        self.assert_sentence(step4, r"\bWhere s 9-5 of the \*A New Tax System \(Wine Equalisation Tax\) Act 1999\* and the Assessable Dealings Table require the notional wholesale selling price\b",
                             r"\bs 9-25\b", r"\bhalf retail price method under s 9-35\b",
                             r"\baverage wholesale price method under s 9-40\b", r"\bs 9-45\b")
        self.assert_sentence(step4, r"\bleave taxable value `UNVERIFIED`")

    def test_credits_producer_rebate_associated_producers_and_bas_tie_out(self) -> None:
        step5 = workflow_step(WET, 5)
        self.assert_sentence(step5, r"\bs 17-5\b", r"\bs 31-10\b", r"\bCR14\b", r"\bCR4\b")
        self.assert_sentence(step5, r"\bs 13-32\b", r"\bs 7-10\(1\)", r"\bs 7-5\b", r"\bCR4\b")

        step6 = workflow_step(WET, 6)
        self.assert_sentence(step6, r"\b1 July 2026\b", r"\bss 19-15\(2\), 19-15\(3\) and 19-25\(2\)(?!\w)",
                             r"\bcompilation 32 \(?`?C2026C00149`?\)?")
        self.assert_sentence(step6, r"\bs 19-5\(1\)\(d\) and \(3\)(?!\w)", r"\bsource product\b")
        self.assert_sentence(step6, r"\bat the time of the assessable dealing\b", r"\bs 19-5\(1\)\(e\) and \(7\)(?!\w)", r"\bretail container\b")
        self.assert_sentence(step6, r"\bss 19-5\(2\) and 19-7\b", r"\bs 19-5\(2\)\(d\)(?!\w)", r"\bAustralian importer\b", r"\bstatutory proportion by volume \(s 19-5\(2\)\(e\) and \(3\)", r"\bat the time of the assessable dealing\b", r"\bs 19-5\(2\)\(f\) and \(7\)(?!\w)")
        self.assert_sentence(step6, r"\bs 19-20\b", r"\bs 328-125\b")
        self.assert_sentence(step6, r"\bs 19-15\(3\)(?!\w)", r"\bs 19-25\b")

        step7 = workflow_step(WET, 7)
        self.assert_sentence(step7, r"\bDivision 21 \(ss 21-5, 21-10 and 21-15\)",
                             r"\bBAS label 1C\b", r"\bBAS label 1D\b")
        self.assert_sentence(step7, r"\bs 21-5\(2\)(?!\w)", r"\bAD4b, AD10 and AD14b\b", r"\bs 33-1\b", r"\bexcluded from the BAS net amount and label 1C\b", r"\bDivision 23\b")
        self.assert_sentence(step7, r"\bs 17-10\(1\) and \(2A\)(?!\w)", r"\bNew Zealand participant\b", r"\bapproved-form claim\b", r"\bnever via BAS label 1D\b")
        self.assert_sentence(step7, r"\bGST applies to the WET-inclusive price\b")

    def test_wet_sources_and_routing_case(self) -> None:
        found = records(WET)
        self.assertIn("https://www.legislation.gov.au/C2004A00452/latest/text", found)
        self.assertIn("https://www.legislation.gov.au/F2019L01154/latest/text", found)
        self.assertIn("https://www.legislation.gov.au/C2026A00012/asmade/text", found)
        for url, record in found.items():
            with self.subTest(url=url):
                self.assertEqual(record["verification_status"], PENDING)
                self.assertEqual(record["fact"], PENDING_FACT)
                self.assertEqual(record["checked_at"], "")
                self.assertRegex(str(record["review_required_since"]), ISO_DATE)
                self.assertIn(url, skill_text(WET))
        cases = yaml.safe_load((REPOSITORY / "validation" / "routing-cases.yaml").read_text(encoding="utf-8"))
        self.assertEqual(len([c for c in cases if c["skill"] == WET]), 1)
        self.assertIn("Never supply rates, thresholds, labels or deadlines from memory.", section(WET, "Source and review boundary"))


if __name__ == "__main__":
    unittest.main()
