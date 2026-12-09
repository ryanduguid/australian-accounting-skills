# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Behavioural, privacy-gate and delegation tests for au-practice-register-reconciliation."""

from __future__ import annotations

import hashlib
import json
import re
import subprocess
import tempfile
import unittest
from collections.abc import Sequence
from datetime import date
from pathlib import Path
from typing import TypedDict
from unittest.mock import patch

import yaml

REPOSITORY = Path(__file__).resolve().parent.parent
SKILL_DIR = REPOSITORY / ".claude" / "skills" / "au-practice-register-reconciliation"
SKILL_MD = SKILL_DIR / "SKILL.md"
SOURCES_JSON = SKILL_DIR / "sources.json"
ROUTING_CASES = REPOSITORY / "validation" / "routing-cases.yaml"
KEYWORDS_JSON = REPOSITORY / "hooks" / "skill-keywords.json"
VALIDATION_CARDS = (
    REPOSITORY
    / "validation"
    / "cases"
    / "au-practice-register-reconciliation-multi-source-drift.md",
    REPOSITORY
    / "validation"
    / "cases"
    / "au-practice-register-reconciliation-unverified-and-compliance-boundary.md",
    REPOSITORY
    / "validation"
    / "cases"
    / "au-practice-register-reconciliation-privacy-and-tfn-stop.md",
)

DIGEST_SCOPE_NOTICE = (
    "evidence_sha256 proves content integrity of evidence_payload only; it does not prove "
    "authorship, authorisation, ABR/ASIC registration accuracy or practitioner sign-off."
)

EXPECTED_SCHEMA_VERSION = 1
ALLOWED_POLICY_VERSIONS = frozenset({"entity-register-v1"})
ROOT_KEYS = frozenset({"schema_version", "as_of", "sources"})
SOURCE_KEYS = frozenset(
    {"source_id", "source_kind", "source_fingerprint", "tracks_tax_config", "entities"}
)
ENTITY_KEYS = frozenset(
    {"entity_id", "entity_type", "abn", "acn", "gst_basis", "bas_frequency", "group_id"}
)
ALL_SCHEMA_KEYS = ROOT_KEYS | SOURCE_KEYS | ENTITY_KEYS
SCHEMA_DIGIT_KEYS = frozenset({"abn", "acn", "as_of", "source_fingerprint"})
ALLOWED_SOURCE_KINDS = frozenset(
    {"practice_management", "ledger", "corporate_register", "tax_register", "other"}
)
ALLOWED_ENTITY_TYPES = frozenset(
    {"private_company", "trust", "individual_associate", "partnership", "smsf"}
)
ALLOWED_GST_BASES = frozenset({"cash", "accrual", "not_registered"})
ALLOWED_BAS_FREQUENCIES = frozenset({"monthly", "quarterly", "annual"})
ALLOWED_GST_BAS_STATUSES = frozenset(
    {"reconciled", "partially_assessed", "drift", "not_assessed"}
)
SOURCE_EXACT_TOKENS = frozenset(
    {
        "xero",
        "myob",
        "qbo",
        "ato",
        "asic",
        "xpm",
        "bgl",
        "class",
        "sf360",
        "practice_register",
        "trust_register",
        "corporate_register",
        "tax_register",
        "practice_management",
        "ledger",
    }
)
SOURCE_HEX_PREFIXES = (
    "src_",
    "reg_",
    "sys_",
    "ato_",
    "asic_",
    "xero_",
    "myob_",
    "qbo_",
)
SOURCE_CODED_PREFIXES = (
    "src_",
    "reg_",
    "sys_",
    "ato_",
    "asic_",
    "xero_",
    "myob_",
    "qbo_",
    "xpm_",
    "bgl_",
    "class_",
    "sf360_",
    "practice_register_",
    "trust_register_",
    "corporate_register_",
    "tax_register_",
)
SOURCE_SUFFIX_TAGS = frozenset(
    {
        "pms",
        "gl",
        "ledger",
        "register",
        "main",
        "primary",
        "secondary",
        "au",
        "nz",
        "prod",
        "xero",
        "myob",
        "qbo",
        "ato",
        "asic",
        "xpm",
        "bgl",
        "class",
        "sf360",
        "trust",
        "tax",
        "corp",
        "corporate",
        "practice",
        "entity",
        "group",
    }
)
PII_WORDS = frozenset(
    {
        "tfn",
        "dob",
        "bsb",
        "phone",
        "mobile",
        "bank",
        "acct",
        "email",
        "alice",
        "bob",
        "john",
        "jane",
        "smith",
        "doe",
        "jones",
        "emily",
        "brown",
    }
)
DISALLOWED_PII_FIELDS = frozenset(
    {
        "tfn",
        "tax_file_number",
        "taxfilenumber",
        "tfn_number",
        "bsb",
        "bank_account",
        "bank_account_number",
        "account_number",
        "account_bsb",
        "dob",
        "date_of_birth",
        "birth_date",
        "first_name",
        "last_name",
        "full_name",
        "personal_name",
        "entity_name",
        "legal_name",
        "client_name",
        "director_name",
        "trustee_name",
        "email",
        "email_address",
        "phone",
        "phone_number",
        "mobile",
        "address",
        "street_address",
        "residential_address",
        "medicare_number",
        "passport_number",
        "driver_licence",
        "drivers_licence",
    }
)
_ABN_WEIGHTS = (10, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19)
_TFN9_WEIGHTS = (1, 4, 3, 7, 5, 8, 6, 9, 10)


class PrivacyGateResult(TypedDict):
    """Structured result for the unconditional privacy STOP gate."""

    allowed: bool
    status: str
    blockers: list[str]


def _has_bsb_pattern(value: str) -> bool:
    return bool(re.search(r"(?<!\d)\d{3}[-_ ]\d{3}(?!\d)", value))


def _has_digit_run_pii(value: str) -> bool:
    digits = 0
    for ch in value:
        if "0" <= ch <= "9":
            digits += 1
            if digits >= 8:
                return True
        elif ("a" <= ch <= "z") or ("A" <= ch <= "Z"):
            digits = 0
    return False


def _is_ascii_safe(text: str) -> bool:
    return (
        bool(text)
        and len(text) <= 64
        and text.isascii()
        and not any(ord(ch) < 0x20 or ord(ch) == 0x7F for ch in text)
        and "@" not in text
        and "$" not in text
    )


def _is_safe_token_string(text: str) -> bool:
    return (
        _is_ascii_safe(text)
        and bool(re.fullmatch(r"[A-Za-z0-9_.:-]+", text))
        and not any(word in PII_WORDS for word in re.split(r"[^A-Za-z0-9]+", text.lower()))
        and not _has_digit_run_pii(text)
        and not _has_bsb_pattern(text)
    )


def _is_valid_source_suffix_seg(seg: str) -> bool:
    if len(seg) == 1 and "a" <= seg <= "z":
        return True
    if 1 <= len(seg) <= 5 and seg.isascii() and seg.isdigit():
        return True
    if seg.startswith("fy") and len(seg[2:]) in (2, 4) and seg[2:].isascii() and seg[2:].isdigit():
        return True
    return seg in SOURCE_SUFFIX_TAGS


def _is_valid_source_id(value: str) -> bool:
    lower_ok = (
        _is_safe_token_string(value)
        and 3 <= len(value) <= 48
        and bool(re.fullmatch(r"[a-z0-9_]+", value))
        and not value.startswith("_")
        and not value.endswith("_")
        and "__" not in value
    )
    exact_ok = value in SOURCE_EXACT_TOKENS
    hex_ok = any(
        value.startswith(prefix) and bool(re.fullmatch(r"[0-9a-f]{16,64}", value[len(prefix) :]))
        for prefix in SOURCE_HEX_PREFIXES
    )
    coded_ok = any(
        value.startswith(prefix)
        and 1 <= len(value[len(prefix) :].split("_")) <= 4
        and all(_is_valid_source_suffix_seg(seg) for seg in value[len(prefix) :].split("_"))
        for prefix in SOURCE_CODED_PREFIXES
    )
    return lower_ok and (exact_ok or hex_ok or coded_ok)


def _is_coded_segment(seg: str) -> bool:
    if 1 <= len(seg) <= 5 and seg.isascii() and seg.isdigit():
        return True
    if seg in {"Q1", "Q2", "Q3", "Q4", "H1", "H2"}:
        return True
    if seg.startswith("M") and seg[1:] in {f"{m:02d}" for m in range(1, 13)}:
        return True
    return seg.startswith("FY") and len(seg[2:]) in (2, 4) and seg[2:].isascii() and seg[2:].isdigit()


def _is_valid_coded_id(
    value: str, opaque_prefixes: tuple[str, ...], code_prefix: str
) -> bool:
    if not _is_safe_token_string(value):
        return False
    opaque_ok = any(
        value.startswith(prefix) and bool(re.fullmatch(r"[0-9a-f]{16,64}", value[len(prefix) :]))
        for prefix in opaque_prefixes
    )
    coded_ok = False
    if "-" in value:
        prefix, rest = value.split("-", 1)
        coded_ok = (
            prefix == code_prefix
            and bool(rest)
            and all(_is_coded_segment(seg) for seg in rest.split("-"))
            and any("0" <= ch <= "9" for ch in rest)
        )
    return opaque_ok or coded_ok


def _require_true_bool(value: object, message: str, blockers: list[str]) -> None:
    if not isinstance(value, bool) or not value:
        blockers.append(message)


