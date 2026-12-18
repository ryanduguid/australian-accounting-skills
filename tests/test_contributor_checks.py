# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Every contributor guide must list the checks CI actually gates on."""

from __future__ import annotations

import hashlib
import re
import subprocess
import tomllib
import unittest
from pathlib import Path

import yaml

REPOSITORY = Path(__file__).resolve().parents[1]
VERIFY_WORKFLOW = REPOSITORY / ".github" / "workflows" / "verify.yml"
SECRETS_WORKFLOW = REPOSITORY / ".github" / "workflows" / "secrets.yml"
PRE_COMMIT_CONFIG = REPOSITORY / ".pre-commit-config.yaml"
CONTRIBUTOR_GUIDES = ("AGENTS.md", "CONTRIBUTING.md")

# Which pre-commit hook covers each CI gate. A hook rarely spells its gate
# the same way: the Ruff and Pyright hooks run their own entry points, so a
# substring search would report drift that is not there and miss drift that
# is. Naming the pairs makes a new gate with no local hook fail here.
GATE_HOOKS = {
    "python -m ruff check .": "ruff-check",
    "python -m pyright": "pyright",
    "shellcheck -x scripts/*.sh": "shellcheck",
    "actionlint": "actionlint",
    "python -m unittest discover -s tests -v": "unittest",
}
# The validation pack, coverage matrix, citation and Skills CLI checks are native, so CI runs them in the
# native job, which the gate map does not read. Each hook id maps to its local
# command and the command the native job runs.
NATIVE_CHECKS = {
    "validation-pack": (
        "cargo run --locked --manifest-path tools/accounting-skills/Cargo.toml -- validate-validation",
        'accounting-skills validate-validation --root "$GITHUB_WORKSPACE"',
    ),
    "coverage-matrix": (
        "cargo run --locked --manifest-path tools/accounting-skills/Cargo.toml -- build-coverage --check",
        'accounting-skills build-coverage --root "$GITHUB_WORKSPACE" --check',
    ),
    "citations": (
        "cargo run --locked --manifest-path tools/accounting-skills/Cargo.toml -- check-citations",
        'accounting-skills check-citations --root "$GITHUB_WORKSPACE"',
    ),
    "skills-cli-discovery": (
        "cargo run --locked --manifest-path tools/accounting-skills/Cargo.toml -- verify-skills-cli",
        'accounting-skills verify-skills-cli --root "$GITHUB_WORKSPACE"',
    ),
}


GATE_JOBS = ("lint", "verify")
SETUP_STEP_PREFIXES = ("Check out", "Set up", "Install")


def ci_gate_commands() -> list[str]:
    """Return every gate command from the lint and verify jobs, skipping setup steps."""
    workflow = yaml.safe_load(VERIFY_WORKFLOW.read_text(encoding="utf-8"))
    commands: list[str] = []
    for job in GATE_JOBS:
        for step in workflow["jobs"][job]["steps"]:
            if "run" not in step:
                continue
            if str(step.get("name", "")).startswith(SETUP_STEP_PREFIXES):
                continue
            commands.append(" ".join(step["run"].split()))
    return commands


