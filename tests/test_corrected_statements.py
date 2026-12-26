# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Statements an audit on 26 December 2026 found wrong: the right words stay and the wrong ones don't return."""

from __future__ import annotations

import unittest

from skill_prose import card_section, skill_text

CORRECTIONS = (
    # Social Security Act 1991 ss 9(1), 1077 and 1078: 1 pensioner makes a pensioner couple.
    ("au-centrelink-entitlements", "couples (1 or both members on a pension)", "or one-pensioner couples respectively"),
    # A New Tax System (Family Assistance) Act 1999 Sch 3 cl 2(1).
    ("au-centrelink-entitlements", "less deductible child maintenance expenditure", "reportable employer super"),
    # ITAA 1997 s 50-52: a registered charity is exempt only if endorsed.
    ("au-not-for-profit", "a charity endorsed as exempt from income tax", "charity that self-assesses"),
    # ITAA 1997 s 40-95(2): 5 years from contract to start time.
    ("plant-and-equipment-costing", "if its start time is within 5 years of then", "determination of their vintage"),
    # Tax Laws Amendment (2011 Measures No. 9) Act 2012 Sch 3 item 11.
    ("plant-and-equipment-costing", "Sch 3 Pt 3 (item 11, 1 July 2012)", "Sch 3 Pt 2"),
    ("contract-cost-tracking", "at the time s 40-95(2) specifies", "in force at acquisition"),
    # The example counted commitments inside the cost to complete and again beside it.
    ("contract-cost-tracking", "remaining commitments, uncommitted cost to complete", "commitments, cost to complete)"),
    # Building and Construction Industry Security of Payment Act 1999 (NSW) s 13(3)(b).
    ("retention-schedule", "NSW has the equivalent in s 13(3)(b)", "No equivalent NSW provision"),
    ("au-transfer-duty", "may disregard the goods' value where goods make up most", None),
    ("tax-invoice-review", "as GSTR 2026/1 explains them", "GSTR 2026/D2"),
    ("au-clearing-account-tieout", "released in `v1.4.0`", "upcoming `v1.4.0`"),
)


class CorrectedStatementTests(unittest.TestCase):
    def test_each_correction_stays(self) -> None:
        for skill, right, wrong in CORRECTIONS:
            with self.subTest(skill=skill, right=right):
                text = " ".join(skill_text(skill).split())
                self.assertIn(right, text)
                if wrong:
                    self.assertNotIn(wrong, text)

    def test_an_entity_absent_from_any_source_is_missing_in_source(self) -> None:
        inputs = card_section("au-practice-register-reconciliation-multi-source-drift", "Synthetic inputs")
        self.assertIn("`ent_2222cccc3333dddd`: `missing_in_source` (absent from `src_asic`)", inputs)


if __name__ == "__main__":
    unittest.main()
