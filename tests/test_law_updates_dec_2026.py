# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Regression checks for December 2026 law and regulator wording updates."""

from __future__ import annotations

import json
import unittest
from pathlib import Path

SKILLS = Path(__file__).resolve().parents[1] / ".claude" / "skills"


class December2026SkillUpdatesTests(unittest.TestCase):
    def test_business_acquisition_review_separates_land_options_and_50m_notice(self) -> None:
        skill_dir = SKILLS / "au-business-acquisition-review"
        text = " ".join((skill_dir / "SKILL.md").read_text(encoding="utf-8").split())
        self.assertIn(
            "from 1 October 2026, an option or right to acquire Australian land "
            "are taxable Australian real property (s 855-20 of the ITAA 1997) "
            "and need a clearance certificate",
            text,
        )
        self.assertIn("s 14-225(2) declaration", text)
        self.assertIn("s 14-226", text)
        self.assertIn("statutory threshold in s 14-210(4)", text)
        self.assertIn("TAA 1953 Sch 1 s 14-210(3)(d) and (4)", text)
        self.assertNotIn("; vendor declarations can apply to those", text)
        urls = {
            s["url"]
            for s in json.loads((skill_dir / "sources.json").read_text(encoding="utf-8"))["sources"]
        }
        self.assertIn("https://www.legislation.gov.au/C2004A05138/latest/text", urls)
        self.assertIn("https://www.legislation.gov.au/C1953A00001/latest/text", urls)

    def test_asic_company_changes_records_shutdown_late_fee_relief_and_bpay_limit(self) -> None:
        skill_dir = SKILLS / "au-asic-company-changes"
        text = " ".join((skill_dir / "SKILL.md").read_text(encoding="utf-8").split())
        self.assertIn("23 December 2026 (5 pm) to 4 January 2027 (9 am)", text)
        self.assertIn("will not take regulatory action or pursue late fees", text)
        self.assertIn("existing invoices can still be paid by BPAY", text)
        self.assertIn("do not assume every late payment qualifies", text)
        urls = {
            s["url"]
            for s in json.loads((skill_dir / "sources.json").read_text(encoding="utf-8"))["sources"]
        }
        self.assertIn(
            "https://www.asic.gov.au/online-services/online-services-information-and-support/service-availability",
            urls,
        )


if __name__ == "__main__":
    unittest.main()
