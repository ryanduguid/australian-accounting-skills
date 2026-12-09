# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Skill prose must not hard-code dollar amounts or percentages.

CONTRIBUTING.md sends the agent to the primary source for anything that
changes, because a hard-coded current-year figure goes wrong the next year
without saying so. This gate finds dollar amounts and percentages in skill
Markdown outside code, inline code and URLs. Only the figures listed
below with a reason may appear, each at most its listed number of times; any
other figure fails until a person replaces it with a source pointer or lists
it with a reason.
"""

from __future__ import annotations

import re
import unittest
from collections import Counter
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parents[1]
SKILLS_DIRECTORY = REPOSITORY / ".claude" / "skills"

FENCED = re.compile(r"^(```|~~~).*?^\1", re.MULTILINE | re.DOTALL)
INLINE_CODE = re.compile(r"`[^`\n]*`")
LINK_TARGET = re.compile(r"\]\([^)\s]*\)")
BARE_URL = re.compile(r"https?://\S+")
FIGURE = re.compile(
    r"(?:\$|\b(?:AUD|USD)\s?)\s?\d[\d,]*(?:\.\d+)?|\b\d+(?:\.\d+)?\s?(?:%|per\s?cent\b)", re.IGNORECASE
)
# Claude Code reads `$` and a digit in a SKILL.md body as an argument placeholder
# (`$0` is the first argument), and OpenCode blanks one, so a skill body writes
# an amount as AUD 75, never with a dollar sign straight before the digit.
DOLLAR_PLACEHOLDER = re.compile(r"\$\d")

# The only figures allowed in skill prose, by file and exact text, with the
# number of occurrences and the reason each stays. Every other figure was
# replaced by a pointer to its primary source on 15 October 2026.
KEPT_FIGURES: dict[tuple[str, str], tuple[int, str]] = {
    ("au-company-tax/SKILL.md", "80%"): (
        1, "the passive income limit in s 23AA(a) of the Income Tax Rates Act 1986 as read in compilation 66 "
        "on 24 November 2026; test_return_qa_matrix.py pins the wording"),
    ("au-company-tax/SKILL.md", "AUD 50"): (
        1, "the aggregated turnover limit in s 23AA(b) of the Income Tax Rates Act 1986 as read in compilation 66 "
        "on 24 November 2026; test_return_qa_matrix.py pins the wording"),
    ("au-company-tax/SKILL.md", "AUD 1,"): (
        1, "the QA matrix's own tolerance, the cents a whole-figure return label drops; not a rate or threshold"),
    ("au-trust-distributions/SKILL.md", "AUD 1,"): (
        1, "the QA matrix's own tolerance, the cents a whole-figure return label drops; not a rate or threshold"),
    ("au-aml-ctf-client-coverage/SKILL.md", "25%"): (
        1, "the ownership limb of 'beneficial owner' in s 5 of the AML/CTF Act as read in compilation 63 "
        "on 24 November 2026; test_aml_ctf_edge_cases.py pins the wording"),
    ("au-family-group-engagement/SKILL.md", "25%"): (
        1, "the statutory ownership limb of 'beneficial owner' in s 5 of the AML/CTF Act compilation 63 "
        "(C2026C00447), matching au-aml-ctf-client-coverage; test_family_group_and_clearance.py pins the wording"),
    ("au-mit-amit-trustee/SKILL.md", "10%"): (
        2, "the closely held limit for a foreign resident individual in s 275-30(1)(c) of the ITAA 1997 and the "
        "clean building rate in s 12-385(3)(a)(ii) in Schedule 1 to the TAA 1953, read 24 November 2026; "
        "test_mit_amit_trustee.py pins both"),
    ("au-mit-amit-trustee/SKILL.md", "15%"): (
        2, "the information exchange country rate in s 12-385(3)(a)(i) in Schedule 1 to the TAA 1953, read "
        "24 November 2026, and the acceptance example's refusal to apply it by default"),
    ("au-mit-amit-trustee/SKILL.md", "30%"): (
        3, "the non-concessional MIT income and other-address rates in s 12-385(3) in Schedule 1 to the TAA 1953, "
        "read 24 November 2026, and the acceptance example's refusal to apply it by default"),
    ("au-mit-amit-trustee/SKILL.md", "45%"): (
        1, "the trustee shortfall rate in s 12(11) to (13) of the Income Tax Rates Act 1986 as read in compilation 66 "
        "on 24 November 2026, set beside the ATO's own description; test_mit_amit_trustee.py pins the wording"),
    ("bas-preparation/references/transaction-gst-review.md", "$100"): (
        2, "fabricated input to a worked arithmetic example, not a rate or threshold"),
    ("bas-preparation/references/transaction-gst-review.md", "$60"): (
        1, "result of the same fabricated worked example"),
    ("bas-preparation/references/transaction-gst-review.md", "60%"): (
        1, "fabricated creditable-use input to the same worked example"),
    ("coal-lsl-levy/SKILL.md", "75%"): (
        1, "Formula B in s 3B(1) of the Payroll Levy Collection Act 1992 as read in "
        "C2026C00364; test_legal_source_gates.py pins the formula wording"),
    ("contractor-super-tpar/SKILL.md", "10%"): (
        1, "the turnover condition of determination F2019L00864 as read; "
        "test_legal_source_gates.py pins the condition wording"),
    ("tax-invoice-review/SKILL.md", "AUD 75"): (
        2, "the amount s 29-80.01 of the GST Regulations 2019 specifies for s 29-80(1) of the GST Act; "
        "test_legal_source_gates.py pins the wording"),
    ("tax-invoice-review/SKILL.md", "AUD 82.50"): (
        2, "the price GSTR 2013/1 footnotes 39 and 44 give for that value; "
        "test_legal_source_gates.py pins the wording"),
    ("au-bookkeeping/SKILL.md", "AUD 75"): (
        1, "the same specified amount; test_legal_source_gates.py pins the wording"),
    ("au-bookkeeping/SKILL.md", "AUD 82.50"): (
        1, "the same corresponding price; test_legal_source_gates.py pins the wording"),
    ("bas-preparation/references/transaction-gst-review.md", "$75"): (
        1, "the same specified amount; test_legal_source_gates.py pins the wording"),
    ("bas-preparation/references/transaction-gst-review.md", "$82.50"): (
        2, "the same corresponding price; test_legal_source_gates.py pins the wording"),
    ("bas-preparation/SKILL.md", "AUD 75"): (
        3, "the decreasing-adjustment amount specified in s 29-80.02 of the GST Regulations 2019 for s 29-80(2) "
        "(stated on both sides of the threshold) and the taxable-supply value threshold in s 29-80.01 for "
        "s 29-80(1) of the GST Act, read 9 December 2026; test_year_end_and_bas_alignment.py pins the wording"),
    ("bas-preparation/SKILL.md", "AUD 82.50"): (
        1, "the corresponding GST-inclusive taxable-supply price GSTR 2013/1 footnotes 39 and 44 give for s 29-80(1), "
        "distinguished from s 29-80(2); test_year_end_and_bas_alignment.py pins the wording"),
    ("au-trust-losses/SKILL.md", "50%"): (
        4, "the statutory name and conditions of the stake and pattern of distributions "
        "tests in Schedule 2F as read in C2026C00454; test_practice_workflows.py pins the wording"),
    ("au-franking-account/SKILL.md", "100%"): (
        1, "the franking percentage s 109RC(3)(b) of the Income Tax Assessment Act 1936 sets, as read in "
        "C2026C00454; test_cgt_gap_workflows.py pins the wording"),
    ("au-ai-governance-tpb-privacy/SKILL.md", "50%"): (
        1, "the recklessness base penalty percentage under s 284-90(1) item 2 of Schedule 1 to the TAA 1953, "
        "referenced with Draft MT 2008/1DC paras 104A to 104G on 9 December 2026; test_ai_governance_tpb_privacy.py pins the wording"),
    ("au-ai-governance-tpb-privacy/SKILL.md", "75%"): (
        1, "the intentional disregard base penalty percentage under s 284-90(1) item 1 of Schedule 1 to the TAA 1953, "
        "referenced with Draft MT 2008/1DC paras 116A to 116D on 9 December 2026; test_ai_governance_tpb_privacy.py pins the wording"),
}


def prose(text: str) -> str:
    """The text a reader sees as prose: no code, inline code or URLs."""
    for pattern in (FENCED, INLINE_CODE, LINK_TARGET, BARE_URL):
        text = pattern.sub(" ", text)
    return text


def figures_in(text: str) -> list[str]:
    return [" ".join(match.group(0).split()) for match in FIGURE.finditer(prose(text))]


def skill_figures() -> Counter[tuple[str, str]]:
    found: Counter[tuple[str, str]] = Counter()
    for path in sorted(SKILLS_DIRECTORY.rglob("*.md")):
        name = path.relative_to(SKILLS_DIRECTORY).as_posix()
        for figure in figures_in(path.read_text(encoding="utf-8")):
            found[(name, figure)] += 1
    return found


class SkillFigureTests(unittest.TestCase):
    def test_no_new_figures_in_skill_prose(self) -> None:
        found = skill_figures()
        new = {
            key: count
            for key, count in found.items()
            if count > KEPT_FIGURES.get(key, (0, ""))[0]
        }
        self.assertEqual(
            new,
            {},
            "replace each figure with a pointer to its primary source, "
            "or list it in KEPT_FIGURES with a reason",
        )

    def test_listed_figures_are_still_present(self) -> None:
        """A removed figure leaves a stale entry that would allow it back."""
        found = skill_figures()
        stale = {key: count for key, (count, _) in KEPT_FIGURES.items() if found[key] < count}
        self.assertEqual(stale, {})

    def test_skill_bodies_have_no_dollar_digit(self) -> None:
        """Code spans are not exempt: Claude Code substitutes inside them too."""
        found = [
            f"{path.relative_to(SKILLS_DIRECTORY).as_posix()}:{number}"
            for path in sorted(SKILLS_DIRECTORY.rglob("SKILL.md"))
            for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1)
            if DOLLAR_PLACEHOLDER.search(line)
        ]
        self.assertEqual(found, [], "write the amount as AUD 75, not with $ before the digit")

    def test_every_kept_figure_has_a_reason(self) -> None:
        self.assertEqual([key for key, (_, reason) in KEPT_FIGURES.items() if not reason.strip()], [])

    def test_detection_ignores_code_and_urls_but_not_prose(self) -> None:
        self.assertEqual(figures_in("Apply the $1,234.50 cap and a 9.5% rate."), ["$1,234.50", "9.5%"])
        self.assertEqual(figures_in("A 12 per cent loading."), ["12 per cent"])
        self.assertEqual(figures_in("Over AUD 75 or USD 1,000.50."), ["AUD 75", "USD 1,000.50"])
        self.assertEqual(figures_in("Run `pay --rate 11%`."), [])
        self.assertEqual(figures_in("```\n$500\n```\nNo figure."), [])
        self.assertEqual(figures_in("[ruling](https://x.test/view?docid=TXR%2FTR20223)"), [])
        self.assertEqual(figures_in("See https://x.test/a%20b for detail."), [])
        self.assertEqual(figures_in("Section 26-50 and 7.30 pm on 12 May 2026."), [])


if __name__ == "__main__":
    unittest.main()
