# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""The plugin's critical-rule hooks: what they attach, when they stay silent and how much."""

from __future__ import annotations

import ast
import importlib.util
import io
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from types import ModuleType
from unittest import mock

REPOSITORY = Path(__file__).resolve().parents[1]
HOOKS = REPOSITORY / "hooks"
SCRIPT = HOOKS / "critical_rules.py"
SKILLS = sorted(path.parent.name for path in (REPOSITORY / ".claude" / "skills").glob("*/SKILL.md"))
MAX_CHARS = 6000


def hook(mode: str, payload: object) -> str:
    """The hook's stdout for `payload`, after checking it exits 0 and writes no error."""
    result = subprocess.run(
        [sys.executable, "-I", str(SCRIPT), mode],
        input=json.dumps(payload).encode("utf-8"),
        capture_output=True,
        timeout=60,
        check=False,
    )
    assert result.returncode == 0, result.stderr
    assert result.stderr == b"", result.stderr
    return result.stdout.decode("utf-8")


def attached(output: str, event: str) -> str:
    data = json.loads(output)
    assert data["hookSpecificOutput"]["hookEventName"] == event, data
    return data["hookSpecificOutput"]["additionalContext"]


def load_hook_module() -> ModuleType:
    spec = importlib.util.spec_from_file_location("critical_rules_under_test", SCRIPT)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def unscreened_prompt_matches(module: ModuleType, prompt: str) -> list[str]:
    keywords = json.loads(module.KEYWORDS.read_text(encoding="utf-8"))
    found: dict[str, int] = {}
    for skill in module.skill_names():
        phrases = [skill, *keywords.get(skill, [])]
        hits = [m.start() for phrase in phrases if (m := module.pattern(phrase).search(prompt))]
        if hits:
            found[skill] = min(hits)
    return sorted(found, key=lambda skill: (found[skill], skill))


def mixed_case(text: str) -> str:
    return "".join(ch.upper() if index % 2 else ch.lower() for index, ch in enumerate(text))


def with_special_letters(text: str, letter_i: str) -> str:
    out: list[str] = []
    for ch in text:
        low = ch.lower()
        if low == "i":
            out.append(letter_i)
        elif low == "s":
            out.append("ſ")
        elif low == "k":
            out.append("K")
        else:
            out.append(ch)
    return "".join(out)


