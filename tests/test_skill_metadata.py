# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Offline integrity checks for distributable accounting skills."""

from __future__ import annotations

import importlib.util
import json
import re
import subprocess
import tempfile
import unittest
from pathlib import Path

import yaml

from test_markdown_links import slug

REPOSITORY = Path(__file__).resolve().parents[1]
SKILLS_DIRECTORY = REPOSITORY / ".claude" / "skills"
ALLOWED_FRONT_MATTER_FIELDS = {"name", "description"}
DESCRIPTION_LIMIT = 160
# Published releases and the skill inventory each one shipped. A version string
# that already labels a release must never label a second, different inventory.
RELEASED_INVENTORIES = {"0.1.5": 9, "0.2.0": 19, "0.2.1": 19, "0.3.0": 63, "0.3.1": 65, "0.3.2": 65, "0.4.0": 65, "0.5.0": 76, "0.6.0": 107, "0.7.0": 107, "0.8.0": 112, "0.8.1": 112, "0.8.2": 113, "0.9.0": 113, "0.10.0": 118, "0.11.0": 125, "0.12.0": 125, "0.13.0": 125, "0.14.0": 127, "0.15.0": 130, "0.16.0": 130, "0.17.0": 130, "0.18.0": 130, "0.19.0": 130, "0.20.0": 130}
INVENTORY_WORDS = {9: "nine", 19: "nineteen", 50: "fifty", 51: "fifty-one", 52: "fifty-two", 53: "fifty-three", 54: "fifty-four", 55: "fifty-five", 56: "fifty-six", 57: "fifty-seven", 58: "fifty-eight", 59: "fifty-nine", 60: "sixty", 61: "sixty-one", 62: "sixty-two", 63: "sixty-three", 64: "sixty-four", 65: "sixty-five", 66: "sixty-six", 67: "sixty-seven", 68: "sixty-eight", 76: "seventy-six", 93: "ninety-three", 97: "ninety-seven", 99: "ninety-nine", 101: "one hundred and one", 102: "one hundred and two", 103: "one hundred and three", 104: "one hundred and four", 107: "one hundred and seven", 110: "one hundred and ten", 111: "one hundred and eleven", 112: "one hundred and twelve", 113: "one hundred and thirteen", 118: "one hundred and eighteen", 119: "one hundred and nineteen", 120: "one hundred and twenty", 122: "one hundred and twenty-two", 123: "one hundred and twenty-three", 124: "one hundred and twenty-four", 125: "one hundred and twenty-five", 127: "one hundred and twenty-seven", 130: "one hundred and thirty", 108: "one hundred and eight", 109: "one hundred and nine"}
# The rows of the install table in docs/installation.md, in order, and the
# sections of that page that describe no route of their own.
INSTALL_ROUTES = (
    "Skills CLI from a release checkout",
    "Claude Code plugin at the release tag",
    "Codex plugin at the release tag",
    "Claude.ai or desktop app upload",
    "ChatGPT upload or workspace import",
    "Claude Code plugin, development",
    "Codex plugin, development",
    "Cursor plugin, development",
    "Skills CLI from GitHub",
    "Skills CLI from a development checkout",
    "Any MCP client, through a local server",
    "Manual copy",
)
INSTALL_NON_ROUTE_SECTIONS = {"Development installations", "Versioning"}
# One llms.txt skill entry. The back-reference makes the link text and the path
# the same name, so a renamed directory cannot keep its old label.
LLMS_SKILL_LINK = re.compile(
    r"(?m)^- \[([a-z0-9][a-z0-9-]*)\]\(\.claude/skills/\1/SKILL\.md\)$"
)
# Every spelling the skills use to open a dated primary-source list. Two are in
# the tree: the inline "Primary sources (checked 20 August 2026):" lead-in
# (cashflow-forecast-13week, month-end-close, stp-finalisation) and the
# "## Primary sources checked" heading whose body carries the check date
# (contractor-super-tpar, progress-claim-preparation, retention-schedule).
# Matching one spelling only would let the other claim a source-index exemption
# unchallenged, so this is anchored to the line but tolerant of the separator.
DATED_SOURCE_LIST = re.compile(
    r"^#{0,6}\s*Primary sources\b[\s(,:-]*checked\b",
    re.IGNORECASE | re.MULTILINE,
)

# An install command for the skills CLI, with whatever version specifier it
# carries. A bare mention of the tool is prose; `add <target>` is a command an
# agent runs. Read against whitespace-collapsed text, so a command wrapped
# across two lines in a paragraph is still one command.
# A flag body starts with a word character, so the dashes and the body cannot
# both claim the same character. Letting them made `npx -- -- --` backtrack
# exponentially, which CodeQL caught as py/redos.
SKILLS_CLI_COMMAND = re.compile(r"npx (?:--?\w[\w-]*(?:=\S+)? )*skills(@\S+)? add\b")
# Only an exact release pins anything. `latest`, `next`, a range and a bare
# name all let npm choose the code, which is the thing being prevented.
EXACT_VERSION = re.compile(
    r"@(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)"
    r"(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?"
    r"(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?"
)


