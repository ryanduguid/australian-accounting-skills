# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Validate skills.sh.json structure, schema bounds and skill inventory offline."""

from __future__ import annotations

import json
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CONFIG_PATH = ROOT / "skills.sh.json"
SKILLS_DIR = ROOT / ".claude" / "skills"
SCHEMA_URL = "https://skills.sh/schemas/skills.sh.schema.json"
ALLOWED_KEYS = {"$schema", "schema", "notGrouped", "groupings", "hidden", "redirects", "paths"}
GROUP_ALLOWED_KEYS = {"title", "description", "skills"}


class SkillsShTests(unittest.TestCase):
    def test_skills_sh_config_matches_schema_and_inventory(self) -> None:
        config = json.loads(CONFIG_PATH.read_text(encoding="utf-8"))
        self.assertIsInstance(config, dict)
        self.assertLessEqual(set(config), ALLOWED_KEYS)
        self.assertEqual(config.get("$schema"), SCHEMA_URL)
        self.assertIn(config.get("notGrouped"), {"top", "bottom"})

        groupings = config.get("groupings")
        self.assertIsInstance(groupings, list)
        self.assertTrue(1 <= len(groupings) <= 50)

        seen_titles: set[str] = set()
        grouped_skills: list[str] = []
        for group in groupings:
            self.assertIsInstance(group, dict)
            self.assertLessEqual(set(group), GROUP_ALLOWED_KEYS)
            self.assertIn("title", group)
            self.assertIn("skills", group)

            title = group["title"]
            self.assertIsInstance(title, str)
            self.assertTrue(1 <= len(title) <= 120)
            self.assertEqual(title, title.strip())
            self.assertNotIn(title, seen_titles)
            seen_titles.add(title)

            if "description" in group:
                description = group["description"]
                self.assertIsInstance(description, str)
                self.assertLessEqual(len(description), 500)

            skills = group["skills"]
            self.assertIsInstance(skills, list)
            self.assertTrue(1 <= len(skills) <= 500)
            grouped_skills.extend(skills)

        self.assertEqual(len(grouped_skills), len(set(grouped_skills)))
        discovered = {path.name for path in SKILLS_DIR.iterdir() if path.is_dir()}
        self.assertEqual(set(grouped_skills), discovered)


if __name__ == "__main__":
    unittest.main()
