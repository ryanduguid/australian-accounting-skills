# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Regression and governance checks for au-inter-entity-loan-reconciliation."""

from __future__ import annotations

import json
import re
import subprocess
import tempfile
import unittest
from collections.abc import Sequence
from pathlib import Path
from typing import TypedDict
from unittest import mock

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

SHA256_HEX_RE = re.compile(r"^[0-9a-f]{64}$")

COMMON_DRIFT_CAUSES = (
    "Unrecorded counterparty entry",
    "GST 1/11th versus ex-GST mismatch",
    "Timing and cut-off across reporting dates",
    "Misallocated third-party or owner drawings or repayments",
    "Foreign-exchange and rounding differences",
    "Prior-period lock or historical edit drift",
)


class PrivacyGateResult(TypedDict):
    """Structured fail-closed result of Step 1 privacy and consent screening."""

    allowed: bool
    status: str
    blockers: list[str]


def _is_true_bool(value: object) -> bool:
    return isinstance(value, bool) and value


def _validate_tieout_output_payload(payload: object, exit_code: int) -> str | None:
    if not isinstance(payload, dict):
        return "output JSON root must be an object"
    reported_status = payload.get("status")
    expected_statuses = {"PASS"} if exit_code == 0 else {"REVIEW", "HOLD"}
    if not isinstance(reported_status, str) or reported_status not in expected_statuses:
        return f"invalid or mismatched status {reported_status!r} for exit code {exit_code}"
    sha = payload.get("evidence_sha256")
    notice = payload.get("digest_scope_notice")
    if not isinstance(sha, str) or not SHA256_HEX_RE.fullmatch(sha):
        return "evidence_sha256 must be a non-empty 64-char lowercase hex string"
    if not isinstance(notice, str) or not notice.strip():
        return "digest_scope_notice must be a non-empty string"
    ev = payload.get("evidence_payload")
    if not isinstance(ev, dict):
        return "evidence_payload must be an object"
    summary = ev.get("reconciliation_summary")
    exc_sec = ev.get("exceptions_and_limitations")
    div7a = ev.get("div7a_screening")
    if not isinstance(summary, dict) or not isinstance(exc_sec, dict) or not isinstance(div7a, dict):
        return "evidence_payload missing reconciliation_summary, exceptions_and_limitations or div7a_screening"
    exc_count = summary.get("exception_count")
    exceptions = exc_sec.get("exceptions")
    outcome = div7a.get("outcome")
    if (
        isinstance(exc_count, bool)
        or not isinstance(exc_count, int)
        or not isinstance(exceptions, list)
        or not isinstance(outcome, str)
        or not outcome.strip()
    ):
        return "malformed exception_count, exceptions list or div7a_screening.outcome"
    if exit_code == 0 and (
        len(exceptions) != 0
        or exc_count != 0
        or outcome != "no_screening_indicator_detected"
    ):
        return "exit code 0 PASS requires zero exceptions and no_screening_indicator_detected"
    return None


