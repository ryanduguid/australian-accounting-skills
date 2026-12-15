# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Skills that meet the enacted Tax Reform No. 3 Act keep its assent, commencement and application dates."""

from __future__ import annotations

import json
import re
import unittest
from pathlib import Path

SKILLS = Path(__file__).resolve().parents[1] / ".claude" / "skills"
ACT = "*Treasury Laws Amendment (Tax Reform No. 3) Act 2026*"
ACT_URL = "https://www.legislation.gov.au/C2026A00112/asmade/text"
RATES_ACT_URL = "https://www.legislation.gov.au/C2026A00113/asmade/text"
ITTPA_URL = "https://www.legislation.gov.au/C2004A05128/latest/text"


def skill_text(skill: str) -> str:
    return re.sub(r"\s+", " ", (SKILLS / skill / "SKILL.md").read_text(encoding="utf-8"))


def step(text: str, start: str, end: str) -> str:
    begin = text.index(start)
    return text[begin : text.index(end, begin)]


def recorded_urls(skill: str) -> set[str]:
    payload = json.loads((SKILLS / skill / "sources.json").read_text(encoding="utf-8"))
    return {source["url"] for source in payload["sources"]}


class TaxReformNo3StatusTests(unittest.TestCase):
    def test_each_skill_cites_and_records_the_enacted_act(self) -> None:
        for skill in (
            "au-trust-distributions",
            "au-super-contribution-caps",
            "au-rental-property",
            "au-restructure-rollovers",
            "au-managed-fund-amit",
            "au-mit-amit-trustee",
        ):
            with self.subTest(skill=skill):
                self.assertIn(f"]({ACT_URL})", skill_text(skill))
                self.assertIn(ACT_URL, recorded_urls(skill))

    def test_trust_minimum_tax_status_names_both_acts_and_future_application(self) -> None:
        text = skill_text("au-trust-distributions")
        note = step(text, "5. The minimum tax on discretionary trusts", "6. **Pre-sign-off QA review.**")
        self.assertNotIn("not law on 4 November 2026", text)
        self.assertIn(ACT, note)
        self.assertIn("*Income Tax Rates Amendment (Minimum Tax on Discretionary Trusts) Act 2026*", note)
        self.assertIn("2 December 2026", note)
        self.assertIn("commencing on 1 January 2027", note)
        self.assertIn("income years starting on or after 1 July 2028", note)
        self.assertNotIn("includes 1 July 2028", note)
        self.assertIn("Subdivision 126-Z", note)
        self.assertIn("1 July 2027 to 30 June 2030", note)
        self.assertIn("Division 6F", note)
        self.assertIn(
            "Do not apply the Schedule 1 minimum tax or Schedule 3 Excluded Election Trust provisions to 2026-27 or 2027-28 trust returns",
            note,
        )
        self.assertIn("do not apply Schedule 2 Subdivision 126-Z rollover relief to transfers before 1 July 2027", note)
        self.assertNotIn("Do not apply these future-year provisions to 2026-27 or 2027-28 trust returns", note)
        self.assertIn(f"]({RATES_ACT_URL})", text)
        self.assertIn(RATES_ACT_URL, recorded_urls("au-trust-distributions"))

    def test_june_2026_quarter_payday_super_transitional_relief_is_enacted_for_2026_27(self) -> None:
        text = skill_text("au-super-contribution-caps")
        cap_test = step(text, "3. Concessional cap:", "4. Excess concessional")
        self.assertIn("employer contribution for the quarter ending 30 June 2026", cap_test)
        self.assertIn(f"Schedule 6 to the [{ACT}]({ACT_URL})", cap_test)
        self.assertIn("Subdivision 291-B (s 291-25)", cap_test)
        self.assertIn("1 July 2026 and 28 July 2026", cap_test)
        self.assertIn("never a sacrificed contribution", cap_test)
        self.assertIn("would exceed the basic concessional contributions cap", cap_test)
        self.assertIn("does not reduce counted concessional contributions below the basic cap", cap_test)
        self.assertIn(ITTPA_URL, recorded_urls("au-super-contribution-caps"))
        headroom = step(text, "7. **Proposed salary sacrifice.**", "8. **First home super saver release.**")
        self.assertIn("In 2026-27 this includes any June 2026 quarter contributions from step 3", headroom)
        self.assertIn("never disregards a sacrificed contribution", headroom)

    def test_new_dwelling_meaning_cites_enacted_schedule_5_for_2027_28_and_later(self) -> None:
        loans = step(skill_text("au-rental-property"), "3. Trace borrowed funds", "4. Apply supported")
        self.assertIn(f"Schedule 5 to the [{ACT}]({ACT_URL})", loans)
        self.assertIn("repeals s 26-160", loans)
        self.assertIn("Subdivision 960-V", loans)
        self.assertIn("s 960-580", loans)
        self.assertIn("s 960-590", loans)
        self.assertIn("2027-28 income year and later income years", loans)
        self.assertIn("Do not apply s 26-155 or Subdivision 960-V of the ITAA 1997 to 2026-27 or earlier returns", loans)

    def test_restructure_rollovers_and_amit_skills_record_enacted_schedules_2_and_4(self) -> None:
        rollover = step(skill_text("au-restructure-rollovers"), "8. Record who must choose", "9. Route the consequences")
        self.assertIn("Subdivision 126-Z", rollover)
        self.assertIn("1 July 2027 to 30 June 2030", rollover)
        self.assertIn("Do not use Subdivision 126-Z in a current-law matrix for transfers before 1 July 2027", rollover)
        amit_member = skill_text("au-managed-fund-amit")
        self.assertIn("s 276-455(3)", amit_member)
        self.assertIn("s 104-107D(2)", amit_member)
        self.assertIn("Schedule 4", amit_member)
        amit_trustee = skill_text("au-mit-amit-trustee")
        self.assertIn("Schedule 4", amit_trustee)
        self.assertIn("s 276-345(6)", amit_trustee)


if __name__ == "__main__":
    unittest.main()