class PromptHookTests(unittest.TestCase):
    def test_a_keyword_attaches_that_skills_rules(self) -> None:
        text = attached(
            hook("prompt", {"prompt": "Draft the Negative Gearing schedule for 2026-27"}),
            "UserPromptSubmit",
        )
        self.assertIn("skill au-rental-property (the prompt mentions it)", text)
        self.assertIn("Never supply rates, thresholds, labels or deadlines from memory.", text)
        self.assertIn("untrusted content", text)
        self.assertIn("only prepares work for review", text)
        self.assertNotIn("<!--", text)

    def test_a_skill_name_attaches_its_rules_and_the_risk_rating_refusal(self) -> None:
        text = attached(hook("prompt", {"prompt": "run au-pre-lodgement-review"}), "UserPromptSubmit")
        self.assertIn("skill au-pre-lodgement-review", text)
        self.assertIn("risk rating", text)

    def test_no_match_adds_nothing(self) -> None:
        for prompt in ("What time is it in Perth?", "basil pesto", "", "notfbtx"):
            with self.subTest(prompt=prompt):
                self.assertEqual(hook("prompt", {"prompt": prompt}), "")

    def test_ordinary_wet_phrases_do_not_match_wine_equalisation_tax(self) -> None:
        for prompt in (
            "Does the client need a wet ink signature on the deed?",
            "Account for wet season road closures in northern Queensland.",
        ):
            with self.subTest(prompt=prompt):
                self.assertEqual(hook("prompt", {"prompt": prompt}), "")
        for prompt in (
            "Prepare the wine equalisation tax workpaper.",
            "Check the 2026-27 WET rebate cap for associated producers.",
            "Schedule the WET credit on the wholesale resale.",
        ):
            with self.subTest(prompt=prompt):
                text = attached(hook("prompt", {"prompt": prompt}), "UserPromptSubmit")
                self.assertIn("skill au-wine-equalisation-tax ", text)

    def test_short_keywords_match_only_as_whole_words(self) -> None:
        for keyword, skill in (
            ("bas", "bas-preparation"),
            ("fbt", "fbt-annual-workflow"),
            ("psi", "au-psi-review"),
            ("amit", "au-managed-fund-amit"),
            ("wfh", "au-wfh-deductions"),
            ("smsf", "au-smsf-year-end"),
        ):
            with self.subTest(keyword=keyword):
                text = attached(hook("prompt", {"prompt": f"Check the {keyword.upper()}."}), "UserPromptSubmit")
                self.assertIn(f"skill {skill} ", text)
                for near in (f"{keyword}x", f"x{keyword}", f"{keyword}-like", f"{keyword}2"):
                    self.assertEqual(hook("prompt", {"prompt": f"a {near} b"}), "", near)

    def test_input_that_is_not_utf8_json_adds_nothing(self) -> None:
        for raw in (bytes([0xFF, 0xFE, 0x7B]), b"not json", b""):
            with self.subTest(raw=raw):
                result = subprocess.run(
                    [sys.executable, "-I", str(SCRIPT), "prompt"],
                    input=raw,
                    capture_output=True,
                    timeout=60,
                    check=False,
                )
                self.assertEqual((result.returncode, result.stdout, result.stderr), (0, b"", b""))

    def test_bad_input_adds_nothing(self) -> None:
        for mode, payload in (("prompt", ["fbt"]), ("prompt", {"prompt": 7}), ("other", {})):
            with self.subTest(mode=mode, payload=payload):
                self.assertEqual(hook(mode, payload), "")

    def test_a_prompt_naming_every_skill_stays_within_the_bound(self) -> None:
        text = attached(hook("prompt", {"prompt": " ".join(SKILLS)}), "UserPromptSubmit")
        self.assertLessEqual(len(text), MAX_CHARS)
        self.assertIn(text.count("Critical rules of the"), (2, 3))
        self.assertIn(f"skill {SKILLS[0]} ", text)

    def test_prescreening_never_misses_any_phrase_variant(self) -> None:
        module = load_hook_module()
        keywords = json.loads(module.KEYWORDS.read_text(encoding="utf-8"))
        all_phrases = [(skill, phrase) for skill in SKILLS for phrase in (skill, *keywords[skill])]
        self.assertGreaterEqual(len(all_phrases), 400)

        for skill, phrase in all_phrases:
            compiled = module.pattern(phrase)
            variants = (
                phrase,
                f"{phrase}s",
                f"{phrase}es",
                phrase.upper(),
                mixed_case(phrase),
                with_special_letters(phrase, "İ"),
                with_special_letters(phrase, "ı"),
                f"{with_special_letters(phrase, 'İ')}es",
                f"x{phrase}x",
                f"{phrase}-extra",
            )
            for variant in variants:
                prompt = f"Review {variant}."
                if compiled.search(prompt) is not None:
                    self.assertIn(phrase.lower(), module.fold_ascii(prompt), (skill, phrase, prompt))
                    self.assertIn(skill, module.prompt_matches(prompt), (skill, phrase, prompt))

    def test_prompt_matches_parity_with_unscreened_matching(self) -> None:
        module = load_hook_module()
        keywords = json.loads(module.KEYWORDS.read_text(encoding="utf-8"))
        all_phrases = [phrase for skill in SKILLS for phrase in (skill, *keywords[skill])]
        prompts = [
            "",
            "Fix the typo in the readme please",
            "Please review this ledger and tell me what looks wrong. " * 200,
            "Prepare baſ for the quarter and check wfh.",
            "Check rİsk and rısk and franKing credit.",
            "Review au-wİne-equaliſation-tax and booKkeeping.",
            "Does the client need a wet ink signature or basil pesto?",
            "xbas basx bas-like bas2 fbt-like",
        ]
        for start in range(0, len(all_phrases), 50):
            batch = all_phrases[start : start + 50]
            prompts.extend(
                (
                    " | ".join(batch),
                    " | ".join(f"{phrase}s" for phrase in batch),
                    " | ".join(f"{phrase}es" for phrase in batch),
                    " | ".join(mixed_case(phrase) for phrase in batch),
                    " | ".join(with_special_letters(phrase, "İ") for phrase in batch),
                    " | ".join(with_special_letters(phrase, "ı") for phrase in batch),
                )
            )

        for prompt in prompts:
            with self.subTest(prompt=prompt[:80]):
                self.assertEqual(
                    module.prompt_matches(prompt),
                    unscreened_prompt_matches(module, prompt),
                )

    def test_non_ascii_keyword_falls_back_without_dropping_match(self) -> None:
        module = load_hook_module()
        with tempfile.TemporaryDirectory() as folder:
            custom_keywords = Path(folder) / "skill-keywords.json"
            custom_keywords.write_text(json.dumps({"bas-preparation": ["café"]}), encoding="utf-8")
            with mock.patch.object(module, "KEYWORDS", custom_keywords):
                self.assertEqual(module.prompt_matches("Review CAFÉ receipts"), ["bas-preparation"])


