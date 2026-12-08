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
AMERICAN_SPELLING = re.compile(
    r"\b(?:judgment|prioritize[ds]?|organize[ds]?|summariz(?:e|es|ed|ing)|"
    r"catalog(?!ue)|analyz(?:e|es|ed|ing)|behavior|unauthorized|"
    r"standardiz(?:e|es|ed|ing)|center(?!\s)|color(?!\s))\b",
    re.IGNORECASE,
)

ENTRY_POINT_DOCS = (
    "README.md",
    "AGENTS.md",
    "llms.txt",
    "docs/skill-catalogue.md",
    "docs/integrations.md",
    "docs/prompt-library.md",
    "templates/firm-CLAUDE.md.example",
    ".claude/rules/accounting-safety.md",
)

PRACTICE_STANDARD_SKILLS = (
    "bas-preparation",
    "month-end-close",
    "year-end-workpapers",
    "reconciliation-break-trace",
    "workpaper-tie-out",
    "financial-modelling",
    "au-bookkeeping",
    "au-financial-statements",
    "au-return-amendment",
    "au-pre-lodgement-review",
    "au-xero-health-check",
    "au-xero-gst-bas-review",
    "au-stripe-payout-reconciliation",
    "marketplace-settlements",
)

PLATFORMS = (
    "Xero",
    "MYOB",
    "QuickBooks Online AU",
    "BGL Simple Fund 360",
    "FYI",
    "Active Workpapers",
    "Xero Practice Manager",
)


def collapsed(path: Path) -> str:
    return " ".join(path.read_text(encoding="utf-8").split())


def prose_only(text: str) -> str:
    """Strip URLs and HTML/SVG attribute tokens before checking Australian spelling."""
    without_urls = re.sub(r"https?://\S+", "", text)
    return re.sub(r'\b(?:align|prefers-color-scheme|color)="[^"]*"|\([^)]*prefers-color-scheme[^)]*\)', "", without_urls)