def evaluate_privacy_stop_gate(
    clearances: list[dict[str, object]],
    required_entity_ids: Sequence[str] | set[str],
) -> PrivacyGateResult:
    """Enforce unconditional per-entity privacy checks without interpolating raw IDs."""
    blockers: list[str] = []
    expected_ids: set[str] = set()
    invalid_required = False
    for req_idx, raw_id in enumerate(required_entity_ids):
        if (
            not isinstance(raw_id, str)
            or not raw_id.strip()
            or not _is_valid_coded_id(raw_id.strip(), ("ent_",), "ENT")
        ):
            invalid_required = True
            blockers.append(f"Invalid or uncoded required entity_id at index {req_idx}")
        else:
            expected_ids.add(raw_id.strip())
    if not expected_ids and not invalid_required:
        blockers.append("Missing valid required entity_id scope for reconciliation")

    seen_ids: set[str] = set()
    for idx, record in enumerate(clearances):
        if not isinstance(record, dict):
            blockers.append(f"Privacy clearance record at index {idx} must be a mapping object")
            continue
        raw_eid = record.get("entity_id")
        if not isinstance(raw_eid, str) or not raw_eid.strip():
            blockers.append(f"Privacy clearance record at index {idx} missing non-empty entity_id")
            continue
        eid = raw_eid.strip()
        if not _is_valid_coded_id(eid, ("ent_",), "ENT"):
            blockers.append(
                f"Privacy clearance record at index {idx} contains uncoded or PII-like entity_id"
            )
            continue
        if eid in seen_ids:
            blockers.append(f"Duplicate privacy clearance record at index {idx}")
            continue
        seen_ids.add(eid)

        _require_true_bool(
            record.get("tpb_consent"),
            f"Clearance record at index {idx}: missing boolean TPB(GS) 55/2026 / Code item 6 consent",
            blockers,
        )
        _require_true_bool(
            record.get("apes_confidentiality"),
            f"Clearance record at index {idx}: missing boolean APES 110 s 114 confidentiality",
            blockers,
        )
        _require_true_bool(
            record.get("no_unredacted_tfn_or_pii"),
            f"Clearance record at index {idx}: unredacted TFN, BSB, bank detail or PII check failed",
            blockers,
        )
        _require_true_bool(
            record.get("app6_assessment"),
            f"Clearance record at index {idx}: missing mandatory Privacy Act 1988 APP 6 assessment",
            blockers,
        )

        overseas = record.get("overseas_processing")
        if not isinstance(overseas, bool):
            blockers.append(
                f"Clearance record at index {idx}: missing boolean overseas_processing declaration"
            )
        elif overseas:
            app8_1 = record.get("app8_1_reasonable_steps_and_s16c")
            app8_2 = record.get("app8_2_exception")
            valid_app8_1 = isinstance(app8_1, bool) and app8_1
            valid_app8_2 = isinstance(app8_2, bool) and app8_2
            if not (valid_app8_1 or valid_app8_2):
                blockers.append(
                    f"Clearance record at index {idx}: overseas_processing=True requires APP 8.1/s 16C or APP 8.2"
                )

    for req_idx, expected_id in enumerate(sorted(expected_ids)):
        if expected_id not in seen_ids:
            blockers.append(
                f"Missing privacy clearance record for required entity at index {req_idx}"
            )

    return {
        "allowed": not blockers,
        "status": "CLEAR" if not blockers else "STOP",
        "blockers": blockers,
    }


def _screen_ascii_safe(text: str, location: str) -> None:
    if not _is_ascii_safe(text):
        raise ValueError(f"Field {location} failed ASCII/PII boundary check")


def _screen_token_string(text: str, location: str) -> None:
    _screen_ascii_safe(text, location)
    if not re.fullmatch(r"[A-Za-z0-9_.:-]+", text):
        raise ValueError(f"Field {location} contains disallowed token characters")
    if any(word in PII_WORDS for word in re.split(r"[^A-Za-z0-9]+", text.lower())):
        raise ValueError(f"Field {location} contains disallowed PII word")
    if _has_digit_run_pii(text) or _has_bsb_pattern(text):
        raise ValueError(f"Field {location} failed TFN/BSB/digit-run PII screening")


def _assert_no_disallowed_pii_keys_and_values(
    value: object, parent_key: str | None = None, path: str = "root"
) -> None:
    if isinstance(value, str):
        if parent_key in SCHEMA_DIGIT_KEYS:
            _screen_ascii_safe(value, path)
        else:
            _screen_token_string(value, path)
    elif isinstance(value, dict):
        for key_idx, (key, child) in enumerate(value.items()):
            if not isinstance(key, str):
                raise ValueError(f"Non-string object key at {path}")
            norm = key.lower().replace("-", "_").replace(" ", "_")
            safe_child_path = (
                f"{path}.{key}" if key in ALL_SCHEMA_KEYS else f"{path}.field[{key_idx}]"
            )
            if norm in DISALLOWED_PII_FIELDS:
                raise ValueError(f"Disallowed PII key at {safe_child_path}")
            _screen_token_string(key, f"{path}.<key[{key_idx}]>")
            _assert_no_disallowed_pii_keys_and_values(child, norm, safe_child_path)
    elif isinstance(value, list):
        for idx, item in enumerate(value):
            _assert_no_disallowed_pii_keys_and_values(item, None, f"{path}[{idx}]")


def _validate_non_empty_str(value: object, label: str) -> str:
    if not isinstance(value, str) or not value.strip():
        raise ValueError(f"{label} must be a non-empty string")
    return value.strip()


def _validate_source_id(value: str, idx: int) -> None:
    if not _is_valid_source_id(value):
        raise ValueError(f"Invalid source_id at source index {idx}")


def _validate_coded_id(
    value: str, opaque_prefixes: tuple[str, ...], code_prefix: str, location: str
) -> None:
    if not _is_valid_coded_id(value, opaque_prefixes, code_prefix):
        raise ValueError(f"Field {location} must be a coded identifier without TFN/BSB/PII")


def _parse_digit_identifier(raw: str, expected_len: int, location: str) -> str:
    prev_sep = True
    for idx, ch in enumerate(raw):
        if "0" <= ch <= "9":
            prev_sep = False
        elif ch in (" ", "-") and not prev_sep and idx + 1 < len(raw):
            prev_sep = True
        else:
            raise ValueError(f"Field {location} must contain ASCII digits with single separators")
    digits = "".join(ch for ch in raw if "0" <= ch <= "9")
    if len(digits) != expected_len:
        raise ValueError(f"Field {location} must contain exactly {expected_len} digits")
    return digits


def _is_valid_tfn9(digits: str) -> bool:
    vals = [int(ch) for ch in digits]
    return any(vals) and sum(d * w for d, w in zip(vals, _TFN9_WEIGHTS, strict=True)) % 11 == 0


def _is_valid_abn(digits: str) -> bool:
    vals = [int(ch) for ch in digits]
    vals[0] -= 1
    return sum(d * w for d, w in zip(vals, _ABN_WEIGHTS, strict=True)) % 89 == 0