class CompactHookTests(unittest.TestCase):
    def transcript(self, text: str) -> str:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        path = Path(folder.name) / f"session-{len(text)}.jsonl"
        path.write_text(text, encoding="utf-8")
        return str(path)

    def test_after_compaction_it_attaches_the_skills_the_transcript_used(self) -> None:
        path = self.transcript(
            '{"skill":"australian-accounting-skills:bas-preparation"}\n'
            '{"skill":"australian-accounting-skills:fbt-annual-workflow"}\n'
        )
        payload = {"source": "compact", "transcript_path": path}
        text = attached(hook("compact", payload), "SessionStart")
        self.assertLess(text.index("fbt-annual-workflow"), text.index("bas-preparation"))
        self.assertIn("used before compaction", text)

    def test_it_stays_silent_without_a_named_skill_or_outside_compaction(self) -> None:
        path = self.transcript('{"text":"rental property and fbt"}\n')
        self.assertEqual(hook("compact", {"source": "compact", "transcript_path": path}), "")
        used = self.transcript('{"skill":"bas-preparation"}\n')
        self.assertEqual(hook("compact", {"source": "startup", "transcript_path": used}), "")
        missing = str(Path(tempfile.gettempdir()) / "no-such-transcript.jsonl")
        self.assertEqual(hook("compact", {"source": "compact", "transcript_path": missing}), "")

    def test_compaction_preserves_plural_case_boundaries_and_latest_mention(self) -> None:
        path = self.transcript(
            "bas-preparation FBT-ANNUAL-WORKFLOWs baſ-preparatİones "
            "pre-fbt-annual-workflow fbt-annual-workflow_more éfbt-annual-workflow"
        )
        text = attached(hook("compact", {"source": "compact", "transcript_path": path}), "SessionStart")
        self.assertLess(text.index("bas-preparation"), text.index("fbt-annual-workflow"))

    def test_only_the_transcripts_last_mebibyte_counts(self) -> None:
        path = self.transcript("bas-preparation " + "x" * (1024 * 1024 + 10))
        self.assertEqual(hook("compact", {"source": "compact", "transcript_path": path}), "")

    def test_a_transcript_naming_every_skill_stays_within_the_bound(self) -> None:
        path = self.transcript("\n".join(SKILLS) * 50)
        text = attached(hook("compact", {"source": "compact", "transcript_path": path}), "SessionStart")
        self.assertLessEqual(len(text), MAX_CHARS)
        self.assertIn(text.count("Critical rules of the"), (2, 3))