class ContributorCheckTests(unittest.TestCase):
    def test_agents_is_the_shared_guide_and_claude_imports_it(self) -> None:
        """One substantive guide prevents cross-runtime instruction drift."""
        agents = (REPOSITORY / "AGENTS.md").read_text(encoding="utf-8")
        claude = (REPOSITORY / "CLAUDE.md").read_text(encoding="utf-8")

        for section in (
            "## What this repository is",
            "## Hard boundary",
            "## Scope and data",
            "## Accuracy and professional boundaries",
            "## Where things live",
            "## Checks before opening a pull request",
            "## Maintaining skills",
            "## Writing rules",
            "## Before hand-off",
        ):
            with self.subTest(section=section):
                self.assertIn(section, agents)

        self.assertIn(claude, ("@AGENTS.md", "@AGENTS.md\n"))

    def test_gate_discovery_covers_the_lint_job_and_skips_setup(self) -> None:
        """A lint command dropped from a guide must fail here, not after hand-off."""
        gates = ci_gate_commands()
        self.assertIn("python -m pyright", gates)
        self.assertEqual(len(gates), 5)
        for gate in gates:
            with self.subTest(gate=gate):
                self.assertNotIn("pip install", gate)

    def test_every_ci_gate_appears_in_every_contributor_guide(self) -> None:
        """A gate missing from the local list fails only after hand-off."""
        gates = ci_gate_commands()
        self.assertGreaterEqual(len(gates), 1, "verify.yml must run at least one gate")

        for guide in CONTRIBUTOR_GUIDES:
            text = (REPOSITORY / guide).read_text(encoding="utf-8")
            for gate in gates:
                with self.subTest(guide=guide, gate=gate):
                    self.assertIn(
                        gate,
                        text,
                        f"{guide} omits a check .github/workflows/verify.yml gates on",
                    )


    def test_every_ci_gate_has_a_pre_commit_hook(self) -> None:
        """A gate that only runs after a push is a gate found too late.

        The local config and the workflow are two lists of the same checks, and
        nothing stops one from gaining an entry the other never hears about.
        """
        config = yaml.safe_load(PRE_COMMIT_CONFIG.read_text(encoding="utf-8"))
        hook_ids = {
            hook["id"] for repo in config["repos"] for hook in repo["hooks"]
        }

        for gate in ci_gate_commands():
            with self.subTest(gate=gate):
                hook = GATE_HOOKS.get(gate)
                self.assertIsNotNone(
                    hook,
                    f"verify.yml gates on {gate!r} with no entry in GATE_HOOKS, so nobody "
                    "has said which pre-commit hook runs it locally",
                )
                self.assertIn(
                    hook,
                    hook_ids,
                    f"{gate!r} maps to pre-commit hook {hook!r}, which is not configured",
                )

    def test_each_native_check_runs_in_ci_locally_and_in_every_guide(self) -> None:
        """The native job is outside the gate map, so this pairs its checks by hand."""
        workflow = yaml.safe_load(VERIFY_WORKFLOW.read_text(encoding="utf-8"))
        native = [
            " ".join(step["run"].split())
            for step in workflow["jobs"]["native"]["steps"]
            if "run" in step
        ]
        config = yaml.safe_load(PRE_COMMIT_CONFIG.read_text(encoding="utf-8"))
        hooks = {hook["id"]: hook for repo in config["repos"] for hook in repo["hooks"]}
        for hook, (local, ci) in NATIVE_CHECKS.items():
            with self.subTest(hook=hook):
                self.assertTrue(any(ci in command for command in native))
                self.assertEqual(hooks[hook]["entry"], local)
                for guide in CONTRIBUTOR_GUIDES:
                    self.assertIn(local, (REPOSITORY / guide).read_text(encoding="utf-8"), guide)

    def test_the_citations_hook_runs_when_a_section_list_changes(self) -> None:
        """check-citations reads the section lists, so a commit touching only one must still run it."""
        config = yaml.safe_load(PRE_COMMIT_CONFIG.read_text(encoding="utf-8"))
        hooks = {hook["id"]: hook for repo in config["repos"] for hook in repo["hooks"]}
        section_list = next((REPOSITORY / "tools" / "accounting-skills" / "section-index").glob("*.txt"))
        self.assertRegex(section_list.relative_to(REPOSITORY).as_posix(), hooks["citations"]["files"])

    def test_the_validation_pack_hook_runs_when_an_input_changes(self) -> None:
        """validate-validation reads these and its SUPPORT list, so a commit touching one must run it."""
        config = yaml.safe_load(PRE_COMMIT_CONFIG.read_text(encoding="utf-8"))
        hooks = {hook["id"]: hook for repo in config["repos"] for hook in repo["hooks"]}
        files = hooks["validation-pack"]["files"]
        source = (REPOSITORY / "tools/accounting-skills/src/validation.rs").read_text(encoding="utf-8")
        support = re.search(r"const SUPPORT: &\[&str\] = &\[(.*?)\];", source, re.S)
        assert support is not None
        inputs = [
            *re.findall(r'"([^"]+)"', support.group(1)),
            ".claude-plugin/marketplace.json",
            ".claude/skills/bas-preparation/SKILL.md",
            ".gitignore",
            "docs/skill-catalogue.md",
            "validation/README.md",
            "tools/accounting-skills/Cargo.lock",
            "tools/accounting-skills/Cargo.toml",
            "tools/accounting-skills/rust-toolchain.toml",
            "tools/accounting-skills/src/validation.rs",
            "tools/accounting-skills/src/validation_text.rs",
        ]
        self.assertIn("CLAUDE.md", inputs)
        for path in inputs:
            with self.subTest(path=path):
                self.assertTrue((REPOSITORY / path).is_file(), path)
                self.assertRegex(path, files)
        self.assertRegex("validation/.gitignore", files)
        for path in ("README.md", "docs/EVAL.md", "tools/accounting-skills/README.md"):
            with self.subTest(path=path):
                self.assertNotRegex(path, files)

    def test_every_guide_gives_the_jobs_and_floors_verify_gates_needs(self) -> None:
        """verify-gates needs these jobs, so their floors are gates a contributor must meet too."""
        workflow = yaml.safe_load(VERIFY_WORKFLOW.read_text(encoding="utf-8"))
        runs = [" ".join(step["run"].split()) for job in ("native", "coverage")
                for step in workflow["jobs"][job]["steps"] if "run" in step]
        for guide in CONTRIBUTOR_GUIDES:
            text = " ".join((REPOSITORY / guide).read_text(encoding="utf-8").split())
            for job in workflow["jobs"]["verify-gates"]["needs"]:
                with self.subTest(guide=guide, job=job):
                    self.assertIn(f"`{job}`", text)
            for floor in ("cargo llvm-cov --locked --all-targets --fail-under-lines 89",
                          "python -m coverage run --branch --source=scripts -m unittest discover -s tests",
                          "python -m coverage report --fail-under=100"):
                with self.subTest(guide=guide, floor=floor):
                    self.assertIn(floor, runs)
                    self.assertIn(floor, text)

    def test_the_gate_map_describes_gates_that_still_exist(self) -> None:
        """A mapping left behind after a gate is removed is a false assurance."""
        self.assertEqual(set(GATE_HOOKS), set(ci_gate_commands()))

    def test_secret_scanning_uses_the_repository_rules_locally_and_in_ci(self) -> None:
        """The secrets job is outside the gate map, so this pairs its scan by hand.

        betterleaks loads no repository config it is not named. A scan without
        `--config .gitleaks.toml` still passes with the default credential rules
        alone, and so passes a commit carrying a client's TFN. In CI the shared
        action names the config; a step beside it could scan without.
        """
        workflow = yaml.safe_load(SECRETS_WORKFLOW.read_text(encoding="utf-8"))
        steps = workflow["jobs"]["secrets"]["steps"]
        self.assertEqual(len(steps), 1, "the shared action is the whole secrets job")
        self.assertRegex(
            steps[0].get("uses", ""),
            r"^ryanduguid/release-policy/\.github/actions/secrets-scan@[0-9a-f]{40}$",
            "secrets.yml must run the shared secrets scan at a full commit",
        )
        self.assertNotIn("with", steps[0], "the shared secrets scan takes no inputs")
        self.assertIn(
            'path = ".github/secrets-rules.toml"',
            (REPOSITORY / ".gitleaks.toml").read_text(encoding="utf-8").splitlines(),
            ".gitleaks.toml must extend the shared rules",
        )
        self.assertTrue((REPOSITORY / ".github/secrets-rules.toml").is_file())

        config = yaml.safe_load(PRE_COMMIT_CONFIG.read_text(encoding="utf-8"))
        hooks = [
            hook
            for repo in config["repos"]
            for hook in repo["hooks"]
            if hook["id"] == "betterleaks"
        ]
        self.assertEqual(len(hooks), 1, "a second betterleaks hook could run without the rules")
        args = hooks[0].get("args", [])
        self.assertIn(
            ("--config", ".gitleaks.toml"),
            list(zip(args, args[1:])),
            "the betterleaks hook must name .gitleaks.toml",
        )
        self.assertTrue((REPOSITORY / ".gitleaks.toml").is_file())

    def test_a_key_after_allowlisted_headers_is_still_reported(self) -> None:
        """The default private-key rule takes headers 3 at a time.

        Its match can end on a real key's own header, which the fixture's
        allowlist then hides, leaving the body after it unscanned.
        private-key-body must report that body, however it is wrapped or
        escaped, and pass the headers the recorded calls hold.
        """
        config = tomllib.loads((REPOSITORY / ".gitleaks.toml").read_text(encoding="utf-8"))
        rule = next(rule for rule in config["rules"] if rule["id"] == "private-key-body")
        # Built from parts so the scan does not report this file's own text.
        dashes = "-" * 5
        header = f"{dashes}BEGIN PRIVATE KEY{dashes}"
        footer = f"{dashes}END PRIVATE KEY{dashes}"
        # A literal backslash and n, as the fixture stores the separator.
        boundary = r"\n::scan-variant-boundary::\n"
        chain = header + boundary + header + boundary + header

        def key(separator: str, width: int, *, with_footer: bool = True) -> str:
            lines = ["M" * width] * (64 // width) + ([footer] if with_footer else [])
            return chain + separator + separator.join(lines)

        # Each shape is tried without its footer too: the footer branch alone
        # reports every key that keeps one, so only the cut-off key shows
        # which header alternative it needs.
        shapes = {
            "64 columns, \\n escapes": (r"\n", 64),
            "32 columns, \\n escapes": (r"\n", 32),
            "32 columns, line feeds": ("\n", 32),
            "doubled \\\\n escapes": (r"\\n", 64),
            "\\n\\t escapes": (r"\n\t", 64),
        }
        reported = {
            f"{case}, {'with' if with_footer else 'no'} footer": key(
                *shape, with_footer=with_footer
            )
            for case, shape in shapes.items()
            for with_footer in (True, False)
        }
        reported["a footer alone"] = header + '"},' + footer
        for case, text in reported.items():
            with self.subTest(reported=case):
                self.assertTrue(re.search(rule["regex"], text))
        clean = {
            "variant boundaries": boundary.join([header] * 5),
            "call separators": '"},null,{"ok":"'.join([header] * 4) + '"}],',
            "next field": header + '","waiver":"x"',
        }
        for case, text in clean.items():
            with self.subTest(clean=case):
                self.assertIsNone(re.search(rule["regex"], text))
        self.assertTrue(
            re.fullmatch(rule["path"], "tools/accounting-skills/tests/validation_recorded.json.fixture")
        )
        # The placeholder allowlist must name no path the rule does not scan,
        # or a key after placeholder headers there would go unreported.
        placeholder_paths = [
            path
            for allowlist in config["allowlists"]
            if "private-key" in allowlist.get("targetRules", [])
            for path in allowlist["paths"]
        ]
        self.assertEqual(placeholder_paths, [rule["path"]])

    def test_skipped_paths_are_the_root_files_only(self) -> None:
        """A file named like a skipped one elsewhere in the tree is still scanned."""
        config = tomllib.loads((REPOSITORY / ".gitleaks.toml").read_text(encoding="utf-8"))
        skipped = [
            path
            for allowlist in config["allowlists"]
            if "targetRules" not in allowlist
            for path in allowlist.get("paths", [])
        ]
        for name in (".gitleaks.toml", "requirements-test.txt"):
            with self.subTest(name=name):
                self.assertTrue(any(re.search(path, name) for path in skipped))
                for nested in (f"sub/{name}", f"docs/{name}", f"x{name}"):
                    self.assertFalse(any(re.search(path, nested) for path in skipped), nested)

    def test_the_global_filters_are_the_pinned_scanners_less_2_faults(self) -> None:
        """This file's prefilter and filter replace the scanner's built-in ones.

        The built-in prefilter skips any path holding `gitleaks.toml` and the
        built-in filter discards any secret holding 'false'. The comment's
        digest binds the copy to its release's own lists, and its version and
        commit to the pins, so a changed list line or a moved pin fails here
        until the lists are re-copied and the comment updated.
        """
        upgrade = (
            "copy prefilter and filter from config/betterleaks.toml at the release the pins "
            "install, re-apply the 2 edits and update the version, commit and sha256 in "
            ".gitleaks.toml's comment, as its upgrade steps say"
        )
        text = (REPOSITORY / ".gitleaks.toml").read_text(encoding="utf-8")
        config = tomllib.loads(text)
        # String checks: Python's re rejects the scanner's mid-pattern (?i).
        self.assertIn("`(?i)^(?:true|false|null)$`", config["filter"])
        self.assertNotIn("true|false|null$`", config["filter"])
        self.assertNotIn("gitleaks", config["prefilter"])

        copied = re.search(r"in betterleaks (\S+), the release .*?\(([0-9a-f]{40})\)", text, re.S)
        assert copied, ".gitleaks.toml must name the release and commit its lists come from"
        # Undo the 2 edits to get the text the release's own file holds.
        builtin = config["prefilter"].replace("[\n", "[\n  `gitleaks\\.toml`,\n", 1)
        builtin += config["filter"].replace(
            "`(?i)^(?:true|false|null)$`", "`(?i)^true|false|null$`"
        )
        digest = hashlib.sha256(f"{copied[1]}\n{builtin}".encode()).hexdigest()
        self.assertIn(
            f"# sha256 {digest}\n", text, f"the lists are not betterleaks {copied[1]}'s: {upgrade}"
        )
        workflow = yaml.safe_load(SECRETS_WORKFLOW.read_text(encoding="utf-8"))
        action = workflow["jobs"]["secrets"]["steps"][0]["uses"]
        self.assertEqual(
            copied[2], action.rpartition("@")[2], f"secrets.yml's scanner moved: {upgrade}"
        )
        hook_revs = [
            repo["rev"]
            for repo in yaml.safe_load(PRE_COMMIT_CONFIG.read_text(encoding="utf-8"))["repos"]
            if repo["repo"] == "https://github.com/betterleaks/betterleaks"
        ]
        self.assertEqual(hook_revs, [f"v{copied[1]}"], f"the pre-commit scanner moved: {upgrade}")

    def test_tracked_markdown_contains_no_em_dashes(self) -> None:
        """Enforce AGENTS.md's writing rule across tracked Markdown files only."""

        def em_dash_lines(text: str) -> list[int]:
            return [idx for idx, line in enumerate(text.splitlines(), 1) if "\u2014" in line]

        tracked_md = subprocess.run(
            ["git", "-C", str(REPOSITORY), "ls-files", "--", "*.md"],
            capture_output=True,
            text=True,
            check=True,
        ).stdout.splitlines()
        self.assertGreater(len(tracked_md), 0)
        for rel in tracked_md:
            with self.subTest(path=rel):
                text = (REPOSITORY / rel).read_text(encoding="utf-8")
                self.assertEqual(em_dash_lines(text), [], f"em dash found in {rel}")

        # Negative control: U+2014 fails.
        self.assertEqual(em_dash_lines("Prep only \u2014 never lodge."), [1])
        # Positive controls: ASCII hyphen and en dash pass.
        self.assertEqual(em_dash_lines("FY 2025-26 and 2025\u201326 stay valid."), [])


if __name__ == "__main__":
    unittest.main()