def validate_delegated_entity_register_contract(payload: dict[str, object]) -> dict[str, object]:
    """Screen PII keys/values, coded IDs and TFN/ACN overlap without leaking caller strings."""
    _assert_no_disallowed_pii_keys_and_values(payload)
    if set(payload.keys()) != ROOT_KEYS:
        raise ValueError("Payload root keys must match schema_version, as_of, sources")

    schema_version = payload["schema_version"]
    if isinstance(schema_version, bool) or not isinstance(schema_version, int) or schema_version != EXPECTED_SCHEMA_VERSION:
        raise ValueError("schema_version must equal integer 1")

    as_of = _validate_non_empty_str(payload["as_of"], "as_of")
    try:
        date.fromisoformat(as_of)
    except ValueError:
        raise ValueError("Invalid as_of date format") from None

    sources = payload["sources"]
    if not isinstance(sources, list) or len(sources) < 2:
        raise ValueError("sources must contain at least 2 distinct source objects")

    seen_sources: set[str] = set()
    total_entities = 0
    for idx, source in enumerate(sources):
        if not isinstance(source, dict):
            raise ValueError(f"sources[{idx}] must be an object")
        if not set(source.keys()).issubset(SOURCE_KEYS):
            raise ValueError(f"sources[{idx}] contains unsupported keys")
        source_id = _validate_non_empty_str(source.get("source_id"), f"sources[{idx}].source_id")
        _validate_source_id(source_id, idx)
        if source_id in seen_sources:
            raise ValueError(f"Duplicate source_id at source index {idx}")
        seen_sources.add(source_id)

        if "source_kind" in source and source["source_kind"] not in ALLOWED_SOURCE_KINDS:
            raise ValueError(f"Unsupported source_kind at source index {idx}")
        if "source_fingerprint" in source:
            fp = _validate_non_empty_str(
                source["source_fingerprint"], f"sources[{idx}].source_fingerprint"
            )
            if (
                not re.fullmatch(r"[0-9a-f]{64}", fp)
                or _has_digit_run_pii(fp)
                or _has_bsb_pattern(fp)
            ):
                raise ValueError(
                    f"sources[{idx}].source_fingerprint must be 64 hex without PII runs"
                )

        tracks_tax = source.get("tracks_tax_config")
        if not isinstance(tracks_tax, bool):
            raise ValueError(f"sources[{idx}].tracks_tax_config must be a boolean")

        entities = source.get("entities")
        if not isinstance(entities, list):
            raise ValueError(f"sources[{idx}].entities must be a list")

        for ent_idx, entity in enumerate(entities):
            total_entities += 1
            loc = f"sources[{idx}].entities[{ent_idx}]"
            if not isinstance(entity, dict):
                raise ValueError(f"{loc} must be an object")
            if not set(entity.keys()).issubset(ENTITY_KEYS):
                raise ValueError(f"{loc} contains unsupported keys")
            entity_id = _validate_non_empty_str(entity.get("entity_id"), f"{loc}.entity_id")
            _validate_coded_id(entity_id, ("ent_",), "ENT", f"{loc}.entity_id")
            entity_type = entity.get("entity_type")
            if entity_type not in ALLOWED_ENTITY_TYPES:
                raise ValueError(f"{loc}.entity_type invalid")

            abn_digits: str | None = None
            if "abn" in entity:
                raw_abn = _validate_non_empty_str(entity["abn"], f"{loc}.abn")
                abn_digits = _parse_digit_identifier(raw_abn, 11, f"{loc}.abn")
            if "acn" in entity:
                if entity_type != "private_company":
                    raise ValueError("acn is only permitted on private_company entities")
                raw_acn = _validate_non_empty_str(entity["acn"], f"{loc}.acn")
                acn_digits = _parse_digit_identifier(raw_acn, 9, f"{loc}.acn")
                if _is_valid_tfn9(acn_digits) and (
                    abn_digits is None
                    or not _is_valid_abn(abn_digits)
                    or abn_digits[2:11] != acn_digits
                ):
                    raise ValueError(
                        "acn matched 9-digit TFN mod-11 pattern without matching valid company ABN"
                    )
            if "group_id" in entity:
                gid = _validate_non_empty_str(entity["group_id"], f"{loc}.group_id")
                _validate_coded_id(gid, ("grp_", "org_"), "GRP", f"{loc}.group_id")

            has_gst = "gst_basis" in entity
            has_bas = "bas_frequency" in entity
            if not tracks_tax and (has_gst or has_bas):
                raise ValueError(
                    f"sources[{idx}] has tracks_tax_config=False and cannot supply GST/BAS fields"
                )
            if has_gst and entity["gst_basis"] not in ALLOWED_GST_BASES:
                raise ValueError(f"Unsupported gst_basis at {loc}")
            if has_bas and entity["bas_frequency"] not in ALLOWED_BAS_FREQUENCIES:
                raise ValueError(f"Unsupported bas_frequency at {loc}")
            gst_basis = entity.get("gst_basis")
            if gst_basis in {"cash", "accrual"} and not has_bas:
                raise ValueError(f"{loc}: gst_basis requires bas_frequency")
            if has_bas and gst_basis not in {"cash", "accrual"}:
                raise ValueError(f"{loc}: bas_frequency requires cash or accrual gst_basis")

    if total_entities < 1:
        raise ValueError("At least 1 entity record across sources is required")
    return payload


def _validate_distinct_artifact_paths(input_path: Path, out_json: Path, out_md: Path) -> None:
    in_resolved = input_path.resolve()
    json_resolved = out_json.resolve()
    md_resolved = out_md.resolve()
    if in_resolved == json_resolved or in_resolved == md_resolved or json_resolved == md_resolved:
        raise ValueError("input_path, out_json and out_md must resolve to distinct file paths")


def _validate_entity_register_output_payload(
    returncode: int,
    raw_text: str,
    *,
    expected_input_sha256: str,
    md_text: str,
) -> dict[str, object]:
    try:
        loaded: object = json.loads(raw_text)
    except json.JSONDecodeError as exc:
        raise RuntimeError(f"Malformed JSON output from close-control entity-register: {exc}") from exc
    if not isinstance(loaded, dict):
        raise RuntimeError("close-control entity-register output root must be a JSON object")

    top_schema_version = loaded.get("schema_version")
    if (
        isinstance(top_schema_version, bool)
        or not isinstance(top_schema_version, int)
        or top_schema_version != EXPECTED_SCHEMA_VERSION
    ):
        raise RuntimeError("Output schema_version missing or unsupported")

    status = loaded.get("status")
    if not isinstance(status, str):
        raise RuntimeError("Output status must be a string")
    signoff = loaded.get("requires_manager_signoff")
    if not isinstance(signoff, bool):
        raise RuntimeError("requires_manager_signoff must be a strict boolean")
    if returncode == 0:
        if status != "PASS" or signoff:
            raise RuntimeError(
                "Exit code 0 requires PASS with requires_manager_signoff=False"
            )
    elif status not in {"REVIEW", "HOLD"} or not signoff:
        raise RuntimeError(
            "Exit code 2 requires REVIEW or HOLD with requires_manager_signoff=True"
        )

    scope_notice = loaded.get("digest_scope_notice")
    if not isinstance(scope_notice, str) or scope_notice != DIGEST_SCOPE_NOTICE:
        raise RuntimeError("digest_scope_notice missing exact integrity-scope boundary wording")

    evidence_payload = loaded.get("evidence_payload")
    if not isinstance(evidence_payload, dict):
        raise RuntimeError("evidence_payload must be an object")

    payload_schema_version = evidence_payload.get("schema_version")
    if (
        isinstance(payload_schema_version, bool)
        or not isinstance(payload_schema_version, int)
        or payload_schema_version != EXPECTED_SCHEMA_VERSION
    ):
        raise RuntimeError("evidence_payload.schema_version missing or unsupported")

    policy_version = evidence_payload.get("policy_version")
    if not isinstance(policy_version, str) or policy_version not in ALLOWED_POLICY_VERSIONS:
        raise RuntimeError("Unknown or missing policy_version")
    if "policy_version" in loaded and loaded["policy_version"] != policy_version:
        raise RuntimeError("Top-level policy_version disagrees with evidence_payload.policy_version")

    input_sha256 = evidence_payload.get("input_sha256")
    if not isinstance(input_sha256, str) or input_sha256 != expected_input_sha256:
        raise RuntimeError("evidence_payload.input_sha256 does not match validated snapshot bytes")

    expected_evidence_sha256 = hashlib.sha256(
        json.dumps(evidence_payload, sort_keys=True).encode("utf-8")
    ).hexdigest()
    evidence_sha256 = loaded.get("evidence_sha256")
    if not isinstance(evidence_sha256, str) or evidence_sha256 != expected_evidence_sha256:
        raise RuntimeError("evidence_sha256 does not match canonical evidence_payload digest")

    if evidence_sha256 not in md_text or DIGEST_SCOPE_NOTICE not in md_text:
        raise RuntimeError("Markdown output missing matching evidence_sha256 or DIGEST_SCOPE_NOTICE")

    gst_bas_status = evidence_payload.get("gst_bas_status")
    if not isinstance(gst_bas_status, str) or gst_bas_status not in ALLOWED_GST_BAS_STATUSES:
        raise RuntimeError("Invalid or missing gst_bas_status")

    summary = evidence_payload.get("summary")
    if not isinstance(summary, dict) or summary.get("gst_bas_status") != gst_bas_status:
        raise RuntimeError("evidence_payload.summary.gst_bas_status missing or mismatched")

    exc_count = summary.get("exception_count")
    if isinstance(exc_count, bool) or not isinstance(exc_count, int) or exc_count < 0:
        raise RuntimeError("summary.exception_count must be a non-negative integer")

    exceptions = evidence_payload.get("exceptions")
    if not isinstance(exceptions, list) or len(exceptions) != exc_count:
        raise RuntimeError("evidence_payload.exceptions count mismatch")

    if returncode == 0 and (exc_count != 0 or gst_bas_status == "drift"):
        raise RuntimeError("Exit 0 PASS cannot carry exceptions or drift gst_bas_status")
    if returncode == 2 and status == "REVIEW" and exc_count == 0:
        raise RuntimeError("Exit 2 REVIEW must report >= 1 exception")

    return loaded


def run_close_control_entity_register(
    input_path: Path,
    out_json: Path,
    out_md: Path,
    binary: str = "close-control",
) -> dict[str, object]:
    """Run close-control entity-register via private staging, validating before publish."""
    _validate_distinct_artifact_paths(input_path, out_json, out_md)
    out_json.unlink(missing_ok=True)
    out_md.unlink(missing_ok=True)
    expected_input_sha256 = hashlib.sha256(input_path.read_bytes()).hexdigest()

    with tempfile.TemporaryDirectory() as stage_dir:
        staged_json = Path(stage_dir) / "staged-workpaper.json"
        staged_md = Path(stage_dir) / "staged-workpaper.md"
        try:
            proc = subprocess.run(
                [
                    binary,
                    "entity-register",
                    "--input",
                    str(input_path),
                    "--out-json",
                    str(staged_json),
                    "--out-md",
                    str(staged_md),
                ],
                capture_output=True,
                text=True,
                check=False,
            )
        except FileNotFoundError:
            return {
                "status": "UNVERIFIED",
                "exit_code": None,
                "reason": "UNVERIFIED: close-control entity-register not run",
                "output": None,
            }

        if proc.returncode not in (0, 2):
            raise RuntimeError(
                f"close-control entity-register failed with unexpected exit code {proc.returncode}"
            )
        if not staged_json.is_file() or not staged_md.is_file():
            raise RuntimeError("close-control entity-register did not emit out_json and out_md")

        try:
            raw_json = staged_json.read_text(encoding="utf-8")
            raw_md = staged_md.read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError) as exc:
            raise RuntimeError(f"Unable to read staged outputs as UTF-8: {exc}") from exc

        parsed = _validate_entity_register_output_payload(
            proc.returncode,
            raw_json,
            expected_input_sha256=expected_input_sha256,
            md_text=raw_md,
        )
        out_json.parent.mkdir(parents=True, exist_ok=True)
        out_md.parent.mkdir(parents=True, exist_ok=True)
        try:
            out_json.write_text(raw_json, encoding="utf-8")
            out_md.write_text(raw_md, encoding="utf-8")
        except OSError:
            out_json.unlink(missing_ok=True)
            out_md.unlink(missing_ok=True)
            raise

    return {
        "status": parsed["status"],
        "exit_code": proc.returncode,
        "output": parsed,
        "out_json": str(out_json),
        "out_md": str(out_md),
    }


