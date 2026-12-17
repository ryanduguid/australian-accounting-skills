# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Every skill keeps its client-output and human-action boundaries."""

from __future__ import annotations

import re
import unittest
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parents[1]
# The not-advice sentence has to travel with a single copied skill folder, so a
# link back to the repository root does not count as one.
INLINE_NOT_ADVICE = re.compile(r"not (?:tax|legal)[^.\n]*advice", re.IGNORECASE)
# Ignore coverage is not a safeguard for client output. The entry is a
# convention the next commit can waive, and it does nothing about the copy
# already sitting in the working tree. These are the shapes that offer it as
# one, as distinct from the many legitimate "do not change `.gitignore`" lines.
IGNORE_AS_SAFEGUARD = re.compile(
    r"`?\.gitignore`?\s+(?:blocks|covers|excludes|catches)"
    r"|(?:already )?(?:excluded from|ignored by) version control"
    r"|confirm[^.\n]*(?:is|are) ignored",
    re.IGNORECASE,
)
CHECKOUT_ADJACENT = "beside a checkout"
OUTSIDE_EVERY_CHECKOUT = "outside every version-control checkout"
# "Keep it out of version control" is the shorthand an ignore entry appears to
# satisfy, so it reopens the hole the phrase above closes. Every skill states
# the location policy twice, once in its steps and once in the Client data
# boundary, and the boundary is the copy that travels when the folder is
# installed on its own.
# Every inflection, because the passive "output kept out of version control" is
# the form the consolidation record itself uses for the wording this replaces,
# and a boundary rewritten that way would otherwise pass.
OUT_OF_VERSION_CONTROL = re.compile(
    r"\bkeep(?:s|ing)?\b[^.\n]*\bout of version control\b"
    r"|\bkept\b[^.\n]*\bout of version control\b",
    re.IGNORECASE,
)


