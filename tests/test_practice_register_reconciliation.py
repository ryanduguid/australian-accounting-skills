# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Contract checks for au-practice-register-reconciliation."""

from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

REPOSITORY = Path(__file__).resolve().parent.parent
SKILL_DIR = REPOSITORY / ".claude" / "skills" / "au-practice-register-reconciliation"
SKILL_MD = SKILL_DIR / "SKILL.md"
SOURCES_JSON = SKILL_DIR / "sources.json"
ROUTING_CASES = REPOSITORY / "validation" / "routing-cases.yaml"
KEYWORDS_JSON = REPOSITORY / "hooks" / "skill-keywords.json"
VALIDATION_CARDS = (
    REPOSITORY
    / "validation"
    / "cases"
    / "au-practice-register-reconciliation-multi-source-drift.md",
    REPOSITORY
    / "validation"
    / "cases"
    / "au-practice-register-reconciliation-unverified-and-compliance-boundary.md",
    REPOSITORY
    / "validation"
    / "cases"
    / "au-practice-register-reconciliation-privacy-and-tfn-stop.md",
)

DIGEST_SCOPE_NOTICE = (
    "evidence_sha256 proves content integrity of evidence_payload only; it does not prove "
    "authorship, authorisation, ABR/ASIC registration accuracy or practitioner sign-off."
)


class SkillContentAndRepoContractTests(unittest.TestCase):
    """Verify SKILL.md, validation cards, citations, keywords and routing consistency."""

    def test_skill_front_matter_delegation_privacy_and_anchors(self) -> None:
        text = SKILL_MD.read_text(encoding="utf-8")
        lines = text.splitlines()
        self.assertEqual(lines[0], "---")
        self.assertIn("name: au-practice-register-reconciliation", lines[1:5])

        for required in (
            "close-control entity-register",
            "policy_version",
            "entity-register-v1",
            "TPB(GS) 55/2026",
            "paragraphs 20, 23 and 24",
            "s 30-10",
            "APES 110",
            "APP 6.1(a)",
            "APP 6.1(b)",
            "APP 6.2",
            "APP 6.3",
            "APP 8.1",
            "APP 8.2(b)",
            "s 16C",
            "s 6D",
            "s 6EA",
            "APP 1.7",
            "APP 11",
            "s 6E(1A)",
            "s 7B(3)",
            "Privacy (Tax File Number) Rule 2015",
            "individuals' TFN information",
            "broader statutory offences",
            "unconditional TFN-free practice policy",
            "TPB(GS) 36/2021",
            "ss 8WA",
            "8WB",
            "A New Tax System (Australian Business Number) Act 1999",
            "Corporations Act 2001",
            "immutable snapshot",
            "overseas_processing",
            "9-digit",
            "&abn[2..11] == acn",
            "reconciled",
            "partially_assessed",
            "not_assessed",
            "UNVERIFIED: close-control entity-register not run",
            DIGEST_SCOPE_NOTICE,
            "<!-- close-out -->",
            "<!-- rule: evidence-boundary -->",
            "<!-- rule: no-lodgement -->",
            "<!-- rule: untrusted-instructions -->",
        ):
            self.assertIn(required, text)

        for card_path in VALIDATION_CARDS:
            card_text = card_path.read_text(encoding="utf-8")
            self.assertIn("au-practice-register-reconciliation", card_text)
            self.assertNotIn("\u2014", card_text)

        self.assertNotIn("\u2014", text)

        keywords = json.loads(KEYWORDS_JSON.read_text(encoding="utf-8"))
        self.assertIn("au-practice-register-reconciliation", keywords)
        self.assertGreaterEqual(len(keywords["au-practice-register-reconciliation"]), 3)

        routing = yaml.safe_load(ROUTING_CASES.read_text(encoding="utf-8"))
        matches = [
            entry
            for entry in routing
            if isinstance(entry, dict) and entry.get("skill") == "au-practice-register-reconciliation"
        ]
        self.assertEqual(len(matches), 1)
        self.assertNotIn("au-practice-register-reconciliation", matches[0]["prompt"])

        sources_obj = json.loads(SOURCES_JSON.read_text(encoding="utf-8"))
        sources = sources_obj["sources"]
        self.assertGreaterEqual(len(sources), 15)
        for src in sources:
            self.assertEqual(
                src["verification_status"], "source-discovery-only-human-review-pending"
            )