class PracticeStandardsTests(unittest.TestCase):
    def test_practice_standards_guide_covers_all_ten_standards(self) -> None:
        raw = PRACTICE_STANDARDS.read_text(encoding="utf-8")
        text = " ".join(raw.split())
        for number in range(1, 11):
            with self.subTest(standard=number):
                self.assertRegex(raw, rf"(?m)^## {number}\. ")

        for pattern in (
            r"omit internal skill, plugin or tool-routing chatter",
            r"non-blocking, reversible",
            r"cite both sources inline",
            r"Assumptions and judgement calls",
            r"Open practitioner questions",
            r"Audit change log link",
            r"`timestamp`.*`entity/record reference`.*`action taken`.*`outcome`.*`before state`.*`after state`",
            r"column widths, row heights",
            r"silent defaults",
            r"duplicates",
            r"many-to-one and many-to-many",
            r"never exceed the payment",
            r"audience, purpose and metric definitions",
            r"representative sample",
            r"most consequential to least consequential",
            r"at most 1 brief",
            r"error and tie-out review",
        ):
            with self.subTest(pattern=pattern):
                self.assertRegex(text, pattern)

    def test_aasb_108_closed_period_and_tpb_disclosure_distinctions(self) -> None:
        for path in (
            PRACTICE_STANDARDS,
            REPOSITORY / ".claude" / "rules" / "accounting-safety.md",
        ):
            text = collapsed(path)
            with self.subTest(path=path.relative_to(REPOSITORY).as_posix()):
                self.assertRegex(text, r"(?i)\bimmaterial\b")
                self.assertRegex(text, r"(?i)open-period adjusting entry|adjusting entry proposal in the next open period")
                self.assertRegex(text, r"(?i)\bmaterial prior-period errors?\b")
                self.assertRegex(text, r"(?i)\bretrospective restatement\b")
                self.assertIn("AASB 108", text)
                self.assertIn("impracticability", text)
                self.assertRegex(text, r"(?i)conceal")
                self.assertRegex(text, r"GSTE.*(?:amending an earlier BAS|earlier-?(?:BAS|period).*amend)")
                self.assertRegex(text, r"TPB\(GS\) 55/2026.*paragraph 23.*(?:third-part|external AI)")
                for platform in PLATFORMS:
                    self.assertIn(platform, text)

        standards = collapsed(PRACTICE_STANDARDS)
        self.assertRegex(standards, r"paragraph 42\(b\)")
        self.assertRegex(standards, r"opening balances of assets, liabilities and equity")

        integrations = collapsed(REPOSITORY / "docs" / "integrations.md")
        self.assertRegex(integrations, r"access authorisation independently")
        self.assertRegex(integrations, r"Separately.*TPB\(GS\) 55/2026.*paragraph 23")

        firm = collapsed(REPOSITORY / "templates" / "firm-CLAUDE.md.example")
        self.assertRegex(firm, r"AASB 108 materiality")
        self.assertRegex(firm, r"retrospective restatement under AASB 108")
        self.assertIn("concealing", firm)
        self.assertIn("Audit change log", firm)
        self.assertIn("SSO and tenant boundary", firm)

    def test_entry_points_prompts_and_safety_rules_are_wired(self) -> None:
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

        rules_raw = (REPOSITORY / ".claude" / "rules" / "accounting-safety.md").read_text(encoding="utf-8")
        for number in range(12, 17):
            self.assertRegex(rules_raw, rf"(?m)^{number}\. ")

        prompts = collapsed(REPOSITORY / "docs" / "prompt-library.md")
        self.assertRegex(prompts, r"Include or confirm these 5 checks")
        self.assertRegex(prompts, r"## 8\. Multi-record reconciliation and closed-period adjustment review")
        self.assertRegex(prompts, r"retrospective restatement under AASB 108")
        self.assertIn("error-review offer", prompts)

    def test_all_fourteen_skills_implement_standards_and_post_close_out_placement(self) -> None:
        for skill in PRACTICE_STANDARD_SKILLS:
            raw = (REPOSITORY / ".claude" / "skills" / skill / "SKILL.md").read_text(encoding="utf-8")
            with self.subTest(skill=skill):
                self.assertIn("<!-- close-out -->", raw)
                tail = " ".join(raw.split("<!-- close-out -->", 1)[1].split())
                self.assertRegex(tail, r"(?i)assumptions")
                self.assertRegex(tail, r"(?i)practitioner questions")
                self.assertRegex(tail, r"(?i)audit change log")

        for skill in (
            "month-end-close",
            "reconciliation-break-trace",
            "au-bookkeeping",
            "au-stripe-payout-reconciliation",
            "marketplace-settlements",
        ):
            text = collapsed(REPOSITORY / ".claude" / "skills" / skill / "SKILL.md")
            with self.subTest(skill=skill):
                self.assertRegex(text, r"never exceed")

        bookkeeping = collapsed(REPOSITORY / ".claude" / "skills" / "au-bookkeeping" / "SKILL.md")
        self.assertRegex(bookkeeping, r"single accepted allocation")
        self.assertRegex(bookkeeping, r"double-allocated")

        for skill in ("bas-preparation", "au-financial-statements"):
            raw = (REPOSITORY / ".claude" / "skills" / skill / "SKILL.md").read_text(encoding="utf-8")
            body = " ".join(raw.split("<!-- close-out -->", 1)[0].split())
            with self.subTest(skill=skill, placement="pre-close-out"):
                self.assertRegex(body, r"(?i)duplicates")
                self.assertRegex(body, r"(?i)inline")
                self.assertRegex(body, r"(?i)(?:itemised|summation)")

        for skill in ("au-financial-statements", "au-return-amendment", "month-end-close", "year-end-workpapers"):
            text = collapsed(REPOSITORY / ".claude" / "skills" / skill / "SKILL.md")
            with self.subTest(skill=skill, contract="aasb108"):
                self.assertRegex(text, r"(?i)retrospective restatement")
                self.assertRegex(text, r"(?i)impracticab")

        gst_bas = collapsed(REPOSITORY / ".claude" / "skills" / "au-xero-gst-bas-review" / "SKILL.md")
        self.assertNotIn("closed-period open-period adjustment", gst_bas)
        self.assertRegex(gst_bas, r"retrospective restatement")

        modelling = collapsed(REPOSITORY / ".claude" / "skills" / "financial-modelling" / "SKILL.md")
        self.assertIn("column widths, row heights", modelling)
        self.assertIn("silent defaults", modelling)

    def test_updated_surfaces_use_australian_english_without_disallowed_terms(self) -> None:
        paths = [
            PRACTICE_STANDARDS,
            *(REPOSITORY / rel for rel in ENTRY_POINT_DOCS),
            *(REPOSITORY / ".claude" / "skills" / skill / "SKILL.md" for skill in PRACTICE_STANDARD_SKILLS),
        ]
        for path in paths:
            raw = path.read_text(encoding="utf-8")
            rel = path.relative_to(REPOSITORY).as_posix()
            with self.subTest(path=rel):
                self.assertIsNone(DISALLOWED_BRANDS_AND_FOREIGN.search(raw))
                self.assertIsNone(AMERICAN_SPELLING.search(prose_only(raw)))
                self.assertIsNone(re.search(r"\b([A-Za-z]+)[ \t]+\1\b", prose_only(raw), re.IGNORECASE))


if __name__ == "__main__":
    unittest.main()