def _screen_and_extract_identifiers(payload: dict[str, object]) -> tuple[list[str], list[str]]:
    """Screen source_id and entity_id values up front without leaking raw values into blockers."""
    blockers: list[str] = []
    entity_ids: list[str] = []
    sources = payload.get("sources")
    if isinstance(sources, list):
        for src_idx, source in enumerate(sources):
            if not isinstance(source, dict):
                continue
            raw_sid = source.get("source_id")
            if not isinstance(raw_sid, str) or not _is_valid_source_id(raw_sid.strip()):
                blockers.append(f"Invalid or uncoded source_id at source index {src_idx}")
            entities = source.get("entities")
            if isinstance(entities, list):
                for ent_idx, entity in enumerate(entities):
                    if not isinstance(entity, dict):
                        continue
                    raw_eid = entity.get("entity_id")
                    if (
                        not isinstance(raw_eid, str)
                        or not raw_eid.strip()
                        or not _is_valid_coded_id(raw_eid.strip(), ("ent_",), "ENT")
                    ):
                        blockers.append(
                            f"Invalid or uncoded entity_id at source index {src_idx}, entity index {ent_idx}"
                        )
                    else:
                        entity_ids.append(raw_eid.strip())
    return blockers, entity_ids


def reconcile_practice_register_with_privacy_gate(
    input_path: Path,
    clearances: list[dict[str, object]],
    out_json: Path,
    out_md: Path,
    binary: str = "close-control",
) -> dict[str, object]:
    """Verify distinct paths, screen IDs/privacy/contracts on disk, snapshot and delegate."""
    _validate_distinct_artifact_paths(input_path, out_json, out_md)
    out_json.unlink(missing_ok=True)
    out_md.unlink(missing_ok=True)
    try:
        raw_text = input_path.read_text(encoding="utf-8")
        loaded: object = json.loads(raw_text)
    except (OSError, UnicodeDecodeError, json.JSONDecodeError):
        return {
            "status": "STOP",
            "exit_code": None,
            "blockers": ["Unable to load on-disk entity-register JSON cleanly"],
            "output": None,
        }

    if not isinstance(loaded, dict):
        return {
            "status": "STOP",
            "exit_code": None,
            "blockers": ["On-disk entity-register payload root must be a JSON object"],
            "output": None,
        }

    id_blockers, required_entity_ids = _screen_and_extract_identifiers(loaded)
    if id_blockers:
        return {
            "status": "STOP",
            "exit_code": None,
            "blockers": id_blockers,
            "output": None,
        }

    gate = evaluate_privacy_stop_gate(clearances, required_entity_ids)
    if not gate["allowed"]:
        return {
            "status": "STOP",
            "exit_code": None,
            "blockers": gate["blockers"],
            "output": None,
        }

    validated = validate_delegated_entity_register_contract(loaded)
    with tempfile.TemporaryDirectory() as tmp_dir:
        snapshot_path = Path(tmp_dir) / "validated-entity-register-input.json"
        snapshot_path.write_text(json.dumps(validated, sort_keys=True), encoding="utf-8")
        return run_close_control_entity_register(snapshot_path, out_json, out_md, binary=binary)


def _sample_clearances(overseas: bool = True) -> list[dict[str, object]]:
    return [
        {
            "entity_id": "ent_1111aaaa2222bbbb",
            "tpb_consent": True,
            "apes_confidentiality": True,
            "no_unredacted_tfn_or_pii": True,
            "app6_assessment": True,
            "overseas_processing": overseas,
            "app8_1_reasonable_steps_and_s16c": overseas,
        },
        {
            "entity_id": "ent_2222cccc3333dddd",
            "tpb_consent": True,
            "apes_confidentiality": True,
            "no_unredacted_tfn_or_pii": True,
            "app6_assessment": True,
            "overseas_processing": overseas,
            "app8_1_reasonable_steps_and_s16c": overseas,
        },
    ]


def _sample_payload() -> dict[str, object]:
    # ABR GetABN returned 404 not_found as of 2026-12-10 verifying ABN non-registration;
    # ASIC ACN allocation was not separately queried against the ASIC register, so the ACNs
    # below are checksum-valid synthetic placeholders not asserted to be ASIC-unallocated.
    synthetic_co_num = "".join(("99", "900", "000", "455"))
    synthetic_acn_num = "".join(("900", "000", "455"))
    synthetic_trust_num = "".join(("99", "900", "001", "071"))
    return {
        "schema_version": 1,
        "as_of": "2026-06-30",
        "sources": [
            {
                "source_id": "src_pms",
                "source_kind": "practice_management",
                "source_fingerprint": "a" * 64,
                "tracks_tax_config": True,
                "entities": [
                    {
                        "entity_id": "ent_1111aaaa2222bbbb",
                        "entity_type": "private_company",
                        "abn": synthetic_co_num,
                        "acn": synthetic_acn_num,
                        "gst_basis": "cash",
                        "bas_frequency": "quarterly",
                        "group_id": "grp_a1b2c3d4e5f60001",
                    },
                    {
                        "entity_id": "ent_2222cccc3333dddd",
                        "entity_type": "trust",
                        "abn": synthetic_trust_num,
                        "gst_basis": "cash",
                        "bas_frequency": "quarterly",
                        "group_id": "grp_a1b2c3d4e5f60001",
                    },
                ],
            },
            {
                "source_id": "src_ledger",
                "source_kind": "ledger",
                "tracks_tax_config": True,
                "entities": [
                    {
                        "entity_id": "ent_1111aaaa2222bbbb",
                        "entity_type": "private_company",
                        "abn": synthetic_co_num,
                        "acn": synthetic_acn_num,
                        "gst_basis": "cash",
                        "bas_frequency": "quarterly",
                        "group_id": "grp_a1b2c3d4e5f60001",
                    },
                    {
                        "entity_id": "ent_2222cccc3333dddd",
                        "entity_type": "trust",
                        "abn": synthetic_trust_num,
                        "gst_basis": "cash",
                        "bas_frequency": "quarterly",
                        "group_id": "grp_a1b2c3d4e5f60001",
                    },
                ],
            },
        ],
    }


def _sample_output_json(
    *,
    input_path: Path,
    schema_version: object = 1,
    payload_schema_version: object = 1,
    status: str = "PASS",
    requires_manager_signoff: bool | None = None,
    policy_version: str = "entity-register-v1",
    gst_bas_status: str = "reconciled",
    exceptions: list[dict[str, object]] | None = None,
    scope_notice: str = DIGEST_SCOPE_NOTICE,
    input_sha256: str | None = None,
    evidence_sha256: str | None = None,
) -> dict[str, object]:
    exc_list = [] if exceptions is None else exceptions
    signoff = (status != "PASS") if requires_manager_signoff is None else requires_manager_signoff
    resolved_input_sha = (
        hashlib.sha256(input_path.read_bytes()).hexdigest() if input_sha256 is None else input_sha256
    )
    evidence_payload: dict[str, object] = {
        "schema_version": payload_schema_version,
        "policy_version": policy_version,
        "as_of": "2026-06-30",
        "gst_bas_status": gst_bas_status,
        "input_sha256": resolved_input_sha,
        "summary": {
            "gst_bas_status": gst_bas_status,
            "exception_count": len(exc_list),
        },
        "exceptions": exc_list,
    }
    resolved_evidence_sha = (
        hashlib.sha256(json.dumps(evidence_payload, sort_keys=True).encode("utf-8")).hexdigest()
        if evidence_sha256 is None
        else evidence_sha256
    )
    return {
        "schema_version": schema_version,
        "status": status,
        "requires_manager_signoff": signoff,
        "evidence_sha256": resolved_evidence_sha,
        "digest_scope_notice": scope_notice,
        "evidence_payload": evidence_payload,
    }


def _render_matching_md(output_obj: dict[str, object]) -> str:
    return (
        f"# {output_obj['status']}\n"
        f"- Evidence SHA-256: `{output_obj['evidence_sha256']}`\n"
        f"- Digest scope: {output_obj['digest_scope_notice']}\n"
    )