class SafetyControlTests(unittest.TestCase):
    def test_every_skill_keeps_output_and_human_action_boundary(self) -> None:
        skill_files = sorted((REPOSITORY / ".claude" / "skills").glob("*/SKILL.md"))
        for path in skill_files:
            with self.subTest(skill=path.parent.name):
                text = path.read_text(encoding="utf-8")
                lower = text.lower()
                self.assertTrue(
                    "do not change `.gitignore`" in lower
                    or "do not edit `.gitignore`" in lower
                )
                self.assertIn("authorised human", text)
                self.assertTrue(
                    "assurance" in lower
                    or "legal, tax and accounting judgement belongs to the authorised reviewer"
                    in lower
                )
                self.assertTrue(
                    INLINE_NOT_ADVICE.search(text) is not None
                    or "## Portable safety boundary" in text,
                    "the not-advice boundary must survive copying this folder out "
                    "of the repository, so a DISCLAIMER.md link alone is not enough",
                )

    def _all_instructions(self) -> list[Path]:
        return sorted(
            (REPOSITORY / ".claude" / "skills").glob("*/SKILL.md")
        ) + [REPOSITORY / ".claude" / "rules" / "accounting-safety.md"]

    def test_no_instruction_offers_ignore_coverage_as_the_output_safeguard(self) -> None:
        for path in self._all_instructions():
            with self.subTest(instructions=path.parent.name):
                match = IGNORE_AS_SAFEGUARD.search(path.read_text(encoding="utf-8"))
                if match is not None:
                    self.fail(
                        f"{path.relative_to(REPOSITORY)} offers ignore coverage as "
                        f"the safeguard for client output ({match.group(0)!r}). An "
                        "ignore entry is a convention the next commit can waive, "
                        "and it does nothing about the copy already sitting in the "
                        "working tree, so require a path outside every "
                        "version-control checkout instead."
                    )

    def test_no_instruction_keeps_client_output_merely_out_of_version_control(
        self,
    ) -> None:
        for path in self._all_instructions():
            with self.subTest(instructions=path.parent.name):
                match = OUT_OF_VERSION_CONTROL.search(
                    " ".join(path.read_text(encoding="utf-8").split())
                )
                if match is not None:
                    self.fail(
                        f"{path.relative_to(REPOSITORY)} asks only that client "
                        f"output be kept out of version control ({match.group(0)!r}). "
                        "An ignored path inside a checkout reads as satisfying "
                        "that, and Monthly Close Controls refuses such a path "
                        "outright, so require one outside every version-control "
                        "checkout instead."
                    )

    def test_a_path_beside_a_checkout_must_be_outside_every_checkout(self) -> None:
        # The shared rule carries the same phrase and is where the requirement
        # is defined, so scanning only the skills would let the canonical text
        # lose it whilst every copy still passed. Both phrases are matched on
        # whitespace-collapsed text, because the rule wraps the requirement
        # across 2 lines and a line break must not hide a sentence that is
        # there.
        unwrapped = {
            path: " ".join(path.read_text(encoding="utf-8").split())
            for path in self._all_instructions()
        }
        candidates = [
            path for path, text in unwrapped.items() if CHECKOUT_ADJACENT in text
        ]
        self.assertTrue(
            candidates,
            "no instruction discusses a client-output path beside a checkout",
        )
        for path in candidates:
            with self.subTest(instructions=path.parent.name):
                self.assertIn(OUTSIDE_EVERY_CHECKOUT, unwrapped[path])

    def test_shared_rule_keeps_consequential_actions_human_only(self) -> None:
        text = (
            REPOSITORY / ".claude" / "rules" / "accounting-safety.md"
        ).read_text(encoding="utf-8")
        for boundary in (
            "Do not lodge",
            "make declarations",
            "communicate with a regulator or client",
            "execute a payment",
            "post a journal",
            "lock financial records",
            "authorised human action",
        ):
            with self.subTest(boundary=boundary):
                self.assertIn(boundary, text)

    def test_xero_tracking_totals_and_super_dates_are_controls(self) -> None:
        guide = REPOSITORY / ".claude" / "skills" / "xero-exports" / "SKILL.md"
        text = " ".join(guide.read_text(encoding="utf-8").split())
        self.assertIn("Check each amount row against the sum of its options", text)
        self.assertIn("Never count `Total` as an option", text)
        self.assertIn("Separate opening balances from pay runs", text)
        self.assertIn("Match super by employee, fund, period, contribution type and amount", text)
        self.assertIn("Flag unmatched rows and ambiguous matches for review", text)
        self.assertIn("Never fill a blank `Paid Date` from `Super Payment Date`", text)
        self.assertIn("Record remittance as unverified until supported by the payment history", text)
        self.assertIn("Verify fund receipt separately", text)

    def test_export_manifest_and_cash_roll_forward_cannot_silently_regress(self) -> None:
        exports = (
            REPOSITORY / ".claude" / "skills" / "xero-exports" / "SKILL.md"
        ).read_text(encoding="utf-8")
        self.assertIn("## Export manifest", exports)
        self.assertIn("generated timestamp", exports)
        self.assertIn("tracking/entity filters", exports)

        cashflow = (
            REPOSITORY
            / ".claude"
            / "skills"
            / "cashflow-forecast-13week"
            / "SKILL.md"
        ).read_text(encoding="utf-8")
        self.assertIn("closing cash = opening cash + receipts − payments", cashflow)
        self.assertIn("next week's opening cash must equal the prior closing cash", cashflow)

    def test_liability_roll_forwards_and_post_journal_gate_cannot_regress(self) -> None:
        fbt = (
            REPOSITORY / ".claude" / "skills" / "fbt-annual-workflow" / "SKILL.md"
        ).read_text(encoding="utf-8")
        self.assertIn(
            "opening payable + calculated liability and supported adjustments",
            fbt,
        )
        self.assertIn("tax-account evidence", fbt)

        stp = (
            REPOSITORY / ".claude" / "skills" / "stp-finalisation" / "SKILL.md"
        ).read_text(encoding="utf-8")
        self.assertIn("opening PAYG/SG payable + current-year payroll liability", stp)
        self.assertIn("Do not compare annual PAYG withheld or SG expense", stp)

        close = (
            REPOSITORY / ".claude" / "skills" / "month-end-close" / "SKILL.md"
        ).read_text(encoding="utf-8")
        self.assertIn("Source manifest: report/version", close)
        self.assertIn("re-export affected trial balances", close)
        self.assertIn("period-lock action is recorded as pending or complete", close)

    def test_rental_repayment_uses_prior_maximum_before_apportioning(self) -> None:
        rental = (
            REPOSITORY / ".claude" / "skills" / "au-rental-property" / "SKILL.md"
        ).read_text(encoding="utf-8")
        self.assertIn(
            "reduce the original expenditure by the earlier years' maximum deductions before apportionment",
            rental,
        )

    def test_close_control_step_reports_exit_2_and_quotes_exceptions(self) -> None:
        close = (
            REPOSITORY / ".claude" / "skills" / "month-end-close" / "SKILL.md"
        ).read_text(encoding="utf-8")
        for contract in (
            "Run it when `close-control --version` shows it is installed",
            "Do not convert another export into that format by hand.",
            "do not describe what it would have found",
            "Rust 1.99 or newer",
            "- Any other code: the run failed. Quote its output and record the step as not run.",
            "Carry each control the summary's `Controls not run` line names as an open item",
            "no release is published, so it is built from source with "
            "`cargo install --locked --path .` in `packages/monthly-close-control-plane`",
            "- `0`: every control that ran passed. This is not close approval.",
            "- `2`: use the status on the first output line.",
            "then stop the close and return it to the preparer",
            "by its control and any account code, adding only an owner and status",
            "Keep source-period context for close-control exceptions at pack level",
            "On any other exit, quote no pack file",
            "in the blocks or after them",
            "- `1`: the run failed",
            "the whole of `exceptions.csv` that run wrote, header row included, byte for byte",
            "Never restate, reword, round, reorder, merge, translate or summarise an exception",
            "exit `2` does not become a pass",
        ):
            with self.subTest(contract=contract):
                self.assertIn(contract, close)
        cases = REPOSITORY / "validation" / "cases"
        exit_2 = (cases / "month-end-close-control-exit-2.md").read_text(encoding="utf-8")
        self.assertIn("If the first output line instead reports `BLOCKED`", exit_2)
        for card in ("month-end-close-control-exit-2", "month-end-close-control-not-installed"):
            with self.subTest(card=card):
                self.assertIn("  - month-end-close\n", (cases / f"{card}.md").read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