def evaluate_privacy_stop_gate(
    entities: list[dict[str, object]],
    required_entity_ids: Sequence[str] | set[str],
) -> PrivacyGateResult:
    """Enforce unconditional Step 1 STOP across entity scope, duplicates, strict bools and APP 6/8.1."""
    required_set = {
        eid.strip() for eid in required_entity_ids if isinstance(eid, str) and eid.strip()
    }
    if len(required_set) < 2:
        return {
            "allowed": False,
            "status": "STOP",
            "blockers": ["inter-entity reconciliation requires at least 2 distinct entity IDs"],
        }
    if not entities:
        return {
            "allowed": False,
            "status": "STOP",
            "blockers": ["empty entity list: explicit per-entity privacy clearance is required"],
        }
    blockers: list[str] = []
    seen_ids: set[str] = set()
    cleared_ids: set[str] = set()
    for entity in entities:
        raw_id = entity.get("entity_id")
        if not isinstance(raw_id, str) or not raw_id.strip():
            blockers.append("missing or empty entity_id in privacy clearance record")
            continue
        entity_id = raw_id.strip()
        if entity_id in seen_ids:
            blockers.append(f"{entity_id}: duplicate privacy clearance record")
            continue
        seen_ids.add(entity_id)
        entity_ok = True
        if not (
            _is_true_bool(entity.get("tpb_consent"))
            and _is_true_bool(entity.get("apes_confidentiality"))
        ):
            blockers.append(f"{entity_id}: missing explicit boolean confidentiality/AI consent")
            entity_ok = False
        if not _is_true_bool(entity.get("no_unredacted_tfn_or_bank")):
            blockers.append(f"{entity_id}: unredacted TFN/bank details or non-boolean redaction flag")
            entity_ok = False
        if not _is_true_bool(entity.get("app6_assessment")):
            blockers.append(f"{entity_id}: missing explicit boolean APP 6 assessment")
            entity_ok = False
        overseas = entity.get("overseas_processing")
        if not isinstance(overseas, bool):
            blockers.append(f"{entity_id}: overseas_processing must be an explicit bool")
            entity_ok = False
        elif overseas and not (
            _is_true_bool(entity.get("app8_1_reasonable_steps_and_s16c"))
            or _is_true_bool(entity.get("app8_2_exception"))
        ):
            blockers.append(f"{entity_id}: incomplete APP 8.1/s 16C or APP 8.2 overseas safeguards")
            entity_ok = False
        if entity_ok:
            cleared_ids.add(entity_id)
    missing_required = sorted(required_set - cleared_ids)
    if missing_required:
        blockers.append(
            f"missing validated privacy clearance for entity_id(s): {', '.join(missing_required)}"
        )
    if blockers:
        return {"allowed": False, "status": "STOP", "blockers": blockers}
    return {"allowed": True, "status": "PROCEED", "blockers": []}