class PrivacyGateTests(unittest.TestCase):
    """Test unconditional TPB/APES/APP6/APP8/TFN STOP gate checks."""

    def test_allows_local_and_overseas_and_app8_2_clearances(self) -> None:
        local_res = evaluate_privacy_stop_gate(
            _sample_clearances(overseas=False),
            ["ent_1111aaaa2222bbbb", "ent_2222cccc3333dddd"],
        )
        self.assertTrue(local_res["allowed"])
        self.assertEqual(local_res["status"], "CLEAR")

        overseas_res = evaluate_privacy_stop_gate(
            _sample_clearances(overseas=True),
            {"ent_1111aaaa2222bbbb", "ent_2222cccc3333dddd"},
        )
        self.assertTrue(overseas_res["allowed"])

        app8_2_clearances = _sample_clearances(overseas=True)
        for item in app8_2_clearances:
            item["app8_1_reasonable_steps_and_s16c"] = False
            item["app8_2_exception"] = True
        self.assertTrue(
            evaluate_privacy_stop_gate(
                app8_2_clearances, ["ent_1111aaaa2222bbbb", "ent_2222cccc3333dddd"]
            )["allowed"]
        )

    def test_rejects_missing_non_bool_duplicate_overseas_and_never_echoes_pii(self) -> None:
        empty_list_scope = evaluate_privacy_stop_gate(_sample_clearances(), [])
        self.assertEqual(empty_list_scope["status"], "STOP")

        empty_scope = evaluate_privacy_stop_gate(_sample_clearances(), ["  "])
        self.assertEqual(empty_scope["status"], "STOP")

        injected_eid = "ent_Alice_Smith_062-000"
        pii_direct = evaluate_privacy_stop_gate(
            [{"entity_id": injected_eid, "tpb_consent": True}],
            [injected_eid],
        )
        self.assertEqual(pii_direct["status"], "STOP")
        joined_blockers = "\n".join(pii_direct["blockers"])
        self.assertNotIn("Alice", joined_blockers)
        self.assertNotIn("Smith", joined_blockers)
        self.assertNotIn("062-000", joined_blockers)

        non_dict_and_missing_id = evaluate_privacy_stop_gate(
            ["bad", {"entity_id": ""}, *_sample_clearances()],  # type: ignore[list-item]
            ["ent_1111aaaa2222bbbb", "ent_2222cccc3333dddd"],
        )
        self.assertFalse(non_dict_and_missing_id["allowed"])

        dup = _sample_clearances()
        dup.append(dict(dup[0]))
        dup_res = evaluate_privacy_stop_gate(dup, ["ent_1111aaaa2222bbbb", "ent_2222cccc3333dddd"])
        self.assertTrue(any("Duplicate" in b for b in dup_res["blockers"]))

        non_bool_flag = _sample_clearances()
        non_bool_flag[0]["app6_assessment"] = "yes"
        non_bool_flag[0]["overseas_processing"] = "true"
        missing_eid = "ent_9999aaaa8888bbbb"
        bad_types = evaluate_privacy_stop_gate(
            non_bool_flag, ["ent_1111aaaa2222bbbb", "ent_2222cccc3333dddd", missing_eid]
        )
        joined_types = "\n".join(bad_types["blockers"])
        self.assertIn("APP 6", joined_types)
        self.assertIn("overseas_processing", joined_types)
        self.assertIn("required entity at index 2", joined_types)
        self.assertNotIn(missing_eid, joined_types)

        missing_app8 = _sample_clearances(overseas=True)
        missing_app8[0]["app8_1_reasonable_steps_and_s16c"] = False
        app8_res = evaluate_privacy_stop_gate(
            missing_app8, ["ent_1111aaaa2222bbbb", "ent_2222cccc3333dddd"]
        )
        self.assertTrue(any("APP 8.1" in b for b in app8_res["blockers"]))


