# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Read a skill's sections, workflow steps and sentences for the prose tests.

The prose tests check the dates, authorities, exceptions and prohibitions a step
must carry, not its wording. Their helpers live here so a change to how a
sentence is split or a negator found is made once. The name does not match the
`test*.py` discovery pattern, so unittest imports it but collects nothing from it.
"""

from __future__ import annotations

import json
import re
import unittest
from pathlib import Path

SKILLS = Path(__file__).resolve().parents[1] / ".claude" / "skills"
CASES = Path(__file__).resolve().parents[1] / "validation" / "cases"
PENDING = "source-discovery-only-human-review-pending"
PENDING_FACT = "Primary-source discovery only; no human-reviewed current-law fact is recorded."
ISO_DATE = r"^\d{4}-\d{2}-\d{2}$"
# A negator directly before the matched verb, allowing only auxiliaries, 'to', articles
# and a set-off 'however' between ('do not apply', 'not to escalate', 'not be apportioned',
# 'does not, however, apply'). 'No. 86' is a number and 'no longer' a change.
NEGATED = r"(?:\b(?:not|never|cannot|no(?!\.))|n't)(?:\W+(?:be|been|to|a|an|the|however|also))*\W+$"
# A required negative predicate keeps its negator before its verb.
NOT = r"(?:\bnot|\bnever|n't)\W+"
# A required prohibition keeps its negator directly before its verb.
DO_NOT = r"\b(?:do not|don't|never|must not)\W+"
# The text before an item of a prohibited list: the negator, then only earlier items of
# that list, each closed by a comma, 'or' or ', or'.
IN_PROHIBITED_LIST = DO_NOT + r"(?:[^,.;:]+?(?:,(?:\s+or)?|\s+or)\s+)*$"


def flat(text: str) -> str:
    """`text` on one line, each run of whitespace reduced to a space."""
    return " ".join(text.split())


def skill_text(skill: str) -> str:
    return (SKILLS / skill / "SKILL.md").read_text(encoding="utf-8")


def raw_section(skill: str, heading: str) -> str:
    """The Markdown under the first `## <heading>...` until the next `## ` heading."""
    text = skill_text(skill)
    start = re.search(rf"^## {re.escape(heading)}.*$", text, re.MULTILINE)
    assert start, f"{skill} has no '## {heading}' section"
    end = re.compile(r"^## ", re.MULTILINE).search(text, start.end())
    return text[start.end() : end.start() if end else len(text)]


def section(skill: str, heading: str) -> str:
    return flat(raw_section(skill, heading))


def workflow_step(skill: str, number: int | str) -> str:
    """Workflow step `number` with its indented continuation paragraphs, up to the next step."""
    workflow = raw_section(skill, "Workflow")
    start = re.search(rf"^{number}\. ", workflow, re.MULTILINE)
    assert start, f"{skill} has no workflow step {number}"
    end = re.compile(r"^\d+[a-z]?\. ", re.MULTILINE).search(workflow, start.end())
    return flat(workflow[start.start() : end.start() if end else len(workflow)])


def table_row(skill: str, heading: str, first_cell: str) -> list[str]:
    """The other cells of the table row under `## <heading>` whose first cell is `first_cell`."""
    for line in raw_section(skill, heading).splitlines():
        cells = [flat(cell) for cell in line.strip().strip("|").split("|")]
        if line.lstrip().startswith("|") and cells[0] == first_cell:
            return cells[1:]
    raise AssertionError(f"{skill} has no '{first_cell}' row under '## {heading}'")


def sentences(text: str) -> list[str]:
    """Sentences of normalised text; 'No. 86' and paragraph numbers such as 'R320.7' do not end one."""
    return re.split(r"(?<=\.)\s+(?=[A-Z*\[(])", text)


def affirms(sentence: str, pattern: str) -> bool:
    """`pattern` matches somewhere in `sentence` with no negator directly before it."""
    return any(
        not re.search(NEGATED, sentence[: match.start()], re.IGNORECASE)
        for match in re.finditer(rf"(?=(?:{pattern}))", sentence, re.IGNORECASE)
    )


def records(skill: str) -> dict[str, dict[str, object]]:
    payload = json.loads((SKILLS / skill / "sources.json").read_text(encoding="utf-8"))
    return {str(source["url"]): source for source in payload["sources"]}


def card(name: str) -> str:
    return flat((CASES / f"{name}.md").read_text(encoding="utf-8"))


def card_section(name: str, heading: str) -> str:
    text = (CASES / f"{name}.md").read_text(encoding="utf-8")
    match = re.search(rf"^## {re.escape(heading)}\n(.*?)(?=^## |\Z)", text, re.MULTILINE | re.DOTALL)
    assert match, f"{name} has no '## {heading}' section"
    return flat(match.group(1))


def markdown_fence(skill: str, heading: str) -> str:
    fence = re.search(
        rf"^## {re.escape(heading)}\n.*?```markdown\n(.*?)^```",
        skill_text(skill),
        re.MULTILINE | re.DOTALL,
    )
    assert fence, f"{skill} has no markdown fence under '## {heading}'"
    return fence.group(1)


class SkillProseAssertions(unittest.TestCase):
    """Shared assertions for skill prose TestCase subclasses."""

    def assert_carries(self, text: str, *terms: str) -> None:
        folded = text.casefold()
        for term in terms:
            with self.subTest(term=term):
                self.assertIn(term.casefold(), folded)

    def assert_sentence(self, text: str, *patterns: str, affirmed: tuple[str, ...] = ()) -> None:
        """One sentence of `text` matches every pattern, case-insensitively, and each
        `affirmed` pattern with no negator directly before it."""
        with self.subTest(patterns=patterns, affirmed=affirmed):
            self.assertTrue(
                any(
                    all(re.search(pattern, sentence, re.IGNORECASE) for pattern in patterns)
                    and all(affirms(sentence, pattern) for pattern in affirmed)
                    for sentence in sentences(text)
                ),
                f"no sentence matches all of {patterns} with {affirmed} affirmed",
            )

    def assert_prohibited(self, text: str, *actions: str) -> None:
        """Each action is named in `text`, and every mention of it is an item of a list
        that a prohibition governs."""
        for action in actions:
            with self.subTest(prohibited=action):
                mentions = [
                    sentence[: match.start()]
                    for sentence in sentences(text)
                    for match in re.finditer(action, sentence, re.IGNORECASE)
                ]
                self.assertTrue(mentions, f"{action!r} is not named")
                for before in mentions:
                    self.assertTrue(
                        re.search(IN_PROHIBITED_LIST, before, re.IGNORECASE),
                        f"{action!r} is not inside a prohibited list after {before!r}",
                    )

    def assert_client_intake(self, skill: str) -> str:
        text = skill_text(skill)
        gate = section(skill, "Before sharing client material")
        self.assertLess(text.index("## Before sharing client material"), text.index("## Inputs"))
        self.assert_sentence(gate, r"\bTPB\(GS\) 55/2026 paragraph 23\b", r"\bentering client information into AI models and tools\b")
        self.assert_sentence(gate, r"practitioner", r"approved environment", r"each client", r"this tool")
        self.assert_sentence(gate, r"third-party disclosure", r"each client's permission first")
        self.assert_sentence(gate, r"no third-party disclosure", r"legal duty", r"\bparagraph 20\b")
        self.assert_sentence(gate, r"missing or unclear", r"stop and do not request, process or repeat")
        self.assert_sentence(gate, r"only the missing check", r"without client details")
        self.assert_sentence(gate, r"wholly fabricated", r"missing permission", r"reviewer exception")
        return gate

    def assert_cited_and_recorded(self, skill: str, *urls: str, exact_index: bool = False) -> None:
        text = skill_text(skill)
        indexed = records(skill)
        if exact_index:
            self.assertEqual(set(indexed), set(urls), "every indexed source is cited and checked here")
        for url in urls:
            with self.subTest(skill=skill, url=url):
                self.assertIn(f"]({url})", text)
                record = indexed[url]
                self.assertEqual(record["verification_status"], PENDING)
                self.assertEqual(record["checked_at"], "")
                self.assertEqual(record["fact"], PENDING_FACT)
                self.assertRegex(str(record["review_required_since"]), ISO_DATE)


class AffirmedProseAssertions(unittest.TestCase):
    """Shared all-affirmed sentence assertion for AML/CTF prose TestCase subclasses."""

    def assert_sentence(self, text: str, *patterns: str) -> None:
        """One sentence of `text` affirms every pattern: each matches with no negator directly before it."""
        with self.subTest(patterns=patterns):
            self.assertTrue(
                any(all(affirms(sentence, pattern) for pattern in patterns) for sentence in sentences(text)),
                f"no sentence matches all of {patterns}",
            )