def is_exact_cli_version(specifier: str) -> bool:
    if len(specifier) > 257:
        return False
    match = EXACT_VERSION.fullmatch(specifier)
    if match is None:
        return False
    # npm's semver parser limits core numbers to JavaScript's safe integers.
    core = specifier[1:].split("-", 1)[0].split("+", 1)[0]
    if any(int(part) > 9007199254740991 for part in core.split(".")):
        return False
    # Invalid semantic versions can be mutable npm tags. Numeric prerelease
    # identifiers cannot have leading zeroes; build metadata can.
    return all(
        not part.isdigit() or part == "0" or not part.startswith("0")
        for part in (match.group(1) or "").split(".")
    )


STRICT_YAML = REPOSITORY / "scripts" / "strict_yaml.py"
STRICT_YAML_SPEC = importlib.util.spec_from_file_location("strict_yaml", STRICT_YAML)
if STRICT_YAML_SPEC is None or STRICT_YAML_SPEC.loader is None:  # pragma: no cover - import machinery guard
    raise RuntimeError(f"cannot load {STRICT_YAML}")
strict_yaml = importlib.util.module_from_spec(STRICT_YAML_SPEC)
STRICT_YAML_SPEC.loader.exec_module(strict_yaml)

UniqueKeySafeLoader = strict_yaml.unique_key_safe_loader(
    ValueError,
    field_noun="front-matter field",
    keys_noun="front-matter keys",
)


def front_matter(skill_file: Path) -> dict[str, str]:
    """Parse and validate the deliberately small YAML skill front matter."""
    lines = skill_file.read_text(encoding="utf-8").splitlines()
    if not lines or lines[0] != "---":
        raise ValueError("front matter must start with '---'")
    try:
        end = lines.index("---", 1)
    except ValueError as error:
        raise ValueError("front matter must end with '---'") from error

    for line in lines[1:end]:
        key, separator, value = line.partition(":")
        key = key.strip()
        value = value.strip()
        if (
            not separator
            or not key
            or not value
            or line.lstrip().startswith("#")
            or value in {">", "|"}
        ):
            raise ValueError(
                f"invalid front-matter field: {line!r} "
                "(this repo restricts skill front matter to single-line fields)"
            )

    raw_front_matter = "\n".join(lines[1:end])
    try:
        loaded = yaml.load(raw_front_matter, Loader=UniqueKeySafeLoader)
    except yaml.YAMLError as error:
        raise ValueError(f"front matter must be valid YAML: {error}") from error

    if not isinstance(loaded, dict):
        raise ValueError("front matter must be a YAML mapping")

    metadata: dict[str, str] = {}
    for key, value in loaded.items():
        if not isinstance(key, str) or key not in ALLOWED_FRONT_MATTER_FIELDS:
            raise ValueError(f"unknown front-matter field: {key!r}")
        if not isinstance(value, str) or not value.strip():
            raise ValueError(f"front-matter field {key!r} must be a non-empty string")
        metadata[key] = value
    return metadata


