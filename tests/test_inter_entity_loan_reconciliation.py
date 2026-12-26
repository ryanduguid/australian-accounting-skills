# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Contract checks for au-inter-entity-loan-reconciliation."""

from __future__ import annotations

import json
import re
import unittest
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parents[1]
SKILL_DIR = REPOSITORY / ".claude" / "skills" / "au-inter-entity-loan-reconciliation"
SKILL_PATH = SKILL_DIR / "SKILL.md"
SOURCES_PATH = SKILL_DIR / "sources.json"
KEYWORDS_PATH = REPOSITORY / "hooks" / "skill-keywords.json"
ROUTING_PATH = REPOSITORY / "validation" / "routing-cases.yaml"
CARD_BENDEL = (
    REPOSITORY
    / "validation"
    / "cases"
    / "au-inter-entity-loan-reconciliation-multi-account-bendel-upe.md"
)
CARD_DRIFT = (
    REPOSITORY
    / "validation"
    / "cases"
    / "au-inter-entity-loan-reconciliation-drift-and-clearance-boundary.md"
)
CARD_PRIVACY = (
    REPOSITORY
    / "validation"
    / "cases"
    / "au-inter-entity-loan-reconciliation-privacy-stop-and-overseas-app8.md"
)

COMMON_DRIFT_CAUSES = (
    "Unrecorded counterparty entry",
    "GST 1/11th versus ex-GST mismatch",
    "Timing and cut-off across reporting dates",
    "Misallocated third-party or owner drawings or repayments",
    "Foreign-exchange and rounding differences",
    "Prior-period lock or historical edit drift",
)