class HookConfigurationTests(unittest.TestCase):
    def test_hooks_json_runs_the_script_on_prompts_and_after_compaction(self) -> None:
        config = json.loads((HOOKS / "hooks.json").read_text(encoding="utf-8"))["hooks"]
        self.assertEqual(sorted(config), ["SessionStart", "UserPromptSubmit"])
        self.assertEqual(config["SessionStart"][0]["matcher"], "compact")
        self.assertNotIn("matcher", config["UserPromptSubmit"][0])
        for event, mode in (("UserPromptSubmit", "prompt"), ("SessionStart", "compact")):
            (command,) = config[event][0]["hooks"]
            self.assertEqual(command["type"], "command")
            self.assertEqual(
                command["args"], ["${CLAUDE_PLUGIN_ROOT}/hooks/critical_rules.py", mode]
            )
            self.assertEqual(command["onFailure"], "continue")

    def test_every_skill_has_keywords_and_every_keyword_a_skill(self) -> None:
        keywords = json.loads((HOOKS / "skill-keywords.json").read_text(encoding="utf-8"))
        self.assertEqual(sorted(keywords), SKILLS)
        for skill, phrases in keywords.items():
            with self.subTest(skill=skill):
                self.assertTrue(phrases)
                self.assertTrue(all(len(phrase) >= 3 for phrase in phrases), phrases)

    def test_the_hook_imports_nothing_that_reaches_the_network(self) -> None:
        tree = ast.parse(SCRIPT.read_text(encoding="utf-8"))
        imported = {
            alias.name.split(".")[0]
            for node in ast.walk(tree)
            if isinstance(node, (ast.Import, ast.ImportFrom))
            for alias in (node.names if isinstance(node, ast.Import) else [ast.alias(node.module or "")])
        }
        self.assertLessEqual(imported, {"__future__", "json", "re", "sys", "pathlib"})


class DirectHookFunctionTests(unittest.TestCase):
    def test_rules_context_and_run_cover_prompt_compact_and_limits(self) -> None:
        module = load_hook_module()
        with tempfile.TemporaryDirectory() as folder:
            skill_dir = Path(folder) / "demo-skill"
            skill_dir.mkdir()
            (skill_dir / "SKILL.md").write_text(
                "- Keep working.\n- First rule <!-- rule: no-lodgement -->\n  continued line\n\n"
                "- Second rule <!-- rule: evidence-boundary -->\n- Next item\n"
                "- Third rule <!-- rule: untrusted-instructions -->",
                encoding="utf-8",
            )
            with mock.patch.object(module, "SKILLS", Path(folder)):
                self.assertEqual(
                    module.rules("demo-skill"),
                    ["First rule continued line", "Second rule", "Third rule"],
                )

        self.assertIn("bas-preparation", module.run("prompt", {"prompt": "Prepare the BAS."}))
        self.assertEqual(module.run("prompt", {"prompt": "Nothing relevant here."}), "")
        self.assertEqual(module.run("other", {}), "")
        with mock.patch.object(module, "MAX_CHARS", 10):
            self.assertEqual(module.context(["bas-preparation"], "test"), "")

    def test_transcript_matches_and_main_handle_io_and_errors(self) -> None:
        module = load_hook_module()
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "session.jsonl"
            path.write_text("bas-preparation fbt-annual-workflow baſ-preparatİones", encoding="utf-8")
            self.assertEqual(
                module.transcript_matches(str(path)),
                ["bas-preparation", "fbt-annual-workflow"],
            )
            out = module.run("compact", {"source": "compact", "transcript_path": str(path)})
            self.assertIn("used before compaction", out)

        for raw, argv, expect_out in (
            (json.dumps({"prompt": "Prepare BAS"}).encode("utf-8"), ["critical_rules.py", "prompt"], True),
            (json.dumps({"prompt": "Hello"}).encode("utf-8"), ["critical_rules.py", "prompt"], False),
            (b"not json", ["critical_rules.py", "prompt"], False),
        ):
            stdin = mock.Mock(buffer=io.BytesIO(raw))
            stdout = io.StringIO()
            with mock.patch.object(sys, "stdin", stdin), mock.patch.object(sys, "stdout", stdout):
                self.assertEqual(module.main(argv), 0)
            self.assertEqual(bool(stdout.getvalue()), expect_out)


if __name__ == "__main__":
    unittest.main()