def run_close_control_inter_entity(
    input_path: Path,
    out_json: Path,
    out_md: Path,
    binary: str = "close-control",
) -> dict[str, object]:
    """Invoke close-control inter-entity-tieout fail-closed without model arithmetic."""
    for artifact in (out_json, out_md):
        artifact.unlink(missing_ok=True)
    command = [
        binary,
        "inter-entity-tieout",
        "--input",
        str(input_path),
        "--out-json",
        str(out_json),
        "--out-md",
        str(out_md),
    ]
    try:
        completed = subprocess.run(
            command,
            capture_output=True,
            text=True,
            check=False,
        )
    except FileNotFoundError:
        return {
            "status": "UNVERIFIED",
            "reason": "UNVERIFIED: close-control inter-entity-tieout not run",
        }
    if completed.returncode not in (0, 2):
        return {
            "status": "ERROR",
            "exit_code": completed.returncode,
            "reason": completed.stderr.strip() or f"unexpected exit code {completed.returncode}",
        }
    try:
        payload = json.loads(out_json.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as exc:
        return {
            "status": "ERROR",
            "exit_code": completed.returncode,
            "reason": f"missing, invalid UTF-8 or malformed output JSON: {exc}",
        }
    err = _validate_tieout_output_payload(payload, completed.returncode)
    if err is not None:
        return {
            "status": "ERROR",
            "exit_code": completed.returncode,
            "reason": err,
        }
    return {
        "status": payload["status"],
        "exit_code": completed.returncode,
        "evidence_sha256": payload["evidence_sha256"],
        "digest_scope_notice": payload["digest_scope_notice"],
    }


def validate_delegated_tieout_contract(tieout_input: dict[str, object]) -> dict[str, object]:
    """Validate delegated close-control multi-account boundaries without doing arithmetic."""
    if tieout_input.get("currency") != "AUD":
        raise ValueError("close-control inter-entity-tieout accepts AUD only")
    entities = tieout_input.get("entities")
    if not isinstance(entities, list) or len(entities) != 2:
        raise ValueError("close-control inter-entity-tieout requires exactly 2 entities")
    summaries: list[dict[str, object]] = []
    seen_entity_ids: set[str] = set()
    for entity in entities:
        if not isinstance(entity, dict):
            raise ValueError("each entity entry must be an object")
        entity_id = entity.get("entity_id")
        tenant_id = entity.get("tenant_id")
        capacity = entity.get("trustee_capacity")
        if (
            not isinstance(entity_id, str)
            or not entity_id.strip()
            or not isinstance(tenant_id, str)
            or not tenant_id.strip()
            or not isinstance(capacity, str)
            or not capacity.strip()
        ):
            raise ValueError("entity_id, tenant_id and trustee_capacity must be non-empty strings")
        if entity_id in seen_entity_ids:
            raise ValueError(f"duplicate entity_id in tie-out pair: {entity_id}")
        seen_entity_ids.add(entity_id)
        has_single = any(
            k in entity for k in ("account_code", "opening_balance_cents", "closing_balance_cents")
        )
        has_multi = "accounts" in entity or "account_codes" in entity
        if has_single and has_multi:
            raise ValueError("cannot mix single-account and multi-account fields")
        if not has_multi:
            code = entity.get("account_code")
            is_upe = entity.get("is_upe_balance")
            if not isinstance(code, str) or not code.strip():
                raise ValueError("single-account mode requires non-empty account_code")
            if not isinstance(is_upe, bool):
                raise ValueError("is_upe_balance must be an explicit bool")
            summaries.append(
                {
                    "entity_id": entity_id,
                    "mode": "single-account",
                    "account_codes": [code],
                    "is_upe_balance": is_upe,
                }
            )
            continue
        accounts = entity.get("accounts")
        expected_codes = entity.get("account_codes")
        if not isinstance(accounts, list) or not accounts:
            raise ValueError("accounts must be a non-empty list in multi-account mode")
        if not isinstance(expected_codes, list) or not expected_codes:
            raise ValueError("account_codes must be a non-empty list in multi-account mode")
        actual_codes = [item["account_code"] for item in accounts]
        if expected_codes != actual_codes:
            raise ValueError("account_codes must match accounts list order and codes")
        for sub in accounts:
            if (
                sub["entity_id"] != entity_id
                or sub["tenant_id"] != tenant_id
                or sub["trustee_capacity"] != capacity
            ):
                raise ValueError(f"cross-boundary aggregation refused for {sub['account_code']}")
            if not isinstance(sub.get("is_upe_balance"), bool):
                raise ValueError("sub-account is_upe_balance must be an explicit bool")
        summaries.append(
            {
                "entity_id": entity_id,
                "mode": "multi-account",
                "account_codes": actual_codes,
                "upe_account_codes": [sub["account_code"] for sub in accounts if sub["is_upe_balance"]],
                "non_upe_account_codes": [
                    sub["account_code"] for sub in accounts if not sub["is_upe_balance"]
                ],
            }
        )
    return {"currency": "AUD", "entity_summaries": summaries}


def reconcile_inter_entity_with_privacy_gate(
    clearances: list[dict[str, object]],
    input_path: Path,
    out_json: Path,
    out_md: Path,
    binary: str = "close-control",
) -> dict[str, object]:
    """Read input_path from disk, enforce privacy gate and contract, then invoke close-control."""
    try:
        on_disk_payload = json.loads(input_path.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as exc:
        return {
            "status": "ERROR",
            "reason": f"unreadable, invalid UTF-8 or malformed tie-out input JSON: {exc}",
        }
    if not isinstance(on_disk_payload, dict):
        return {
            "status": "ERROR",
            "reason": "on-disk tie-out input JSON root must be an object",
        }
    raw_entities = on_disk_payload.get("entities")
    required_ids = (
        [
            e["entity_id"]
            for e in raw_entities
            if isinstance(e, dict) and isinstance(e.get("entity_id"), str)
        ]
        if isinstance(raw_entities, list)
        else []
    )
    gate = evaluate_privacy_stop_gate(clearances, required_ids)
    if not gate["allowed"]:
        return {"status": "STOP", "blockers": gate["blockers"]}
    try:
        validate_delegated_tieout_contract(on_disk_payload)
    except ValueError as exc:
        return {"status": "ERROR", "reason": f"invalid delegated tie-out contract: {exc}"}
    with tempfile.TemporaryDirectory() as tmp_dir:
        snapshot_path = Path(tmp_dir) / "validated-tieout-input.json"
        snapshot_path.write_text(
            json.dumps(on_disk_payload, sort_keys=True),
            encoding="utf-8",
        )
        return run_close_control_inter_entity(snapshot_path, out_json, out_md, binary=binary)


def _valid_output_payload(
    *,
    status: str = "PASS",
    sha256: str | None = None,
    notice: str = (
        "evidence_sha256 proves content integrity of evidence_payload only; it does not prove "
        "authorship, authorisation, accounting accuracy or segregation of duties."
    ),
    exceptions: list[object] | None = None,
    exception_count: int = 0,
    outcome: str = "no_screening_indicator_detected",
) -> dict[str, object]:
    return {
        "status": status,
        "evidence_sha256": ("a" * 64) if sha256 is None else sha256,
        "digest_scope_notice": notice,
        "evidence_payload": {
            "reconciliation_summary": {"exception_count": exception_count},
            "exceptions_and_limitations": {
                "exceptions": [] if exceptions is None else exceptions,
            },
            "div7a_screening": {"outcome": outcome},
        },
    }


def _sample_valid_tieout_input() -> dict[str, object]:
    return {
        "reporting_period": "2026-06-30",
        "currency": "AUD",
        "entities": [
            {
                "entity_id": "ent_1a2b3c4d5e6f0001",
                "counterparty_id": "ent_2b3c4d5e6f7a0002",
                "tenant_id": "org_a1b2c3d4e5f60001",
                "trustee_capacity": "corporate_trustee",
                "entity_type": "trust",
                "account_codes": ["501-004", "503-004"],
                "accounts": [
                    {
                        "account_code": "501-004",
                        "entity_id": "ent_1a2b3c4d5e6f0001",
                        "tenant_id": "org_a1b2c3d4e5f60001",
                        "trustee_capacity": "corporate_trustee",
                        "opening_balance_cents": -4000000,
                        "closing_balance_cents": -5000000,
                        "is_upe_balance": True,
                    },
                    {
                        "account_code": "503-004",
                        "entity_id": "ent_1a2b3c4d5e6f0001",
                        "tenant_id": "org_a1b2c3d4e5f60001",
                        "trustee_capacity": "corporate_trustee",
                        "opening_balance_cents": 0,
                        "closing_balance_cents": -550000,
                        "is_upe_balance": False,
                    },
                ],
            },
            {
                "entity_id": "ent_2b3c4d5e6f7a0002",
                "counterparty_id": "ent_1a2b3c4d5e6f0001",
                "tenant_id": "org_c3d4e5f6a1b20002",
                "trustee_capacity": "own_capacity",
                "entity_type": "private_company",
                "account_code": "1-2100",
                "opening_balance_cents": 4000000,
                "closing_balance_cents": 5550000,
                "is_upe_balance": False,
            },
        ],
    }


def _sample_valid_clearances() -> list[dict[str, object]]:
    return [
        {
            "entity_id": "ent_1a2b3c4d5e6f0001",
            "tpb_consent": True,
            "apes_confidentiality": True,
            "no_unredacted_tfn_or_bank": True,
            "app6_assessment": True,
            "overseas_processing": False,
        },
        {
            "entity_id": "ent_2b3c4d5e6f7a0002",
            "tpb_consent": True,
            "apes_confidentiality": True,
            "no_unredacted_tfn_or_bank": True,
            "app6_assessment": True,
            "overseas_processing": True,
            "app8_1_reasonable_steps_and_s16c": False,
            "app8_2_exception": True,
        },
    ]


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

    def test_tieout_runner_fail_closed_validation(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            dummy_in = root / "in.json"
            out_json = root / "out.json"
            out_md = root / "out.md"

            def writer(payload: object, exit_code: int):
                def _run(*_a: object, **_k: object) -> subprocess.CompletedProcess[str]:
                    out_json.write_text(json.dumps(payload), encoding="utf-8")
                    return subprocess.CompletedProcess(["close-control"], exit_code, "", "")
                return _run

            with mock.patch("subprocess.run", side_effect=FileNotFoundError()):
                self.assertEqual(
                    run_close_control_inter_entity(dummy_in, out_json, out_md)["status"],
                    "UNVERIFIED",
                )

            with mock.patch("subprocess.run", side_effect=writer(_valid_output_payload(), 0)):
                res = run_close_control_inter_entity(dummy_in, out_json, out_md)
            self.assertEqual(res["status"], "PASS")
            self.assertEqual(res["exit_code"], 0)

            review_payload = _valid_output_payload(
                status="REVIEW",
                exceptions=[{"tx_id": "TX-1"}],
                exception_count=1,
                outcome="potential_div7a_review_required",
            )
            with mock.patch("subprocess.run", side_effect=writer(review_payload, 2)):
                res_rev = run_close_control_inter_entity(dummy_in, out_json, out_md)
            self.assertEqual(res_rev["status"], "REVIEW")
            hold_payload = _valid_output_payload(status="HOLD", outcome="entity_relationship_unknown")
            with mock.patch("subprocess.run", side_effect=writer(hold_payload, 2)):
                res_hold = run_close_control_inter_entity(dummy_in, out_json, out_md)
            self.assertEqual(res_hold["status"], "HOLD")

            out_json.write_text(json.dumps(_valid_output_payload()), encoding="utf-8")
            out_md.write_text("stale", encoding="utf-8")
            with mock.patch("subprocess.run", return_value=subprocess.CompletedProcess(["x"], 3, "", "")):
                res_3 = run_close_control_inter_entity(dummy_in, out_json, out_md)
            self.assertEqual(res_3["status"], "ERROR")
            self.assertFalse(out_json.exists())
            self.assertFalse(out_md.exists())

            with mock.patch("subprocess.run", return_value=subprocess.CompletedProcess(["x"], 1, "", "err")):
                self.assertEqual(run_close_control_inter_entity(dummy_in, out_json, out_md)["status"], "ERROR")

            with mock.patch("subprocess.run", return_value=subprocess.CompletedProcess(["x"], 0, "", "")):
                self.assertEqual(run_close_control_inter_entity(dummy_in, out_json, out_md)["status"], "ERROR")

            def bad_utf8(*_a: object, **_k: object) -> subprocess.CompletedProcess[str]:
                out_json.write_bytes(b"\xff\xfe\x00")
                return subprocess.CompletedProcess(["x"], 0, "", "")

            with mock.patch("subprocess.run", side_effect=bad_utf8):
                self.assertEqual(run_close_control_inter_entity(dummy_in, out_json, out_md)["status"], "ERROR")

            bad_cases: list[tuple[object, int]] = [
                ([], 0),
                (_valid_output_payload(status=["PASS"]), 0),  # type: ignore[arg-type]
                (_valid_output_payload(sha256="   "), 0),
                (_valid_output_payload(notice="   "), 0),
                ({"status": "PASS", "evidence_sha256": "a" * 64, "digest_scope_notice": "n", "evidence_payload": "bad"}, 0),
                ({"status": "PASS", "evidence_sha256": "a" * 64, "digest_scope_notice": "n", "evidence_payload": {}}, 0),
                (_valid_output_payload(exception_count=True), 0),  # type: ignore[arg-type]
                (_valid_output_payload(exceptions=[{"id": "x"}], exception_count=1), 0),
                (_valid_output_payload(status="PASS", outcome="potential_div7a_review_required"), 0),
                (review_payload, 0),
                (_valid_output_payload(status="PASS"), 2),
            ]
            for bad_payload, exit_code in bad_cases:
                with mock.patch("subprocess.run", side_effect=writer(bad_payload, exit_code)):
                    res_bad = run_close_control_inter_entity(dummy_in, out_json, out_md)
                self.assertEqual(res_bad["status"], "ERROR")

    def test_privacy_scope_and_contract_fail_closed_before_subprocess(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            in_path = root / "in.json"
            out_json = root / "out.json"
            out_md = root / "out.md"
            valid_input = _sample_valid_tieout_input()
            valid_clearances = _sample_valid_clearances()

            single_required = {"currency": "AUD", "entities": [{"entity_id": "ent_1a2b3c4d5e6f0001"}]}
            bad_privacy_cases: list[tuple[list[dict[str, object]], dict[str, object]]] = [
                (valid_clearances, single_required),
                ([], valid_input),
                ([{"tpb_consent": True}], valid_input),  # missing entity_id
                ([valid_clearances[0], valid_clearances[0]], valid_input),  # duplicate entity_id
                ([valid_clearances[0]], valid_input),  # missing second counterparty entity clearance
                (
                    [
                        {
                            "entity_id": "ent_1a2b3c4d5e6f0001",
                            "tpb_consent": "yes",
                            "apes_confidentiality": True,
                            "no_unredacted_tfn_or_bank": True,
                            "app6_assessment": True,
                            "overseas_processing": False,
                        },
                        valid_clearances[1],
                    ],
                    valid_input,
                ),
                (
                    [
                        {
                            "entity_id": "ent_1a2b3c4d5e6f0001",
                            "tpb_consent": True,
                            "apes_confidentiality": True,
                            "no_unredacted_tfn_or_bank": 1,
                            "app6_assessment": False,
                            "overseas_processing": "false",
                        },
                        {
                            "entity_id": "ent_2b3c4d5e6f7a0002",
                            "tpb_consent": True,
                            "apes_confidentiality": True,
                            "no_unredacted_tfn_or_bank": True,
                            "app6_assessment": True,
                            "overseas_processing": True,
                            "app8_1_reasonable_steps_and_s16c": False,
                            "app8_2_exception": False,
                        },
                    ],
                    valid_input,
                ),
            ]
            with mock.patch(
                "subprocess.run",
                side_effect=AssertionError("subprocess.run must never execute on privacy/contract error"),
            ):
                # Missing on-disk file, invalid UTF-8, malformed JSON and non-dict JSON all fail closed
                res_missing_in = reconcile_inter_entity_with_privacy_gate(
                    valid_clearances, in_path, out_json, out_md
                )
                self.assertEqual(res_missing_in["status"], "ERROR")

                in_path.write_bytes(b"\xff\xfe\x00")
                res_bad_utf8 = reconcile_inter_entity_with_privacy_gate(
                    valid_clearances, in_path, out_json, out_md
                )
                self.assertEqual(res_bad_utf8["status"], "ERROR")

                in_path.write_text("{not-json", encoding="utf-8")
                res_bad_json = reconcile_inter_entity_with_privacy_gate(
                    valid_clearances, in_path, out_json, out_md
                )
                self.assertEqual(res_bad_json["status"], "ERROR")

                in_path.write_text("[]", encoding="utf-8")
                res_list_in = reconcile_inter_entity_with_privacy_gate(
                    valid_clearances, in_path, out_json, out_md
                )
                self.assertEqual(res_list_in["status"], "ERROR")

                # On-disk input containing an uncleared entity ID fails closed as STOP
                uncleared_on_disk = {
                    "currency": "AUD",
                    "entities": [
                        valid_input["entities"][0],  # type: ignore[index]
                        {
                            "entity_id": "ent_9a8b7c6d5e4f0009",
                            "counterparty_id": "ent_1a2b3c4d5e6f0001",
                            "tenant_id": "org_c3d4e5f6a1b20002",
                            "trustee_capacity": "own_capacity",
                            "account_code": "1-2100",
                            "is_upe_balance": False,
                        },
                    ],
                }
                in_path.write_text(json.dumps(uncleared_on_disk), encoding="utf-8")
                res_uncleared = reconcile_inter_entity_with_privacy_gate(
                    valid_clearances, in_path, out_json, out_md
                )
                self.assertEqual(res_uncleared["status"], "STOP")

                for group, tie_in in bad_privacy_cases:
                    in_path.write_text(json.dumps(tie_in), encoding="utf-8")
                    res_stop = reconcile_inter_entity_with_privacy_gate(
                        group, in_path, out_json, out_md
                    )
                    self.assertEqual(res_stop["status"], "STOP")
                    self.assertTrue(res_stop["blockers"])

                bad_contract_inputs: list[dict[str, object]] = [
                    {"currency": "USD", "entities": [{"entity_id": "ent_1a2b3c4d5e6f0001"}, {"entity_id": "ent_2b3c4d5e6f7a0002"}]},
                    {
                        "currency": "AUD",
                        "entities": [
                            {
                                "entity_id": "ent_1a2b3c4d5e6f0001",
                                "tenant_id": "org_a1b2c3d4e5f60001",
                                "trustee_capacity": "corporate_trustee",
                                "account_code": "501-004",
                                "account_codes": ["501-004"],
                            },
                            valid_input["entities"][1],  # type: ignore[index]
                        ],
                    },
                    {
                        "currency": "AUD",
                        "entities": [
                            {
                                "entity_id": "ent_1a2b3c4d5e6f0001",
                                "tenant_id": "org_a1b2c3d4e5f60001",
                                "trustee_capacity": "corporate_trustee",
                                "account_codes": [],
                                "accounts": [],
                            },
                            valid_input["entities"][1],  # type: ignore[index]
                        ],
                    },
                    {
                        "currency": "AUD",
                        "entities": [
                            {
                                "entity_id": "ent_1a2b3c4d5e6f0001",
                                "tenant_id": "org_a1b2c3d4e5f60001",
                                "trustee_capacity": "corporate_trustee",
                                "account_codes": ["501-004"],
                                "accounts": [
                                    {
                                        "account_code": "501-004",
                                        "entity_id": "ent_1a2b3c4d5e6f0001",
                                        "tenant_id": "org_a1b2c3d4e5f60001",
                                        "trustee_capacity": "corporate_trustee",
                                        "is_upe_balance": "false",
                                    }
                                ],
                            },
                            valid_input["entities"][1],  # type: ignore[index]
                        ],
                    },
                    {
                        "currency": "AUD",
                        "entities": [
                            valid_input["entities"][0],  # type: ignore[index]
                            {
                                "entity_id": "ent_2b3c4d5e6f7a0002",
                                "tenant_id": "org_c3d4e5f6a1b20002",
                                "trustee_capacity": "own_capacity",
                                "account_code": "1-2100",
                                "is_upe_balance": "false",
                            },
                        ],
                    },
                ]
                for bad_contract in bad_contract_inputs:
                    in_path.write_text(json.dumps(bad_contract), encoding="utf-8")
                    res_err = reconcile_inter_entity_with_privacy_gate(
                        valid_clearances, in_path, out_json, out_md
                    )
                    self.assertEqual(res_err["status"], "ERROR")

            observed_inputs: list[tuple[Path, str]] = []

            def pass_runner(
                cmd: list[str], *_a: object, **_k: object
            ) -> subprocess.CompletedProcess[str]:
                input_arg = Path(cmd[cmd.index("--input") + 1])
                observed_inputs.append((input_arg, input_arg.read_text(encoding="utf-8")))
                out_json.write_text(json.dumps(_valid_output_payload()), encoding="utf-8")
                return subprocess.CompletedProcess(["close-control"], 0, "", "")

            in_path.write_text(json.dumps(valid_input), encoding="utf-8")
            with mock.patch("subprocess.run", side_effect=pass_runner):
                res_ok = reconcile_inter_entity_with_privacy_gate(
                    valid_clearances, in_path, out_json, out_md
                )
            self.assertEqual(res_ok["status"], "PASS")
            self.assertEqual(len(observed_inputs), 1)
            snap_path, snap_text = observed_inputs[0]
            self.assertNotEqual(snap_path, in_path)
            self.assertEqual(snap_path.name, "validated-tieout-input.json")
            self.assertEqual(json.loads(snap_text), valid_input)

            # TOCTOU regression: mutating original input_path after validation does not reach tool
            observed_inputs.clear()
            original_validator = validate_delegated_tieout_contract

            def mutate_on_disk_after_validation(doc: dict[str, object]) -> dict[str, object]:
                result = original_validator(doc)
                in_path.write_text(json.dumps(uncleared_on_disk), encoding="utf-8")
                return result

            in_path.write_text(json.dumps(valid_input), encoding="utf-8")
            with (
                mock.patch(
                    f"{__name__}.validate_delegated_tieout_contract",
                    side_effect=mutate_on_disk_after_validation,
                ),
                mock.patch("subprocess.run", side_effect=pass_runner),
            ):
                res_toctou = reconcile_inter_entity_with_privacy_gate(
                    valid_clearances, in_path, out_json, out_md
                )
            self.assertEqual(res_toctou["status"], "PASS")
            toctou_snap_path, toctou_snap_text = observed_inputs[0]
            self.assertNotEqual(toctou_snap_path, in_path)
            self.assertNotIn("ent_9a8b7c6d5e4f0009", toctou_snap_text)
            self.assertEqual(json.loads(toctou_snap_text), valid_input)

    def test_delegated_multi_account_contract_and_trustee_capacity_isolation(self) -> None:
        valid_contract = _sample_valid_tieout_input()
        summary = validate_delegated_tieout_contract(valid_contract)
        ent_a_summary = summary["entity_summaries"][0]  # type: ignore[index]
        self.assertEqual(ent_a_summary["mode"], "multi-account")
        self.assertEqual(ent_a_summary["upe_account_codes"], ["501-004"])
        self.assertEqual(ent_a_summary["non_upe_account_codes"], ["503-004"])

        valid_entities = valid_contract["entities"]
        assert isinstance(valid_entities, list)
        bad_inputs: list[dict[str, object]] = [
            {"currency": "AUD", "entities": [{}]},
            {"currency": "AUD", "entities": ["not-a-dict", {}]},
            {"currency": "AUD", "entities": [{"entity_id": "", "tenant_id": "t", "trustee_capacity": "c"}, {}]},
            {
                "currency": "AUD",
                "entities": [
                    {"entity_id": "ent_1", "tenant_id": "t1", "trustee_capacity": "own_capacity", "account_code": "1", "is_upe_balance": False},
                    {"entity_id": "ent_1", "tenant_id": "t2", "trustee_capacity": "own_capacity", "account_code": "2", "is_upe_balance": False},
                ],
            },
            {
                "currency": "AUD",
                "entities": [
                    {"entity_id": "ent_1", "tenant_id": "t1", "trustee_capacity": "own_capacity", "account_code": " "},
                    valid_entities[1],
                ],
            },
            {
                "currency": "AUD",
                "entities": [
                    {
                        "entity_id": "ent_1",
                        "tenant_id": "org_1",
                        "trustee_capacity": "corporate_trustee",
                        "account_codes": [],
                        "accounts": [{"account_code": "503-004"}],
                    },
                    valid_entities[1],
                ],
            },
            {
                "currency": "AUD",
                "entities": [
                    {
                        "entity_id": "ent_1",
                        "tenant_id": "org_1",
                        "trustee_capacity": "corporate_trustee",
                        "account_codes": ["501-004"],
                        "accounts": [{"account_code": "503-004"}],
                    },
                    valid_entities[1],
                ],
            },
            {
                "currency": "AUD",
                "entities": [
                    {
                        "entity_id": "ent_1a2b3c4d5e6f0001",
                        "tenant_id": "org_a1b2c3d4e5f60001",
                        "trustee_capacity": "corporate_trustee",
                        "account_codes": ["501-009 Loan - Family Trust"],
                        "accounts": [
                            {
                                "account_code": "501-009 Loan - Family Trust",
                                "entity_id": "ent_1a2b3c4d5e6f0001",
                                "tenant_id": "org_a1b2c3d4e5f60001",
                                "trustee_capacity": "own_capacity",
                                "is_upe_balance": False,
                            }
                        ],
                    },
                    valid_entities[1],
                ],
            },
        ]
        for bad in bad_inputs:
            with self.assertRaises(ValueError):
                validate_delegated_tieout_contract(bad)