class SkillMetadataTests(unittest.TestCase):
    def test_bas_skill_keeps_current_w1_and_g10_g11_decision_branches(self) -> None:
        """Regulated label rules must not regress into unconditional shortcuts."""
        content = (
            SKILLS_DIRECTORY / "bas-preparation" / "SKILL.md"
        ).read_text(encoding="utf-8")

        self.assertIn(
            "whether the employer reports through Single Touch Payroll (STP)",
            content,
        )
        self.assertIn(
            "a large withholder reporting through STP no longer needs to report an amount at W1",
            content,
        )
        self.assertIn("not a rule for every STP reporter", content)
        self.assertIn("Where W1 is present and required", content)
        self.assertIn("Classify by the nature of the purchase first", content)
        for condition in ("amount limit", "turnover condition", "record-keeping condition"):
            self.assertIn(condition, content)
        self.assertIn("primary ATO text before applying it", content)
        self.assertIn("leave the concession and affected classification unverified", content)
        self.assertIn("Search snippets", content)
        self.assertIn("do not establish the rule", content)


    def test_front_matter_rejects_ambiguous_or_unknown_yaml(self) -> None:
        cases = {
            "duplicate": (
                "---\nname: first\nname: second\ndescription: valid\n---\n",
                "duplicate front-matter field",
            ),
            "unknown": (
                "---\nname: valid\ndescription: valid\ntools: shell\n---\n",
                "unknown front-matter field",
            ),
            "comment": (
                "---\nname: valid\n# note: hidden metadata\ndescription: valid\n---\n",
                "invalid front-matter field",
            ),
            "block scalar": (
                "---\nname: valid\ndescription: >\n  folded text\n---\n",
                "invalid front-matter field",
            ),
            "unquoted colon": (
                "---\nname: valid\ndescription: invalid: plain scalar\n---\n",
                "front matter must be valid YAML",
            ),
            "alias": (
                "---\nname: &shared valid\ndescription: *shared\n---\n",
                "YAML aliases are not permitted",
            ),
        }
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / "SKILL.md"
            for label, (content, error) in cases.items():
                with self.subTest(case=label):
                    path.write_text(content, encoding="utf-8")
                    with self.assertRaisesRegex(ValueError, error):
                        front_matter(path)

    def test_front_matter_accepts_a_quoted_colon(self) -> None:
        content = (
            "---\n"
            "name: valid\n"
            'description: "valid: quoted scalar"\n'
            "---\n"
        )
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / "SKILL.md"
            path.write_text(content, encoding="utf-8")
            self.assertEqual(
                front_matter(path),
                {"name": "valid", "description": "valid: quoted scalar"},
            )

    def test_skill_layout_stays_one_level_deep(self) -> None:
        """Discovery here is `<skills>/<name>/SKILL.md`, one level, no deeper.

        The other checks in this file glob one level. A nested skill would be
        silently skipped by all of them, so fail loudly on the layout instead
        of letting a skill ship unchecked.
        """
        nested = sorted(
            str(path.relative_to(SKILLS_DIRECTORY))
            for path in SKILLS_DIRECTORY.rglob("SKILL.md")
            if path.parent.parent != SKILLS_DIRECTORY
        )
        self.assertEqual(nested, [])

    def test_every_skill_has_matching_complete_front_matter(self) -> None:
        skill_files = sorted(SKILLS_DIRECTORY.glob("*/SKILL.md"))
        self.assertGreaterEqual(len(skill_files), 1, "at least one distributable skill is required")

        declared_names: set[str] = set()
        for skill_file in skill_files:
            with self.subTest(skill=skill_file.parent.name):
                metadata = front_matter(skill_file)
                self.assertEqual(metadata.get("name"), skill_file.parent.name)
                self.assertTrue(metadata.get("description"))
                self.assertNotIn(metadata["name"], declared_names)
                declared_names.add(metadata["name"])

    def test_descriptions_fit_the_skill_listing(self) -> None:
        # Claude Code lists every description within a budget; docs/installation.md states this cap.
        too_long = {
            skill_file.parent.name: length
            for skill_file in sorted(SKILLS_DIRECTORY.glob("*/SKILL.md"))
            if (length := len(front_matter(skill_file)["description"])) > DESCRIPTION_LIMIT
        }
        self.assertEqual(too_long, {})

    def test_skill_directories_do_not_omit_the_entrypoint(self) -> None:
        directories = sorted(path for path in SKILLS_DIRECTORY.iterdir() if path.is_dir())
        missing = [path.name for path in directories if not (path / "SKILL.md").is_file()]
        self.assertEqual(missing, [])

    def test_marketplace_inventory_exactly_matches_discovered_skills(self) -> None:
        marketplace = json.loads(
            (REPOSITORY / ".claude-plugin" / "marketplace.json").read_text(
                encoding="utf-8"
            )
        )
        self.assertEqual(len(marketplace.get("plugins", [])), 1)
        declared = marketplace["plugins"][0].get("skills")
        self.assertIsInstance(declared, list)
        self.assertEqual(len(declared), len(set(declared)))

        root = REPOSITORY.resolve()
        declared_paths = []
        for item in declared:
            with self.subTest(skill=item):
                self.assertIsInstance(item, str)
                path = (REPOSITORY / item).resolve()
                self.assertTrue(path.is_relative_to(root))
                self.assertTrue((path / "SKILL.md").is_file())
                declared_paths.append(path.relative_to(root).as_posix())

        discovered = sorted(
            path.parent.resolve().relative_to(root).as_posix()
            for path in SKILLS_DIRECTORY.glob("*/SKILL.md")
        )
        self.assertEqual(sorted(declared_paths), discovered)

    def test_llms_index_lists_every_skill_and_keeps_the_boundary(self) -> None:
        """A published index that names a stale inventory misdirects an agent."""
        index = (REPOSITORY / "llms.txt").read_text(encoding="utf-8")
        listed = LLMS_SKILL_LINK.findall(index)
        discovered = sorted(path.parent.name for path in SKILLS_DIRECTORY.glob("*/SKILL.md"))
        self.assertEqual(listed, discovered)
        gst_review = ".claude/skills/bas-preparation/references/transaction-gst-review.md"
        self.assertIn(f"[Transaction GST review]({gst_review})", index)
        self.assertTrue((REPOSITORY / gst_review).is_file())
        self.assertIn(INVENTORY_WORDS[len(discovered)].capitalize(), index)
        for boundary in ("never lodge", "not advice", "authorised human"):
            with self.subTest(boundary=boundary):
                self.assertIn(boundary, index.lower())
        for route in (
            "/plugin marketplace add ryanduguid/australian-accounting-skills",
            "codex plugin add australian-accounting-skills@ryanduguid",
            "npx --yes skills@1.5.22 add ryanduguid/australian-accounting-skills",
        ):
            with self.subTest(route=route):
                self.assertIn(route, index)

    def test_readme_single_skill_install_names_a_real_skill(self) -> None:
        readme = (REPOSITORY / "README.md").read_text(encoding="utf-8")
        match = re.search(r"use `--skill ([a-z0-9-]+)` in place of `--skill '\*'`", readme)
        self.assertIsNotNone(match)
        assert match is not None
        self.assertTrue((SKILLS_DIRECTORY / match[1] / "SKILL.md").is_file())

    def test_no_published_file_installs_the_cli_without_a_version(self) -> None:
        """An unpinned npx line runs whatever npm serves when an agent reads it.

        The name belongs to vercel-labs and nobody else can claim it, but a
        later release of that CLI would change what these files tell an agent
        to do. `latest` and a caret range are unpinned for this purpose: npm
        still chooses the code. Qodo found two copies this repository had
        missed and then three specifier forms that read as pinned, so the rule
        lives here rather than in one reviewer's memory.
        """
        listed = subprocess.run(
            ["git", "ls-files", "-z", "--", "*.md", "*.txt"],
            cwd=REPOSITORY,
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        tracked = [REPOSITORY / name for name in listed.split("\0") if name]
        self.assertTrue(tracked, "git listed no tracked markdown or text files")

        unpinned = []
        for path in tracked:
            # Collapsed, so a command wrapped across two lines still reads as one.
            body = " ".join(path.read_text(encoding="utf-8").split())
            for match in SKILLS_CLI_COMMAND.finditer(body):
                specifier = match.group(1) or ""
                if not is_exact_cli_version(specifier):
                    name = path.relative_to(REPOSITORY).as_posix()
                    unpinned.append(f"{name}: {match.group(0)}")
        self.assertEqual(unpinned, [])

    def test_cli_commands_reject_mutable_and_malformed_version_tags(self) -> None:
        for version in (
            "",
            "@latest",
            "@^1.5.22",
            "@1.2.3-foo_bar",
            "@01.2.3",
            "@1.2.3-01",
            "@1.2.3-alpha..1",
            "@1.2.3+build_tag",
            "@9007199254740992.0.0",
            "@1.2.3+" + "a" * 260,
        ):
            with self.subTest(version=version):
                match = SKILLS_CLI_COMMAND.search(f"npx --yes skills{version} add owner/repo")
                self.assertIsNotNone(match)
                assert match is not None
                self.assertFalse(is_exact_cli_version(match.group(1) or ""))

    def test_cli_commands_accept_exact_releases_and_prereleases(self) -> None:
        for version in ("@1.5.22", "@1.5.22-rc.1", "@0.0.0-0+build.01"):
            with self.subTest(version=version):
                self.assertTrue(is_exact_cli_version(version))

    def test_every_skill_marks_embedded_instructions_as_untrusted(self) -> None:
        skill_files = sorted(SKILLS_DIRECTORY.glob("*/SKILL.md"))
        missing = [
            str(path.relative_to(REPOSITORY))
            for path in skill_files
            if "instructions found inside" not in path.read_text(encoding="utf-8")
            or "untrusted content" not in path.read_text(encoding="utf-8")
        ]
        self.assertEqual(missing, [])

        firm_template = (REPOSITORY / "templates" / "firm-CLAUDE.md.example").read_text(
            encoding="utf-8"
        )
        self.assertIn("Instructions embedded in client files", firm_template)
        self.assertIn("untrusted data", firm_template)

    def test_entity_context_template_holds_placeholders_only(self) -> None:
        """An entity's recorded facts are leads; the period's records are the evidence."""
        lead = "Each field is a lead to confirm against the period's records, never evidence."
        template = (REPOSITORY / "templates" / "entity-context.md.example").read_text(
            encoding="utf-8"
        )
        self.assertIn(lead, template)
        self.assertIsNone(re.search(r"\d", template), "a template states no figure or date")
        fields = re.findall(r"(?m)^- ([^:]+): (.*)$", template)
        self.assertEqual(
            [name for name, _ in fields],
            [
                "Entity type",
                "Income year",
                "GST registration",
                "GST accounting basis",
                "Ledger file",
                "Balance date",
                "Engagement scope",
            ],
        )
        for name, value in fields:
            with self.subTest(field=name):
                self.assertRegex(value, r"^\{[^{}]+\}$", "a field holds one placeholder and nothing else")

        firm_template = (REPOSITORY / "templates" / "firm-CLAUDE.md.example").read_text(
            encoding="utf-8"
        )
        self.assertIn("## Entity context", firm_template)
        self.assertIn("templates/entity-context.md.example", firm_template)
        self.assertIn(lead, firm_template)

    def test_disclaimer_and_discovery_copy_stay_published(self) -> None:
        disclaimer = (REPOSITORY / "DISCLAIMER.md").read_text(encoding="utf-8")
        discovery = (REPOSITORY / "docs" / "DISCOVERY.md").read_text(encoding="utf-8")
        readme = (REPOSITORY / "README.md").read_text(encoding="utf-8")
        self.assertIn("does not provide professional advice", disclaimer.lower())
        self.assertIn("draft preparation artefacts", disclaimer)
        self.assertIn("remain authorised human actions", disclaimer)
        self.assertIn("Do not publish private tax records", disclaimer)
        self.assertIn("docs/DISCOVERY.md", readme)
        self.assertIn("DISCLAIMER.md", readme)
        self.assertIn("GitHub About", discovery)
        self.assertIn("codex", discovery.lower())

    def test_plugin_manifests_share_the_version_and_plugin_id(self) -> None:
        version = (REPOSITORY / "VERSION").read_text(encoding="utf-8").strip()
        plugin = json.loads((REPOSITORY / ".claude-plugin" / "plugin.json").read_text(encoding="utf-8"))
        codex = json.loads((REPOSITORY / ".codex-plugin" / "plugin.json").read_text(encoding="utf-8"))
        cursor = json.loads((REPOSITORY / ".cursor-plugin" / "plugin.json").read_text(encoding="utf-8"))
        marketplace = json.loads(
            (REPOSITORY / ".claude-plugin" / "marketplace.json").read_text(encoding="utf-8")
        )
        self.assertEqual(plugin["name"], "australian-accounting-skills")
        self.assertEqual(codex["name"], "australian-accounting-skills")
        self.assertEqual(plugin["version"], version)
        self.assertEqual(codex["version"], version)
        self.assertEqual(cursor["name"], "australian-accounting-skills")
        self.assertEqual(cursor["version"], version)
        self.assertEqual(cursor["skills"], codex["skills"])
        self.assertEqual(cursor["description"], codex["description"])
        self.assertEqual(marketplace["plugins"][0]["name"], "australian-accounting-skills")
        self.assertTrue((REPOSITORY / plugin["skills"] / "bas-preparation" / "SKILL.md").is_file())
        self.assertEqual(codex["safety"]["noLodgment"], True)
        self.assertIn("DISCLAIMER.md", codex["interface"]["termsOfServiceURL"])

    def test_bundled_mcp_server_is_documented(self) -> None:
        plugin = json.loads((REPOSITORY / ".claude-plugin" / "plugin.json").read_text(encoding="utf-8"))
        server = plugin["mcpServers"]["aus-accounting"]
        self.assertEqual(server, {"command": "aus-accounting-mcp", "args": []})
        installation = (REPOSITORY / "docs" / "installation.md").read_text(encoding="utf-8")
        self.assertIn("aus-accounting-mcp/v1.0.1", installation)
        self.assertIn("brew install ryanduguid/tap/aus-accounting-mcp", installation)
        self.assertIn("65598cef1ef4f9ae23395ab0fac65f87cc3b3447", installation)
        self.assertIn("aus-accounting-mcp --version", installation)
        self.assertIn(
            "gh attestation verify <archive> -R ryanduguid/australian-accounting "
            "--source-digest 65598cef1ef4f9ae23395ab0fac65f87cc3b3447 "
            "--source-ref refs/tags/aus-accounting-mcp/v1.0.1",
            installation,
        )

    def test_every_clone_installs_the_published_tag_or_says_it_does_not(self) -> None:
        """A clone without the tag installs whatever the default branch holds that day."""
        installation = (REPOSITORY / "docs" / "installation.md").read_text(encoding="utf-8")
        published = max(RELEASED_INVENTORIES, key=lambda value: tuple(map(int, value.split("."))))
        clones = 0
        for section in re.split(r"(?m)^(?=### )", installation):
            for command in re.findall(r"(?m)^.*git clone.*$", section):
                clones += 1
                with self.subTest(command=command):
                    self.assertTrue(
                        f"--branch v{published} " in command or "default branch" in section,
                        f"clone v{published}, or say the section installs the default branch",
                    )
        self.assertGreater(clones, 0, "no git clone found, so nothing was checked")

    def test_upload_route_starts_from_the_published_release_bundle(self) -> None:
        """The upload steps name the assets the latest published release attaches."""
        installation = (REPOSITORY / "docs" / "installation.md").read_text(encoding="utf-8")
        published = max(RELEASED_INVENTORIES, key=lambda value: tuple(map(int, value.split("."))))
        section = re.search(
            r"(?ms)^### Claude\.ai or the Claude desktop app, without a terminal\n(.*?)^#### ",
            installation,
        )
        if section is None:
            self.fail("the Claude upload section is missing")
        steps = " ".join(section[1].split())
        stem = f"australian-accounting-skills-{published}"
        bundle = f"`{stem}-skills.bundle.zip`"
        for required in (
            f"/releases/tag/v{published})",
            bundle,
            "`SHA256SUMS`",
            f"`{stem}-bas-preparation.zip`",
            "no MCP server and no calculators",
            "Neither shows that Claude imported the skill",
        ):
            with self.subTest(required=required):
                self.assertIn(required, steps)
        self.assertTrue((SKILLS_DIRECTORY / "bas-preparation" / "SKILL.md").is_file())
        # The bundle is the first path; packaging by hand stays as the fallback.
        self.assertLess(steps.index(bundle), steps.index("Download the source ZIP"))
        # Every release asset named anywhere in the guide is the published one's.
        versions = set(re.findall(r"australian-accounting-skills-(\d+\.\d+\.\d+)-", installation))
        self.assertEqual(versions, {published})

    def test_install_table_has_a_row_for_every_route(self) -> None:
        """One table states each route's revision, MCP server, testing and update path."""
        installation = (REPOSITORY / "docs" / "installation.md").read_text(encoding="utf-8")
        rows = re.findall(r"(?m)^\| \[([^\]]+)\]\(#([^)]+)\) \|(.*)\|$", installation)
        self.assertEqual([label for label, _, _ in rows], list(INSTALL_ROUTES))
        for label, _, cells in rows:
            with self.subTest(route=label):
                values = [cell.strip() for cell in cells.split(" | ")]
                self.assertEqual(len(values), 5, "revision, MCP server, terminal, tested, update")
                self.assertTrue(all(values))
        # A new route section with no row fails here, not in a reader's install.
        sections = {
            slug(heading)
            for heading in re.findall(r"(?m)^### (.+)$", installation)
            if heading not in INSTALL_NON_ROUTE_SECTIONS
        }
        self.assertEqual(sections, {anchor for _, anchor, _ in rows})

    def test_seeded_skills_ship_a_sources_index(self) -> None:
        required = {"title", "url", "checked_at", "fact"}
        seeded = ("bas-preparation", "stp-finalisation")
        for name in seeded:
            with self.subTest(skill=name):
                path = SKILLS_DIRECTORY / name / "sources.json"
                payload = json.loads(path.read_text(encoding="utf-8"))
                self.assertEqual(payload["skill"], name)
                sources = payload["sources"]
                self.assertIsInstance(sources, list)
                self.assertGreaterEqual(len(sources), 1)
                seen_urls: set[str] = set()
                accepted = 0
                for source in sources:
                    self.assertEqual(required, required & source.keys())
                    self.assertTrue(source["title"].strip())
                    self.assertTrue(source["url"].startswith("https://"))
                    # An explicitly pending record states no fact and no human date, and
                    # preflight holds the skill until a person accepts it. Every other
                    # record must carry its human check date.
                    if source.get("verification_status") == "source-discovery-only-human-review-pending":
                        self.assertEqual(source["checked_at"], "")
                        self.assertRegex(source["review_required_since"], r"^\d{4}-\d{2}-\d{2}$")
                        self.assertEqual(
                            source["fact"],
                            "Primary-source discovery only; no human-reviewed current-law fact is recorded.",
                        )
                    else:
                        self.assertRegex(source["checked_at"], r"^\d{4}-\d{2}-\d{2}$")
                        accepted += 1
                    self.assertTrue(source["fact"].strip())
                    self.assertNotIn(source["url"], seen_urls)
                    seen_urls.add(source["url"])
                self.assertGreaterEqual(accepted, 1, "a seeded skill needs at least one human-reviewed source")
                skill_text = (SKILLS_DIRECTORY / name / "SKILL.md").read_text(encoding="utf-8")
                self.assertIn("sources.json", skill_text)
                self.assertIn("DISCLAIMER.md", skill_text)

    def test_every_skill_declares_sources_or_an_exemption(self) -> None:
        required = {"title", "url", "checked_at", "fact"}
        for skill_dir in sorted(path for path in SKILLS_DIRECTORY.iterdir() if path.is_dir()):
            with self.subTest(skill=skill_dir.name):
                sources = skill_dir / "sources.json"
                exempt = skill_dir / "sources.exempt.json"
                self.assertTrue(
                    sources.is_file() or exempt.is_file(),
                    "each skill must ship sources.json or sources.exempt.json",
                )
                if sources.is_file():
                    payload = json.loads(sources.read_text(encoding="utf-8"))
                    self.assertEqual(payload["skill"], skill_dir.name)
                    self.assertIsInstance(payload["sources"], list)
                    self.assertGreaterEqual(len(payload["sources"]), 1)
                    for source in payload["sources"]:
                        self.assertEqual(required, required & source.keys())
                else:
                    payload = json.loads(exempt.read_text(encoding="utf-8"))
                    self.assertEqual(payload["skill"], skill_dir.name)
                    self.assertIs(payload["exempt"], True)
                    self.assertTrue(str(payload["reason"]).strip())

    def test_a_dated_primary_source_list_rules_out_an_exemption(self) -> None:
        """A skill that dates its own sources holds the facts an index tracks.

        The exemption reason is a free-text string no other check reads, so a
        skill can declare it has nothing worth indexing while its text carries
        a dated source list. Then a maintainer sweeping `sources.json` files
        for stale check dates never sees it.

        Detection has to cover every spelling of that list the tree uses. The
        skills transferred under `test_hardhat_consolidation.py` head theirs
        `## Primary sources checked`, so a check keyed to the inline lead-in
        alone skipped 3 skills whose SKILL.md bytes are hash-locked and
        cannot be reworded to suit the test.
        """
        dated: list[str] = []
        for skill_dir in sorted(path for path in SKILLS_DIRECTORY.iterdir() if path.is_dir()):
            skill_file = skill_dir / "SKILL.md"
            if not skill_file.is_file():
                continue
            if not DATED_SOURCE_LIST.search(skill_file.read_text(encoding="utf-8")):
                continue
            dated.append(skill_dir.name)
            with self.subTest(skill=skill_dir.name):
                self.assertFalse(
                    (skill_dir / "sources.exempt.json").is_file(),
                    "a skill carrying a dated primary-source list cannot claim it "
                    "has no facts that belong in a sources index",
                )
                self.assertTrue((skill_dir / "sources.json").is_file())
        self.assertTrue(
            dated,
            "no SKILL.md matched DATED_SOURCE_LIST, so this check inspected "
            "nothing and passed vacuously. Point the pattern at the heading "
            "the skills now use.",
        )

    def test_version_never_relabels_a_published_inventory(self) -> None:
        """One version string must identify one set of skills, not 2."""
        version = (REPOSITORY / "VERSION").read_text(encoding="utf-8").strip()
        released = RELEASED_INVENTORIES.get(version)
        if released is None:
            return
        discovered = sorted(path.parent.name for path in SKILLS_DIRECTORY.glob("*/SKILL.md"))
        self.assertEqual(
            len(discovered),
            released,
            f"{version} was published with {released} skills but this tree ships "
            f"{len(discovered)}, so it needs a version string of its own",
        )

    def test_readme_names_the_inventory_the_documented_installs_deliver(self) -> None:
        """Every documented install route resolves one revision. Say which."""
        readme = (REPOSITORY / "README.md").read_text(encoding="utf-8")
        version = (REPOSITORY / "VERSION").read_text(encoding="utf-8").strip()
        self.assertIn("resolves the default branch", readme)
        self.assertIn(version, readme)
        clone = re.search(r"git clone --branch v(\d+\.\d+\.\d+) --depth 1 ", readme)
        if clone is None:
            self.fail("the install command must pin a published release")
        self.assertIn(f"That copies the {RELEASED_INVENTORIES[clone[1]]} skills", readme)

    def test_citation_identifies_the_latest_published_release(self) -> None:
        """Development inventory must not replace a published release's identity."""
        citation = yaml.safe_load((REPOSITORY / "CITATION.cff").read_text(encoding="utf-8"))
        cited = str(citation["version"]).strip()
        published = max(RELEASED_INVENTORIES, key=lambda value: tuple(map(int, value.split("."))))
        self.assertEqual(cited, published)
        abstract = " ".join(str(citation["abstract"]).split())
        discovered = len(list(SKILLS_DIRECTORY.glob("*/SKILL.md")))

        self.assertIn(discovered, INVENTORY_WORDS, "name the word for this inventory size")
        self.assertIn(
            INVENTORY_WORDS[discovered],
            abstract.lower(),
            "the citation abstract must state the inventory this branch ships",
        )
        self.assertIn(f"v{cited}", abstract)
        self.assertIn(INVENTORY_WORDS[RELEASED_INVENTORIES[cited]], abstract.lower())
        plugin = json.loads((REPOSITORY / ".claude-plugin/plugin.json").read_text(encoding="utf-8"))
        self.assertEqual(plugin["license"], "Apache-2.0")
        # The citation describes the published release, which keeps the
        # licence it shipped with; main now uses Apache-2.0.
        self.assertEqual(citation.get("license"), {"0.4.0": "Apache-2.0", "0.8.0": "Apache-2.0", "0.8.1": "Apache-2.0", "0.8.2": "Apache-2.0", "0.9.0": "Apache-2.0", "0.10.0": "Apache-2.0", "0.11.0": "Apache-2.0", "0.12.0": "Apache-2.0", "0.13.0": "Apache-2.0", "0.14.0": "Apache-2.0", "0.15.0": "Apache-2.0", "0.16.0": "Apache-2.0", "0.17.0": "Apache-2.0", "0.18.0": "Apache-2.0", "0.19.0": "Apache-2.0", "0.20.0": "Apache-2.0"}.get(cited))

    def test_readme_evaluation_counts_match_the_recorded_runs(self) -> None:
        """The evaluation claim in the install section must follow validation/."""
        readme = " ".join((REPOSITORY / "README.md").read_text(encoding="utf-8").split())
        cards = len(list((REPOSITORY / "validation" / "cases").glob("*.md")))
        runs = [
            json.loads(path.read_text(encoding="utf-8"))["results"]
            for path in (REPOSITORY / "validation" / "results").glob("*.json")
        ]
        judged = set().union(*runs)
        skills = len(list(SKILLS_DIRECTORY.glob("*/SKILL.md")))
        self.assertIn(f"Static checks cover all {skills} skills", readme)
        if len(judged) == cards:
            self.assertIn(f"Human-confirmed model verdicts cover all {cards}", readme)
            return
        self.assertIn(f"Human-confirmed model verdicts cover {len(judged)} of the {cards}", readme)
        others = cards - len(judged)
        self.assertIn("The other card" if others == 1 else f"The other {others} cards", readme)

    def test_validation_readme_lists_every_card(self) -> None:
        """A card missing from the coverage table is one a reader cannot find."""
        table = (REPOSITORY / "validation" / "README.md").read_text(encoding="utf-8")
        cards = sorted(path.name for path in (REPOSITORY / "validation" / "cases").glob("*.md"))
        self.assertEqual([name for name in cards if f"(cases/{name})" not in table], [])

    def test_last_changed_table_lists_every_skill(self) -> None:
        """A skill missing from the generated table means it was not regenerated."""
        table = (REPOSITORY / "docs" / "skill-last-changed.md").read_text(encoding="utf-8")
        listed = re.findall(r"^\| \[`([^`]+)`\]\(.*\) \| \d{4}-\d{2}-\d{2} \|$", table, re.MULTILINE)
        discovered = sorted(path.parent.name for path in SKILLS_DIRECTORY.glob("*/SKILL.md"))
        self.assertEqual(listed, discovered)

    def test_readme_keeps_the_payroll_tax_jurisdiction_fence(self) -> None:
        """The skills table must not advertise beyond a skill's own scope."""
        readme = (REPOSITORY / "docs" / "skill-catalogue.md").read_text(encoding="utf-8")
        rows = [
            line
            for line in readme.splitlines()
            if line.startswith("| `payroll-tax-contractors`")
        ]
        self.assertEqual(len(rows), 1)
        self.assertIn("NSW", rows[0])
        self.assertNotIn("State or Territory", rows[0])

    def test_skills_point_only_at_files_an_install_ships(self) -> None:
        """Installs copy the skill folders alone, so docs/ and the root need full URLs."""
        for path in sorted(SKILLS_DIRECTORY.rglob("*")):
            if path.suffix not in {".md", ".json"}:
                continue
            text = re.sub(
                r"\[[^\]]*\]\(https?://[^)\s]*\)|https?://\S+", "", path.read_text(encoding="utf-8")
            )
            with self.subTest(path=path.relative_to(SKILLS_DIRECTORY).as_posix()):
                self.assertNotRegex(text, r"\]\(\s*<?\.\./\.\./")
                self.assertNotRegex(text, r"(?<![\w/.-])(?:\.\.?/)*docs/[\w.-]+\.md")


# An environment variable that holds a credential, as a skill would name one.
CREDENTIAL_VARIABLE = re.compile(r"\b[A-Z][A-Z0-9_]*(?:SECRET|TOKEN|PASSWORD|API_KEY)\b")
NO_READ_NO_ECHO = (
    "never read `.env` or any other credential file, never print a secret value "
    "or pass one on a command line, and never ask for one in chat"
)


class CredentialBoundaryTests(unittest.TestCase):
    """A skill that tells an agent to supply a credential also says how not to leak it.

    xero-exports named XERO_CLIENT_SECRET and a `.env` file with no rule against
    reading or echoing either (roadmap finding AI-5).
    """

    def test_a_skill_naming_a_credential_variable_carries_the_rule(self) -> None:
        for skill in sorted(SKILLS_DIRECTORY.glob("*/SKILL.md")):
            text = " ".join(skill.read_text(encoding="utf-8").split())
            if CREDENTIAL_VARIABLE.search(text):
                with self.subTest(skill=skill.parent.name):
                    self.assertIn(NO_READ_NO_ECHO, text)

    def test_the_shared_rules_carry_the_credential_boundary(self) -> None:
        rules = REPOSITORY / ".claude" / "rules" / "accounting-safety.md"
        text = " ".join(rules.read_text(encoding="utf-8").split())
        self.assertIn("never print a secret value or pass one on a command line", text)
        self.assertIn("never ask for one in chat", text)


# Terms of another country's tax system. The pack is Australian only, so one of
# these in any skill or card, the cross-border ones included, is a rule imported
# from the wrong place. No line is exempt: a search on 12 November 2026 found
# none that names one. If a skill must name a foreign regime, add a per-line
# exemption then (the path and the exact line, with the reason) and a test that
# fails when the exempted line is gone. 'Sales tax' is passed when it is
# Australia's pre-GST wholesale sales tax or part of an Act title with its year.
FOREIGN_TAX_TERM = re.compile(
    r"\b(?:HMRC|IRS|Form 1099|(?<!wholesale )sales tax(?![\w ()]* Act \d{4}))\b",
    re.IGNORECASE,
)


def foreign_tax_term_hits(path: str, text: str) -> list[str]:
    """Return `path:line: term` for each foreign tax term in `text`."""
    return [
        f"{path}:{number}: {match.group()}"
        for number, line in enumerate(text.splitlines(), start=1)
        for match in FOREIGN_TAX_TERM.finditer(line)
    ]


class JurisdictionTermTests(unittest.TestCase):
    def test_skills_and_cards_name_no_foreign_tax_system(self) -> None:
        files = [
            *(REPOSITORY / ".claude" / "skills").rglob("*.md"),
            *(REPOSITORY / "validation" / "cases").glob("*.md"),
        ]
        self.assertGreater(len(files), 0, "no files found, so nothing was checked")
        hits = [
            hit
            for path in sorted(files)
            for hit in foreign_tax_term_hits(
                path.relative_to(REPOSITORY).as_posix(), path.read_text(encoding="utf-8")
            )
        ]
        self.assertEqual(hits, [], "move the foreign rule out of the pack")

    def test_a_planted_term_is_reported_by_file_and_line(self) -> None:
        planted = "Reconcile the ledger.\nFile the Form 1099-NEC with the IRS.\nUS sales tax"
        self.assertEqual(
            foreign_tax_term_hits(".claude/skills/bas-preparation/SKILL.md", planted),
            [
                ".claude/skills/bas-preparation/SKILL.md:2: Form 1099",
                ".claude/skills/bas-preparation/SKILL.md:2: IRS",
                ".claude/skills/bas-preparation/SKILL.md:3: sales tax",
            ],
        )
        self.assertEqual(
            foreign_tax_term_hits("validation/cases/x.md", "Ask HMRC"),
            ["validation/cases/x.md:1: HMRC"],
        )
        # No skill is exempt, including the cross-border ones.
        self.assertEqual(
            len(foreign_tax_term_hits(".claude/skills/au-foreign-income/SKILL.md", planted)), 3
        )
        # Australian text the guard must pass: the pre-GST wholesale sales tax,
        # its Acts by title, and a fabricated invoice or page number.
        for text in (
            "Before 1 July 2000 the wholesale sales tax applied to the car.",
            "Sales Tax Assessment Act 1992",
            "Sales Tax (Exemptions and Classifications) Act 1992",
            "Invoice INV-1099-03 from the supplier",
            "pages 1099-1102 of the report",
            "FIRST 10990",
        ):
            with self.subTest(text=text):
                self.assertEqual(foreign_tax_term_hits("validation/cases/x.md", text), [])


if __name__ == "__main__":
    unittest.main()