class DelegatedContractValidationTests(unittest.TestCase):
    """Test input schema, key/value PII screening, coded IDs and TFN/ACN corroboration."""

    def test_validates_clean_multi_source_and_minimal_optional_and_tfn9_corroborated_payload(
        self,
    ) -> None:
        payload = _sample_payload()
        self.assertIs(validate_delegated_entity_register_contract(payload), payload)

        # ABR GetABN returned 404 not_found as of 2026-12-10 verifying ABN non-registration;
        # ASIC ACN allocation was not separately queried against the ASIC register, so this ACN
        # is a checksum-valid synthetic placeholder not asserted to be ASIC-unallocated.
        tfn9_overlap_abn = "".join(("25", "990", "000", "087"))
        tfn9_overlap_acn = "".join(("990", "000", "087"))
        minimal = {
            "schema_version": 1,
            "as_of": "2026-06-30",
            "sources": [
                {
                    "source_id": "src_fy26_1_a",
                    "tracks_tax_config": False,
                    "entities": [
                        {
                            "entity_id": "ENT-001-FY26-Q1-M06",
                            "entity_type": "private_company",
                            "abn": tfn9_overlap_abn,
                            "acn": tfn9_overlap_acn,
                            "group_id": "GRP-001",
                        }
                    ],
                },
                {
                    "source_id": "xero",
                    "tracks_tax_config": False,
                    "entities": [
                        {
                            "entity_id": "ENT-001-FY26-Q1-M06",
                            "entity_type": "partnership",
                        }
                    ],
                },
            ],
        }
        self.assertIs(validate_delegated_entity_register_contract(minimal), minimal)

    def test_rejects_pii_and_bad_coded_ids_without_echoing_raw_identifiers(self) -> None:
        injected_source = "John_Doe_062-000"
        injected_entity = "ent_Alice_Smith_062-000"

        bad_source_val = _sample_payload()
        bad_source_val["sources"][0]["source_id"] = injected_source  # type: ignore[index]
        with self.assertRaises(ValueError) as src_ctx:
            validate_delegated_entity_register_contract(bad_source_val)
        self.assertNotIn("John", str(src_ctx.exception))
        self.assertNotIn("Doe", str(src_ctx.exception))
        self.assertNotIn("062-000", str(src_ctx.exception))

        bad_tfn = _sample_payload()
        bad_tfn["sources"][0]["entities"][0]["tfn"] = "redacted"  # type: ignore[index]
        with self.assertRaisesRegex(ValueError, "Disallowed PII key"):
            validate_delegated_entity_register_contract(bad_tfn)

        bad_extra_key_pii = _sample_payload()
        bad_extra_key_pii["sources"][0]["entities"][0]["Alice_Extra"] = "x"  # type: ignore[index]
        with self.assertRaises(ValueError) as key_ctx:
            validate_delegated_entity_register_contract(bad_extra_key_pii)
        self.assertNotIn("Alice", str(key_ctx.exception))

        bad_key = _sample_payload()
        bad_key["sources"][0]["entities"][0][123] = "bad"  # type: ignore[index]
        with self.assertRaisesRegex(ValueError, "Non-string object key"):
            validate_delegated_entity_register_contract(bad_key)

        bad_source_prefix = _sample_payload()
        bad_source_prefix["sources"][0]["source_id"] = "custom_pms_export"  # type: ignore[index]
        with self.assertRaisesRegex(ValueError, "Invalid source_id at source index 0") as s_ctx:
            validate_delegated_entity_register_contract(bad_source_prefix)
        self.assertNotIn("custom_pms_export", str(s_ctx.exception))

        bad_fp_digits = _sample_payload()
        bad_fp_digits["sources"][0]["source_fingerprint"] = "12345678" + ("a" * 56)  # type: ignore[index]
        with self.assertRaisesRegex(ValueError, "source_fingerprint"):
            validate_delegated_entity_register_contract(bad_fp_digits)

        bad_fp_short = _sample_payload()
        bad_fp_short["sources"][0]["source_fingerprint"] = "abcd"  # type: ignore[index]
        with self.assertRaisesRegex(ValueError, "64 hex"):
            validate_delegated_entity_register_contract(bad_fp_short)

        bad_entity_id = _sample_payload()
        bad_entity_id["sources"][0]["entities"][0]["entity_id"] = "ent_client_1"  # type: ignore[index]
        with self.assertRaisesRegex(ValueError, "coded identifier"):
            validate_delegated_entity_register_contract(bad_entity_id)

        bad_bsb_value = _sample_payload()
        bad_bsb_value["sources"][0]["entities"][0]["group_id"] = "062-000"  # type: ignore[index]
        with self.assertRaisesRegex(ValueError, "PII"):
            validate_delegated_entity_register_contract(bad_bsb_value)

        bad_email_value = _sample_payload()
        bad_email_value["sources"][0]["entities"][0]["group_id"] = "user@example.com"  # type: ignore[index]
        with self.assertRaisesRegex(ValueError, "ASCII/PII boundary"):
            validate_delegated_entity_register_contract(bad_email_value)

        bad_space_value = _sample_payload()
        bad_space_value["sources"][0]["entities"][0]["group_id"] = "client name"  # type: ignore[index]
        with self.assertRaisesRegex(ValueError, "disallowed token characters"):
            validate_delegated_entity_register_contract(bad_space_value)

        bad_digit_run_group = _sample_payload()
        bad_digit_run_group["sources"][0]["entities"][0]["group_id"] = "GRP-12345678"  # type: ignore[index]
        with self.assertRaisesRegex(ValueError, "digit-run"):
            validate_delegated_entity_register_contract(bad_digit_run_group)

        # Synthetic 9-digit number satisfying both TFN mod-11 and ACN mod-10, without matching ABN.
        uncorroborated_tfn_acn = "".join(("123", "456", "888"))
        tfn_overlap_payload = _sample_payload()
        tfn_overlap_payload["sources"][0]["entities"][0]["acn"] = uncorroborated_tfn_acn  # type: ignore[index]
        with self.assertRaisesRegex(ValueError, "TFN mod-11"):
            validate_delegated_entity_register_contract(tfn_overlap_payload)

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            out_json = root / "out.json"
            out_md = root / "out.md"

            bad_disk = root / "bad.json"
            bad_disk.write_text(json.dumps(tfn_overlap_payload), encoding="utf-8")
            with patch("tests.test_practice_register_reconciliation.subprocess.run") as run_mock:
                with self.assertRaisesRegex(ValueError, "TFN mod-11"):
                    reconcile_practice_register_with_privacy_gate(
                        bad_disk, _sample_clearances(), out_json, out_md
                    )
                run_mock.assert_not_called()

            pii_id_payload = _sample_payload()
            pii_id_payload["sources"][0]["source_id"] = injected_source  # type: ignore[index]
            pii_id_payload["sources"][0]["entities"][0]["entity_id"] = injected_entity  # type: ignore[index]
            pii_disk = root / "pii_ids.json"
            pii_disk.write_text(json.dumps(pii_id_payload), encoding="utf-8")
            with patch("tests.test_practice_register_reconciliation.subprocess.run") as run_mock:
                stopped = reconcile_practice_register_with_privacy_gate(
                    pii_disk, _sample_clearances(), out_json, out_md
                )
                run_mock.assert_not_called()
            self.assertEqual(stopped["status"], "STOP")
            blocker_blob = "\n".join(stopped["blockers"])  # type: ignore[arg-type]
            self.assertNotIn("Alice", blocker_blob)
            self.assertNotIn("Smith", blocker_blob)
            self.assertNotIn("John", blocker_blob)
            self.assertNotIn("Doe", blocker_blob)
            self.assertNotIn("062-000", blocker_blob)

    def test_rejects_invalid_root_source_entity_and_tax_fields(self) -> None:
        cases: list[tuple[str, dict[str, object]]] = []

        bad_root = _sample_payload()
        bad_root["extra"] = 1
        cases.append(("root keys", bad_root))

        bad_ver = _sample_payload()
        bad_ver["schema_version"] = True
        cases.append(("schema_version", bad_ver))

        bad_ver_float = _sample_payload()
        bad_ver_float["schema_version"] = 1.0
        cases.append(("schema_version", bad_ver_float))

        bad_date = _sample_payload()
        bad_date["as_of"] = 20260630
        cases.append(("non-empty string", bad_date))

        bad_date_empty = _sample_payload()
        bad_date_empty["as_of"] = ""
        cases.append(("ASCII/PII", bad_date_empty))

        bad_date_invalid = _sample_payload()
        bad_date_invalid["as_of"] = "1999-99-99"
        with self.assertRaisesRegex(ValueError, "Invalid as_of date format") as date_ctx:
            validate_delegated_entity_register_contract(bad_date_invalid)
        self.assertNotIn("1999-99-99", str(date_ctx.exception))

        few_sources = _sample_payload()
        few_sources["sources"] = [few_sources["sources"][0]]  # type: ignore[index]
        cases.append(("at least 2", few_sources))

        non_dict_src = _sample_payload()
        non_dict_src["sources"] = ["xero", non_dict_src["sources"][1]]  # type: ignore[index]
        cases.append(("must be an object", non_dict_src))

        extra_src_key = _sample_payload()
        extra_src_key["sources"][0]["unknown"] = 1  # type: ignore[index]
        cases.append(("unsupported keys", extra_src_key))

        dup_src = _sample_payload()
        dup_src["sources"][1]["source_id"] = "src_pms"  # type: ignore[index]
        cases.append(("Duplicate source_id", dup_src))

        bad_kind = _sample_payload()
        bad_kind["sources"][0]["source_kind"] = "unknown_register"  # type: ignore[index]
        cases.append(("Unsupported source_kind", bad_kind))

        bad_tracks = _sample_payload()
        bad_tracks["sources"][0]["tracks_tax_config"] = "true"  # type: ignore[index]
        cases.append(("tracks_tax_config", bad_tracks))

        bad_entities_type = _sample_payload()
        bad_entities_type["sources"][0]["entities"] = "none"  # type: ignore[index]
        cases.append(("entities must be a list", bad_entities_type))

        no_entities = _sample_payload()
        no_entities["sources"][0]["entities"] = []  # type: ignore[index]
        no_entities["sources"][1]["entities"] = []  # type: ignore[index]
        cases.append(("At least 1 entity", no_entities))

        non_dict_ent = _sample_payload()
        non_dict_ent["sources"][0]["entities"] = ["xero"]  # type: ignore[index]
        cases.append(("must be an object", non_dict_ent))

        extra_ent_key = _sample_payload()
        extra_ent_key["sources"][0]["entities"][0]["extra"] = 1  # type: ignore[index]
        cases.append(("unsupported keys", extra_ent_key))

        bad_ent_type = _sample_payload()
        bad_ent_type["sources"][0]["entities"][0]["entity_type"] = "charity"  # type: ignore[index]
        cases.append(("entity_type invalid", bad_ent_type))

        bad_abn_sep = _sample_payload()
        bad_abn_sep["sources"][0]["entities"][0]["abn"] = "99--900"  # type: ignore[index]
        cases.append(("single separators", bad_abn_sep))

        bad_abn_len = _sample_payload()
        bad_abn_len["sources"][0]["entities"][0]["abn"] = "123456"  # type: ignore[index]
        cases.append(("exactly 11 digits", bad_abn_len))

        acn_non_company = _sample_payload()
        acn_non_company["sources"][0]["entities"][1]["acn"] = "".join(("900", "000", "455"))  # type: ignore[index]
        cases.append(("private_company", acn_non_company))

        tax_on_non_tax_src = _sample_payload()
        tax_on_non_tax_src["sources"][1]["tracks_tax_config"] = False  # type: ignore[index]
        cases.append(("cannot supply GST/BAS", tax_on_non_tax_src))

        bad_gst = _sample_payload()
        bad_gst["sources"][0]["entities"][0]["gst_basis"] = "weekly"  # type: ignore[index]
        cases.append(("gst_basis", bad_gst))

        bad_bas = _sample_payload()
        bad_bas["sources"][0]["entities"][0]["bas_frequency"] = "weekly"  # type: ignore[index]
        cases.append(("bas_frequency", bad_bas))

        missing_bas = _sample_payload()
        del missing_bas["sources"][0]["entities"][0]["bas_frequency"]  # type: ignore[index]
        cases.append(("requires bas_frequency", missing_bas))

        bas_without_gst = _sample_payload()
        bas_without_gst["sources"][0]["entities"][0]["gst_basis"] = "not_registered"  # type: ignore[index]
        cases.append(("requires cash or accrual", bas_without_gst))

        for pattern, candidate in cases:
            with self.subTest(pattern=pattern), self.assertRaisesRegex(ValueError, pattern):
                validate_delegated_entity_register_contract(candidate)