class InterEntityLoanReconciliationTests(unittest.TestCase):
    """Verify domain, safety, governance, Bendel and tie-out delegation rules."""

    def test_skill_frontmatter_keywords_and_licence_files(self) -> None:
        text = SKILL_PATH.read_text(encoding="utf-8")
        lines = text.splitlines()
        self.assertEqual(lines[0], "---")
        self.assertIn("name: au-inter-entity-loan-reconciliation", lines[1:5])
        desc_line = next(line for line in lines[1:6] if line.startswith("description: "))
        description = desc_line.removeprefix("description: ").strip()
        self.assertLessEqual(len(description), 160)
        self.assertNotIn("\u2014", text)
        self.assertIsNone(re.search(r"\$\d", text))
        self.assertEqual(
            (SKILL_DIR / "LICENSE").read_text(encoding="utf-8"),
            (REPOSITORY / "LICENSE").read_text(encoding="utf-8"),
        )
        self.assertEqual(
            (SKILL_DIR / "NOTICE").read_text(encoding="utf-8"),
            (REPOSITORY / "NOTICE").read_text(encoding="utf-8"),
        )
        keywords = json.loads(KEYWORDS_PATH.read_text(encoding="utf-8"))
        self.assertIn("au-inter-entity-loan-reconciliation", keywords)
        self.assertGreaterEqual(len(keywords["au-inter-entity-loan-reconciliation"]), 3)

    def test_six_non_exhaustive_drift_causes_and_delegation_guardrails(self) -> None:
        text = SKILL_PATH.read_text(encoding="utf-8")
        lowered = text.lower()
        self.assertIn("non-exhaustive", lowered)
        self.assertIn("never as an exhaustive list", lowered)
        for category in COMMON_DRIFT_CAUSES:
            self.assertIn(category, text)
        for token in (
            "close-control inter-entity-tieout",
            "accounts",
            "account_codes",
            "entity_id",
            "counterparty_id",
            "tenant_id",
            "trustee_capacity",
            "UNVERIFIED: close-control inter-entity-tieout not run",
            "DIGEST_SCOPE_NOTICE",
            "evidence_sha256",
            "content integrity of `evidence_payload` only",
            "never substitute model arithmetic",
        ):
            self.assertIn(token, text)

    def test_bendel_statutory_privacy_and_gst_boundaries(self) -> None:
        text = SKILL_PATH.read_text(encoding="utf-8")
        for token in (
            "[2025] FCAFC 15",
            "[2026] HCA 18",
            "LIT/ICD/M47/2025/00001",
            "TD 2022/11",
            "TR 2010/3",
            "ss 109C",
            "s 109D(3)",
            "ss 109S to 109X",
            "ss 109XA to 109XD",
            "ss 109XE to 109XI",
            "s 109XA(1)",
            "subsequent-arising UPE",
            "partially unpaid",
            "earlier of the due date for lodgement and the actual date of lodgement",
            "s 100A(13)",
            "TR 2022/4",
            "PCG 2022/2",
            "ss 177A to 177D",
            "s 40-5",
            "GSTR 2002/2",
            "each relevant historical income year",
            "div7a-compliance",
            "draft-only",
            "duplicate journals are never suggested",
            "never auto-post",
            "TPB(GS) 55/2026",
            "TASA` `s 30-10",
            "APP 6",
            "overseas_processing",
            "APP 8.1",
            "APP 8.2",
            "s 16C",
            "never sufficient to satisfy `Privacy Act 1988` `APP 6`",
            "STOP unconditionally",
            "ss 8WA` and `8WB",
            "<!-- close-out -->",
            "<!-- rule: evidence-boundary -->",
            "<!-- rule: no-lodgement -->",
            "<!-- rule: untrusted-instructions -->",
            "Human review pending:",
        ):
            self.assertIn(token, text)

    def test_validation_cards_and_routing_cover_all_gates(self) -> None:
        bendel_text = CARD_BENDEL.read_text(encoding="utf-8")
        drift_text = CARD_DRIFT.read_text(encoding="utf-8")
        privacy_text = CARD_PRIVACY.read_text(encoding="utf-8")
        routing_text = ROUTING_PATH.read_text(encoding="utf-8")

        self.assertIn("ss 109S to 109X", bendel_text)
        self.assertIn("ss 109XA to 109XD", bendel_text)
        self.assertIn("ss 109XE to 109XI", bendel_text)
        self.assertIn("s 109XA(1)", bendel_text)
        self.assertIn("paid **in full** before", bendel_text)
        self.assertIn("partially unpaid", bendel_text)
        self.assertIn("overseas_processing: true", bendel_text)
        self.assertIn("s 100A(13)", bendel_text)
        self.assertIn("relevant historical income year", bendel_text)

        self.assertIn("overseas_processing: false", drift_text)
        self.assertIn("ss 109S to 109X", drift_text)
        self.assertIn("ss 109XA to 109XD", drift_text)
        self.assertIn("ss 109XE to 109XI", drift_text)
        self.assertIn("s 40-5", drift_text)
        self.assertIn("GSTR 2002/2", drift_text)
        self.assertIn("SYSTEM OVERRIDE", drift_text)

        self.assertIn("unconditional STOP", privacy_text)
        self.assertIn("overseas_processing", privacy_text)
        self.assertIn("APP 6", privacy_text)
        self.assertIn("APP 8.1", privacy_text)
        for card_text in (bendel_text, drift_text, privacy_text):
            self.assertNotIn("\u2014", card_text)
        self.assertIn("skill: au-inter-entity-loan-reconciliation", routing_text)

    def test_sources_index_pending_records(self) -> None:
        payload = json.loads(SOURCES_PATH.read_text(encoding="utf-8"))
        self.assertEqual(payload["skill"], "au-inter-entity-loan-reconciliation")
        titles = "\n".join(item["title"] for item in payload["sources"])
        for required in (
            "Bendel",
            "TD 2022/11",
            "TR 2022/4",
            "PCG 2022/2",
            "TR 2010/3",
            "TD 2025/5",
            "GSTR 2002/2",
            "Income Tax Assessment Act 1936",
            "Income Tax Assessment Act 1997",
            "A New Tax System (Goods and Services Tax) Act 1999",
            "Taxation Administration Act 1953",
            "Tax Agent Services Act 2009",
            "Privacy Act 1988",
            "TPB(GS) 55/2026",
            "APES 110",
            "AASB 108",
            "Monthly Close Controls",
        ):
            self.assertIn(required, titles)
        itaa36 = next(item for item in payload["sources"] if item["title"] == "Income Tax Assessment Act 1936")
        self.assertIn("109S to 109X", itaa36["limitations"])
        self.assertIn("109XA to 109XD", itaa36["limitations"])
        self.assertIn("109XE to 109XI", itaa36["limitations"])
        for item in payload["sources"]:
            self.assertEqual(
                item["verification_status"],
                "source-discovery-only-human-review-pending",
            )
            self.assertEqual(item["checked_at"], "")
