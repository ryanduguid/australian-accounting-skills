# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Regression checks for the 10 shared Australian accounting practice standards."""

from __future__ import annotations

import re
import unittest
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parents[1]
PRACTICE_STANDARDS = REPOSITORY / "docs" / "practice-standards.md"

DISALLOWED_BRANDS_AND_FOREIGN = re.compile(
    r"OpenAI|ChatGPT|@oai/artifact-tool|\b(?:HMRC|IRS|Form 1099)\b",
    re.IGNORECASE,
)


def collapsed(path: Path) -> str:
    return " ".join(path.read_text(encoding="utf-8").split())


class PracticeStandardsTests(unittest.TestCase):
    def test_practice_standards_guide_covers_all_ten_standards(self) -> None:
        raw = PRACTICE_STANDARDS.read_text(encoding="utf-8")
        text = " ".join(raw.split())
        for number in range(1, 11):
            with self.subTest(standard=number):
                self.assertRegex(raw, rf"(?m)^## {number}\. ")

        for required in (
            "omit internal skill, plugin or tool-routing chatter",
            "non-blocking, reversible preparation",
            "both sources inline",
            "Assumptions and judgement calls",
            "Open practitioner questions",
            "Audit change log link",
            "`timestamp`",
            "`entity/record reference`",
            "`action taken`",
            "`outcome`",
            "`before state`",
            "`after state`",
            "column widths, row heights",
            "silent defaults",
            "duplicates",
            "many-to-one and many-to-many",
            "never exceed the payment or settlement amount",
            "audience, purpose and metric definitions",
            "representative sample",
            "most consequential to least consequential",
            "AASB 108",
            "next open period",
            "QuickBooks Online AU",
            "BGL Simple Fund 360",
            "Active Workpapers",
            "Xero Practice Manager",
            "at most 1 brief, non-disruptive, reviewable next step",
            "error and tie-out review on workbook deliverables not yet checked",
        ):
            with self.subTest(phrase=required):
                self.assertIn(required, text)

    def test_practice_standards_are_wired_into_entry_points(self) -> None:
        for rel in (
            "README.md",
            "AGENTS.md",
            "docs/skill-catalogue.md",
            "docs/integrations.md",
            ".claude/rules/accounting-safety.md",
            "llms.txt",
        ):
            with self.subTest(path=rel):
                self.assertIn("practice-standards.md", collapsed(REPOSITORY / rel))

        rules = collapsed(REPOSITORY / ".claude" / "rules" / "accounting-safety.md")
        for number in ("12.", "13.", "14.", "15.", "16."):
            self.assertIn(number, rules)
        for platform in (
            "QuickBooks Online AU",
            "BGL Simple Fund 360",
            "FYI",
            "Active Workpapers",
            "Xero Practice Manager",
        ):
            self.assertIn(platform, rules)

    def test_templates_and_skills_reflect_workbook_multi_match_and_closed_period_standards(self) -> None:
        firm = collapsed(REPOSITORY / "templates" / "firm-CLAUDE.md.example")
        for phrase in ("Closed-period policy", "Audit change log", "SSO and tenant boundary"):
            self.assertIn(phrase, firm)

        for skill in ("month-end-close", "reconciliation-break-trace", "au-bookkeeping", "au-stripe-payout-reconciliation", "marketplace-settlements"):
            text = collapsed(REPOSITORY / ".claude" / "skills" / skill / "SKILL.md")
            with self.subTest(skill=skill):
                self.assertIn("never exceed", text)

        for skill in ("month-end-close", "year-end-workpapers", "workpaper-tie-out", "au-xero-health-check", "au-pre-lodgement-review"):
            text = collapsed(REPOSITORY / ".claude" / "skills" / skill / "SKILL.md")
            with self.subTest(skill=skill):
                self.assertIn("assumptions", text.lower())
                self.assertIn("change log", text.lower())

        modelling = collapsed(REPOSITORY / ".claude" / "skills" / "financial-modelling" / "SKILL.md")
        self.assertIn("column widths, row heights", modelling)
        self.assertIn("silent defaults", modelling)

    def test_updated_surfaces_contain_no_disallowed_brands_or_foreign_tax_terms(self) -> None:
        paths = [
            PRACTICE_STANDARDS,
            REPOSITORY / "docs" / "integrations.md",
            REPOSITORY / "docs" / "prompt-library.md",
            REPOSITORY / "templates" / "firm-CLAUDE.md.example",
            REPOSITORY / ".claude" / "rules" / "accounting-safety.md",
        ]
        for path in paths:
            with self.subTest(path=path.relative_to(REPOSITORY).as_posix()):
                self.assertIsNone(DISALLOWED_BRANDS_AND_FOREIGN.search(path.read_text(encoding="utf-8")))


if __name__ == "__main__":
    unittest.main()