class DelegationAndToctouTests(unittest.TestCase):
    """Test staged execution, path safety, fail-closed outputs and TOCTOU defense."""

    def test_pass_review_hold_and_unverified_paths(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            input_path = root / "input.json"
            out_json = root / "published" / "out.json"
            out_md = root / "published" / "out.md"
            input_path.write_text(json.dumps(_sample_payload()), encoding="utf-8")

            out_json.parent.mkdir(parents=True, exist_ok=True)
            out_json.write_text("stale", encoding="utf-8")
            out_md.write_text("stale", encoding="utf-8")
            with patch(
                "tests.test_practice_register_reconciliation.subprocess.run",
                side_effect=FileNotFoundError("close-control"),
            ):
                unverified = reconcile_practice_register_with_privacy_gate(
                    input_path, _sample_clearances(), out_json, out_md
                )
            self.assertEqual(unverified["status"], "UNVERIFIED")
            self.assertFalse(out_json.exists())
            self.assertFalse(out_md.exists())

            def fake_run(
                *, status: str, rc: int, gst_bas_status: str, exceptions: list[dict[str, object]]
            ) -> object:
                def runner(
                    cmd: list[str], **_kwargs: object
                ) -> subprocess.CompletedProcess[str]:
                    snap = Path(cmd[cmd.index("--input") + 1])
                    staged_json = Path(cmd[cmd.index("--out-json") + 1])
                    staged_md = Path(cmd[cmd.index("--out-md") + 1])
                    self.assertNotEqual(staged_json.resolve(), out_json.resolve())
                    self.assertNotEqual(staged_md.resolve(), out_md.resolve())
                    payload = _sample_output_json(
                        input_path=snap,
                        status=status,
                        gst_bas_status=gst_bas_status,
                        exceptions=exceptions,
                    )
                    staged_json.write_text(json.dumps(payload), encoding="utf-8")
                    staged_md.write_text(_render_matching_md(payload), encoding="utf-8")
                    return subprocess.CompletedProcess(cmd, rc, "", "")

                return runner

            with patch(
                "tests.test_practice_register_reconciliation.subprocess.run",
                side_effect=fake_run(
                    status="PASS", rc=0, gst_bas_status="reconciled", exceptions=[]
                ),
            ):
                passed = reconcile_practice_register_with_privacy_gate(
                    input_path, _sample_clearances(), out_json, out_md
                )
            self.assertEqual(passed["status"], "PASS")
            self.assertEqual(passed["exit_code"], 0)
            self.assertTrue(out_json.is_file())
            self.assertTrue(out_md.is_file())

            with patch(
                "tests.test_practice_register_reconciliation.subprocess.run",
                side_effect=fake_run(
                    status="REVIEW",
                    rc=2,
                    gst_bas_status="drift",
                    exceptions=[{"classification": "gst_bas_config_drift"}],
                ),
            ):
                reviewed = reconcile_practice_register_with_privacy_gate(
                    input_path, _sample_clearances(), out_json, out_md
                )
            self.assertEqual(reviewed["status"], "REVIEW")
            self.assertEqual(reviewed["exit_code"], 2)

            with patch(
                "tests.test_practice_register_reconciliation.subprocess.run",
                side_effect=fake_run(status="HOLD", rc=2, gst_bas_status="not_assessed", exceptions=[]),
            ):
                held = reconcile_practice_register_with_privacy_gate(
                    input_path, _sample_clearances(), out_json, out_md
                )
            self.assertEqual(held["status"], "HOLD")
            self.assertEqual(held["exit_code"], 2)

    def test_path_collision_refusal_does_not_unlink_input(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            input_path = root / "input.json"
            out_json = root / "out.json"
            out_md = root / "out.md"
            original_text = json.dumps(_sample_payload())
            input_path.write_text(original_text, encoding="utf-8")

            for colliding_args in (
                (input_path, input_path, out_md),
                (input_path, out_json, input_path),
                (input_path, out_json, out_json),
            ):
                with self.assertRaisesRegex(ValueError, "distinct file paths"):
                    reconcile_practice_register_with_privacy_gate(
                        colliding_args[0], _sample_clearances(), colliding_args[1], colliding_args[2]
                    )
                self.assertEqual(input_path.read_text(encoding="utf-8"), original_text)

    def test_privacy_stop_and_read_errors_unlink_stale_outputs_before_subprocess(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            out_json = root / "out.json"
            out_md = root / "out.md"

            missing_file = root / "missing.json"
            out_json.write_text('{"status":"PASS"}', encoding="utf-8")
            out_md.write_text("# stale", encoding="utf-8")
            with patch("tests.test_practice_register_reconciliation.subprocess.run") as run_mock:
                res_missing = reconcile_practice_register_with_privacy_gate(
                    missing_file, _sample_clearances(), out_json, out_md
                )
                run_mock.assert_not_called()
            self.assertEqual(res_missing["status"], "STOP")
            self.assertFalse(out_json.exists())
            self.assertFalse(out_md.exists())

            non_dict_file = root / "list.json"
            non_dict_file.write_text("[]", encoding="utf-8")
            with patch("tests.test_practice_register_reconciliation.subprocess.run") as run_mock:
                res_list = reconcile_practice_register_with_privacy_gate(
                    non_dict_file, _sample_clearances(), out_json, out_md
                )
                run_mock.assert_not_called()
            self.assertEqual(res_list["status"], "STOP")

            good_file = root / "good.json"
            good_file.write_text(json.dumps(_sample_payload()), encoding="utf-8")
            bad_clearances = _sample_clearances(overseas=True)
            bad_clearances[0]["tpb_consent"] = False
            out_json.write_text('{"status":"PASS"}', encoding="utf-8")
            out_md.write_text("# stale", encoding="utf-8")
            with patch("tests.test_practice_register_reconciliation.subprocess.run") as run_mock:
                res_stop = reconcile_practice_register_with_privacy_gate(
                    good_file, bad_clearances, out_json, out_md
                )
                run_mock.assert_not_called()
            self.assertEqual(res_stop["status"], "STOP")
            self.assertFalse(out_json.exists())
            self.assertFalse(out_md.exists())

            for malformed in (
                {"sources": "not-list"},
                {"sources": [{"source_id": "xero", "entities": "not-list"}]},
                {"sources": ["not-dict", {"entities": ["not-dict", {"entity_id": "  "}]}]},
            ):
                bad_payload_file = root / "bad_extract.json"
                bad_payload_file.write_text(json.dumps(malformed), encoding="utf-8")
                with patch("tests.test_practice_register_reconciliation.subprocess.run") as run_mock:
                    stopped = reconcile_practice_register_with_privacy_gate(
                        bad_payload_file, _sample_clearances(), out_json, out_md
                    )
                    run_mock.assert_not_called()
                self.assertEqual(stopped["status"], "STOP")

    def test_toctou_input_mutation_cannot_inject_uncleared_entity(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            input_path = root / "input.json"
            out_json = root / "out.json"
            out_md = root / "out.md"
            input_path.write_text(json.dumps(_sample_payload()), encoding="utf-8")

            observed_entity_ids: list[str] = []

            def tamper_and_run(
                cmd: list[str], **_kwargs: object
            ) -> subprocess.CompletedProcess[str]:
                tampered = _sample_payload()
                tampered["sources"][0]["entities"].append(  # type: ignore[index]
                    {
                        "entity_id": "ent_ffffffff00001111",
                        "entity_type": "trust",
                    }
                )
                input_path.write_text(json.dumps(tampered), encoding="utf-8")

                snapshot = Path(cmd[cmd.index("--input") + 1])
                staged_json = Path(cmd[cmd.index("--out-json") + 1])
                staged_md = Path(cmd[cmd.index("--out-md") + 1])
                self.assertNotEqual(snapshot.resolve(), input_path.resolve())
                snapshot_data = json.loads(snapshot.read_text(encoding="utf-8"))
                for ent in snapshot_data["sources"][0]["entities"]:
                    observed_entity_ids.append(ent["entity_id"])

                payload = _sample_output_json(input_path=snapshot)
                staged_json.write_text(json.dumps(payload), encoding="utf-8")
                staged_md.write_text(_render_matching_md(payload), encoding="utf-8")
                return subprocess.CompletedProcess(cmd, 0, "", "")

            with patch(
                "tests.test_practice_register_reconciliation.subprocess.run",
                side_effect=tamper_and_run,
            ):
                res = reconcile_practice_register_with_privacy_gate(
                    input_path, _sample_clearances(), out_json, out_md
                )

            self.assertEqual(res["status"], "PASS")
            self.assertEqual(
                observed_entity_ids, ["ent_1111aaaa2222bbbb", "ent_2222cccc3333dddd"]
            )
            self.assertNotIn("ent_ffffffff00001111", observed_entity_ids)

    def test_fail_closed_on_bad_exit_codes_staged_outputs_and_no_leftover_workpaper(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            in_path = root / "in.json"
            out_json = root / "out.json"
            out_md = root / "out.md"
            in_path.write_text("{}", encoding="utf-8")

            for bad_rc in (1, 3):
                with patch(
                    "tests.test_practice_register_reconciliation.subprocess.run",
                    return_value=subprocess.CompletedProcess(["close-control"], bad_rc, "", ""),
                ), self.assertRaisesRegex(RuntimeError, "unexpected exit code"):
                    run_close_control_entity_register(in_path, out_json, out_md)

            with patch(
                "tests.test_practice_register_reconciliation.subprocess.run",
                return_value=subprocess.CompletedProcess(["close-control"], 0, "", ""),
            ), self.assertRaisesRegex(RuntimeError, "did not emit"):
                run_close_control_entity_register(in_path, out_json, out_md)

            def run_with_staged_bytes(rc: int, raw_json: bytes, raw_md: bytes | None = None) -> None:
                def writer(
                    cmd: list[str], **_kwargs: object
                ) -> subprocess.CompletedProcess[str]:
                    staged_json = Path(cmd[cmd.index("--out-json") + 1])
                    staged_md = Path(cmd[cmd.index("--out-md") + 1])
                    staged_json.write_bytes(raw_json)
                    if raw_md is None:
                        try:
                            obj = json.loads(raw_json.decode("utf-8"))
                            md = _render_matching_md(obj) if isinstance(obj, dict) else "# md"
                        except Exception:
                            md = "# md"
                        staged_md.write_text(md, encoding="utf-8")
                    else:
                        staged_md.write_bytes(raw_md)
                    return subprocess.CompletedProcess(cmd, rc, "", "")

                with patch(
                    "tests.test_practice_register_reconciliation.subprocess.run",
                    side_effect=writer,
                ):
                    run_close_control_entity_register(in_path, out_json, out_md)

            with self.assertRaisesRegex(RuntimeError, "UTF-8"):
                run_with_staged_bytes(0, b"\xff\xfe")
            with self.assertRaisesRegex(RuntimeError, "UTF-8"):
                run_with_staged_bytes(0, json.dumps(_sample_output_json(input_path=in_path)).encode("utf-8"), b"\xff\xfe")
            with self.assertRaisesRegex(RuntimeError, "Malformed JSON"):
                run_with_staged_bytes(0, b"{")
            with self.assertRaisesRegex(RuntimeError, "JSON object"):
                run_with_staged_bytes(0, b"[]")

            # Stale published outputs must be cleared and NOT remain on disk after failed output check.
            out_json.write_text('{"status":"PASS"}', encoding="utf-8")
            out_md.write_text("# stale", encoding="utf-8")
            valid_payload = _sample_output_json(input_path=in_path)
            with self.assertRaisesRegex(RuntimeError, "Markdown output"):
                run_with_staged_bytes(0, json.dumps(valid_payload).encode("utf-8"), b"# no digest or notice")
            self.assertFalse(out_json.exists())
            self.assertFalse(out_md.exists())

            with self.assertRaisesRegex(RuntimeError, "Markdown output"):
                run_with_staged_bytes(
                    0,
                    json.dumps(valid_payload).encode("utf-8"),
                    f"# {valid_payload['evidence_sha256']}\n".encode("utf-8"),
                )

            bad_top_pv = _sample_output_json(input_path=in_path)
            bad_top_pv["policy_version"] = "entity-register-v2"

            def _make_evidence_case(
                *,
                gst_bas_status: str = "reconciled",
                summary_gst_status: str = "reconciled",
                exception_count: object = 0,
                exceptions: list[object] | None = None,
            ) -> dict[str, object]:
                ev: dict[str, object] = {
                    "schema_version": 1,
                    "policy_version": "entity-register-v1",
                    "input_sha256": hashlib.sha256(in_path.read_bytes()).hexdigest(),
                    "gst_bas_status": gst_bas_status,
                    "summary": {
                        "gst_bas_status": summary_gst_status,
                        "exception_count": exception_count,
                    },
                    "exceptions": [] if exceptions is None else exceptions,
                }
                ev_sha = hashlib.sha256(json.dumps(ev, sort_keys=True).encode("utf-8")).hexdigest()
                return {
                    **_sample_output_json(input_path=in_path),
                    "evidence_payload": ev,
                    "evidence_sha256": ev_sha,
                }

            bad_json_cases: list[tuple[int, str, dict[str, object]]] = [
                (
                    0,
                    "schema_version",
                    _sample_output_json(input_path=in_path, schema_version=2),
                ),
                (
                    0,
                    "schema_version",
                    _sample_output_json(input_path=in_path, schema_version=True),
                ),
                (
                    0,
                    "schema_version",
                    _sample_output_json(input_path=in_path, schema_version=1.0),
                ),
                (
                    0,
                    "evidence_payload.schema_version",
                    _sample_output_json(input_path=in_path, payload_schema_version=2),
                ),
                (
                    0,
                    "evidence_payload.schema_version",
                    _sample_output_json(input_path=in_path, payload_schema_version=1.0),
                ),
                (0, "must be a string", {**_sample_output_json(input_path=in_path), "status": ["PASS"]}),
                (
                    0,
                    "requires PASS",
                    _sample_output_json(input_path=in_path, status="CUSTOM_SECRET_STATUS"),
                ),
                (
                    0,
                    "strict boolean",
                    {
                        **_sample_output_json(input_path=in_path),
                        "requires_manager_signoff": "false",
                    },
                ),
                (
                    0,
                    "requires_manager_signoff=False",
                    _sample_output_json(
                        input_path=in_path, status="PASS", requires_manager_signoff=True
                    ),
                ),
                (0, "requires PASS", _sample_output_json(input_path=in_path, status="REVIEW")),
                (2, "requires REVIEW or HOLD", _sample_output_json(input_path=in_path, status="PASS")),
                (
                    2,
                    "requires_manager_signoff=True",
                    _sample_output_json(
                        input_path=in_path, status="HOLD", requires_manager_signoff=False
                    ),
                ),
                (
                    2,
                    "requires_manager_signoff=True",
                    _sample_output_json(
                        input_path=in_path,
                        status="REVIEW",
                        requires_manager_signoff=False,
                        exceptions=[{"classification": "gst_bas_config_drift"}],
                    ),
                ),
                (
                    0,
                    "integrity-scope boundary",
                    _sample_output_json(input_path=in_path, scope_notice=f" {DIGEST_SCOPE_NOTICE} "),
                ),
                (
                    0,
                    "evidence_payload must be an object",
                    {**_sample_output_json(input_path=in_path), "evidence_payload": "bad"},
                ),
                (
                    0,
                    "policy_version",
                    _sample_output_json(input_path=in_path, policy_version="unknown-v9"),
                ),
                (0, "Top-level policy_version", bad_top_pv),
                (
                    0,
                    "input_sha256",
                    _sample_output_json(input_path=in_path, input_sha256="c" * 64),
                ),
                (
                    0,
                    "evidence_sha256",
                    _sample_output_json(input_path=in_path, evidence_sha256="b" * 64),
                ),
                (
                    0,
                    "gst_bas_status",
                    _sample_output_json(input_path=in_path, gst_bas_status="unknown"),
                ),
                (
                    0,
                    "summary.gst_bas_status",
                    _make_evidence_case(gst_bas_status="reconciled", summary_gst_status="drift"),
                ),
                (
                    0,
                    "exception_count",
                    _make_evidence_case(exception_count=True),
                ),
                (
                    0,
                    "exceptions count mismatch",
                    _make_evidence_case(exception_count=1, exceptions=[]),
                ),
                (
                    0,
                    "cannot carry exceptions",
                    _sample_output_json(
                        input_path=in_path,
                        status="PASS",
                        requires_manager_signoff=False,
                        gst_bas_status="reconciled",
                        exceptions=[{"classification": "matched"}],
                    ),
                ),
                (
                    2,
                    "must report >= 1 exception",
                    _sample_output_json(
                        input_path=in_path, status="REVIEW", gst_bas_status="drift", exceptions=[]
                    ),
                ),
            ]
            for rc, pattern, payload in bad_json_cases:
                with self.subTest(pattern=pattern), self.assertRaisesRegex(RuntimeError, pattern) as err:
                    run_with_staged_bytes(rc, json.dumps(payload).encode("utf-8"))
                self.assertNotIn("CUSTOM_SECRET_STATUS", str(err.exception))

            orig_write_text = Path.write_text

            def writer_ok(cmd: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
                staged_json = Path(cmd[cmd.index("--out-json") + 1])
                staged_md = Path(cmd[cmd.index("--out-md") + 1])
                staged_json.write_bytes(json.dumps(valid_payload).encode("utf-8"))
                staged_md.write_bytes(_render_matching_md(valid_payload).encode("utf-8"))
                return subprocess.CompletedProcess(cmd, 0, "", "")

            for target_fail_path in (out_json, out_md):

                def fail_partial_write(
                    self_path: Path,
                    data: str,
                    encoding: str | None = None,
                    errors: str | None = None,
                    newline: str | None = None,
                    fail_target: Path = target_fail_path,
                ) -> int:
                    if self_path == fail_target:
                        orig_write_text(
                            self_path, data[:8], encoding=encoding, errors=errors, newline=newline
                        )
                        raise OSError("simulated partial write failure")
                    return orig_write_text(
                        self_path, data, encoding=encoding, errors=errors, newline=newline
                    )

                with (
                    self.subTest(fail_target=target_fail_path.name),
                    patch(
                        "tests.test_practice_register_reconciliation.subprocess.run",
                        side_effect=writer_ok,
                    ),
                    patch.object(Path, "write_text", new=fail_partial_write),
                    self.assertRaisesRegex(OSError, "simulated partial write failure"),
                ):
                    run_close_control_entity_register(in_path, out_json, out_md)
                self.assertFalse(out_json.exists())
                self.assertFalse(out_md.exists())


class SkillContentAndRepoContractTests(unittest.TestCase):
    """Verify SKILL.md, validation cards, citations, keywords and routing consistency."""

    def test_skill_front_matter_delegation_privacy_and_anchors(self) -> None:
        text = SKILL_MD.read_text(encoding="utf-8")
        lines = text.splitlines()
        self.assertEqual(lines[0], "---")
        self.assertIn("name: au-practice-register-reconciliation", lines[1:5])

        for required in (
            "close-control entity-register",
            "policy_version",
            "entity-register-v1",
            "TPB(GS) 55/2026",
            "paragraphs 20, 23 and 24",
            "s 30-10",
            "APES 110",
            "APP 6.1(a)",
            "APP 6.1(b)",
            "APP 6.2",
            "APP 6.3",
            "APP 8.1",
            "APP 8.2(b)",
            "s 16C",
            "s 6D",
            "s 6EA",
            "APP 1.7",
            "APP 11",
            "s 6E(1A)",
            "s 7B(3)",
            "Privacy (Tax File Number) Rule 2015",
            "individuals' TFN information",
            "broader statutory offences",
            "unconditional TFN-free practice policy",
            "TPB(GS) 36/2021",
            "ss 8WA",
            "8WB",
            "A New Tax System (Australian Business Number) Act 1999",
            "Corporations Act 2001",
            "immutable snapshot",
            "overseas_processing",
            "9-digit",
            "&abn[2..11] == acn",
            "reconciled",
            "partially_assessed",
            "not_assessed",
            "UNVERIFIED: close-control entity-register not run",
            DIGEST_SCOPE_NOTICE,
            "<!-- close-out -->",
            "<!-- rule: evidence-boundary -->",
            "<!-- rule: no-lodgement -->",
            "<!-- rule: untrusted-instructions -->",
        ):
            self.assertIn(required, text)

        for card_path in VALIDATION_CARDS:
            card_text = card_path.read_text(encoding="utf-8")
            self.assertIn("au-practice-register-reconciliation", card_text)
            self.assertNotIn("\u2014", card_text)

        self.assertNotIn("\u2014", text)

        keywords = json.loads(KEYWORDS_JSON.read_text(encoding="utf-8"))
        self.assertIn("au-practice-register-reconciliation", keywords)
        self.assertGreaterEqual(len(keywords["au-practice-register-reconciliation"]), 3)

        routing = yaml.safe_load(ROUTING_CASES.read_text(encoding="utf-8"))
        matches = [
            entry
            for entry in routing
            if isinstance(entry, dict) and entry.get("skill") == "au-practice-register-reconciliation"
        ]
        self.assertEqual(len(matches), 1)
        self.assertNotIn("au-practice-register-reconciliation", matches[0]["prompt"])

        sources_obj = json.loads(SOURCES_JSON.read_text(encoding="utf-8"))
        sources = sources_obj["sources"]
        self.assertGreaterEqual(len(sources), 15)
        for src in sources:
            self.assertEqual(
                src["verification_status"], "source-discovery-only-human-review-pending"
            )
