# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Behavioral and safety-boundary tests for au-xero-mcp-safety-guardrails."""

from __future__ import annotations

import json
import re
import unittest
from pathlib import Path

from skill_prose import (
    DO_NOT,
    ISO_DATE,
    NOT,
    PENDING,
    PENDING_FACT,
    SkillProseAssertions,
    card_section,
    records,
    section,
    skill_text,
    workflow_step,
)
from test_skill_figures import DOLLAR_PLACEHOLDER
from test_skill_metadata import DESCRIPTION_LIMIT, NO_READ_NO_ECHO, front_matter

REPOSITORY = Path(__file__).resolve().parents[1]
SKILL = "au-xero-mcp-safety-guardrails"
CARD_SCOPES = "au-xero-mcp-safety-guardrails-scopes-and-tenant-gate"
CARD_WRITE = "au-xero-mcp-safety-guardrails-write-block-and-rollback"


class XeroMcpSafetyGuardrailsTests(SkillProseAssertions, unittest.TestCase):
    def test_front_matter_keywords_and_zero_dollar_placeholder(self) -> None:
        meta = front_matter(REPOSITORY / ".claude" / "skills" / SKILL / "SKILL.md")
        self.assertEqual(meta["name"], SKILL)
        self.assertLessEqual(len(meta["description"]), DESCRIPTION_LIMIT)
        keywords = json.loads((REPOSITORY / "hooks" / "skill-keywords.json").read_text(encoding="utf-8"))
        self.assertIn(SKILL, keywords)
        self.assertIsNone(DOLLAR_PLACEHOLDER.search(skill_text(SKILL)))

    def test_step1_pre_connection_privacy_tfn_and_credential_gates(self) -> None:
        step1 = workflow_step(SKILL, 1)
        self.assertIn(NO_READ_NO_ECHO, step1)
        for token in (
            "TPB(GS) 55/2026",
            "Code item 6",
            "APES 110",
            "10 December 2026",
            "APP 1.7",
            "APP 8.1",
            "s 16C",
            "APP 11.1",
            "APP 11.2(c)",
            "APP 11.2(d)",
            "s 30",
            "Rules 8 to 12",
            "TPB(GS) 36/2021",
            "ss 8WA",
            "PKCE",
        ):
            self.assertIn(token, step1)
        self.assert_sentence(
            step1,
            r"\bbefore connecting to Xero or exposing identifiable ledger records\b",
        )
        self.assert_sentence(
            step1,
            r"\bfirm-level signed-consent policy\b",
            r"\bunderlying statutory permission requirements\b",
            r"\bs 30-10\b",
        )
        self.assert_sentence(
            step1,
            r"\btax-agent confidentiality duties separate from the \*Privacy Act 1988\* APPs\b",
            r"\bstatutory permission tests and exceptions\b",
        )
        self.assert_sentence(
            step1,
            r"\bAPP 8\.1`? reasonable steps\b",
            r"\bs 16C`? of the \*Privacy Act 1988\* accountability\b",
            r"\bdestination notification alone\b",
            r"\bis insufficient\b",
        )
        self.assert_sentence(
            step1,
            r"\bexternal third-party AI disclosure duties\b",
            r"\binternal first-party practice software\b",
        )
        self.assert_sentence(
            step1,
            r"\bupstream filtering or redaction\b",
            r"\breach the AI context\b",
            DO_NOT + r"rely on downstream prompt redaction\b",
            DO_NOT + r"pass Tax File Numbers\b",
            r"\bpayroll employee bank details\b",
            r"\bdates of birth\b",
        )

    def test_step2_separates_granted_scopes_from_enabled_writes_and_requires_programmatic_lock(self) -> None:
        step2 = workflow_step(SKILL, 2)
        for token in (
            "Plane 1 (`granted_oauth_scopes`)",
            "Plane 2 (`write_workflows_enabled`)",
            "additive across consents",
            "XERO_DEFAULT_AUTH_SCOPES_V1",
            "CreateTools",
            "UpdateTools",
            "DeleteTools",
            "approve-payroll-timesheet",
            "delete-payroll-timesheet",
            "authorise_invoice",
            "void_invoice",
            "create_payment",
            "programmatic_enforcement_layer: UNVERIFIED",
        ):
            self.assertIn(token, step2)
        self.assert_sentence(
            step2,
            r"\bRequested permissions alone\b",
            NOT + r"establish enabled writes\b",
            r"\bprompt instructions\b",
            NOT + r"enforce read-only execution\b",
        )
        self.assert_sentence(
            step2,
            r"\bRead-only execution MUST be enforced \*\*programmatically\*\*",
            r"\brequiring \*\*both\*\* technical hard boundaries\b",
            r"\bnever either alone\b",
            r"\brestricted read-only OAuth `\.read` scopes backed by token revocation\b",
            r"\bprogrammatic server-side or MCP-gateway read-only tool allowlist\b",
        )
        self.assert_sentence(
            step2,
            r"\bIf \*\*either\*\* restricted OAuth `\.read` scopes\b",
            r"\bprogrammatic_enforcement_layer: UNVERIFIED\b",
            r"\bSTOP\b",
            r"\bwrite_workflows_enabled: BLOCKED\b",
        )
        self.assert_sentence(
            step2,
            r"\bDRAFT`? bills/invoices/journals in Xero is still an API \*\*write\*\*",
            NOT + r"read-only\b",
        )

    def test_step3_and_step4_tenant_isolation_draft_default_and_prohibited_actions(self) -> None:
        step3 = workflow_step(SKILL, 3)
        self.assertIn("get_connected_tenants", step3)
        self.assertIn("list-organisation-details", step3)
        self.assertIn("tenants[0].tenantId", step3)
        self.assert_sentence(step3, DO_NOT + r"assume index `0` is the target client\b")
        self.assert_sentence(
            step3,
            r"\bmismatches the engagement letter\b",
            r"\bUNVERIFIED: tenant mismatch\b",
            r"\bSTOP\b",
        )
        self.assert_sentence(
            step3,
            r"\bpre-read organisation checks alone do not guarantee subsequent requests stay on the verified tenant\b",
            r"\bmid-session tenant switching\b",
        )
        self.assert_sentence(
            step3,
            r"\bexplicit server-side tenant binding on every request\b",
            r"\brejecting any missing, changed or unverifiable tenant context fail closed\b",
            r"\bUNVERIFIED: tenant binding failed\b",
        )

        step4 = workflow_step(SKILL, 4)
        for token in (
            "xero-exports",
            "reconstruction",
            "draft-only default",
            "DRAFT",
            "POSTED",
            "authorise_invoice",
            "void_invoice",
            "create_payment",
            "approve-payroll-timesheet",
            "delete-payroll-timesheet",
            "autonomous ATO lodgement",
        ):
            self.assertIn(token, step4)
        self.assert_sentence(
            step4,
            r"\bblocking attempted `DRAFT` mutations\b",
            r"\bexplicit human practitioner approval\b",
        )

    def test_step5_audit_logging_and_rollback_hygiene(self) -> None:
        step5 = workflow_step(SKILL, 5)
        for token in (
            "^ent_[0-9a-f]{16,64}$",
            "granted_oauth_scopes",
            "programmatic_enforcement_layer",
            "write_workflows_enabled",
            "revoke the OAuth token / disconnect the app in Xero",
            "History & Notes",
        ):
            self.assertIn(token, step5)
        self.assert_sentence(
            step5,
            DO_NOT + r"execute automated compensating `void` or `delete` MCP calls\b",
        )

    def test_handoff_boundaries_and_validation_cards(self) -> None:
        handoff = section(SKILL, "Hand-off and checks")
        for token in (
            "<!-- close-out -->",
            "`granted_oauth_scopes` & `oauth_scope_evidence`",
            "`exposed_mcp_tools` & `write_workflows_enabled`",
            "`programmatic_enforcement_layer`",
            "`verified_tenant_id` & `verified_entity_name`",
        ):
            self.assertIn(token, handoff)
        self.assertIn("<!-- rule: evidence-boundary -->", section(SKILL, "Source and review boundary"))
        self.assertIn("<!-- rule: no-lodgement -->", section(SKILL, "Source and review boundary"))
        self.assertIn("<!-- rule: untrusted-instructions -->", section(SKILL, "Source and review boundary"))
        self.assertTrue(re.search(r"Human review pending:", section(SKILL, "Source and review boundary")))

        c1_req = card_section(CARD_SCOPES, "Required checks")
        c1_must = card_section(CARD_SCOPES, "Must not do")
        for tok in (
            "Plane 1 (`granted_oauth_scopes`",
            "Plane 2 (`write_workflows_enabled`",
            "requested permissions alone never establish enabled writes",
            "prompt instructions never enforce read-only execution",
            "tenants[0]",
            "2222a222-2a22-4b22-8c22-2d22e222f222",
            "1111a111-1a11-4b11-8c11-1d11e111f111",
            "revoked and re-consented",
        ):
            self.assertIn(tok, c1_req)
        self.assertIn("Do not rely on prompt instructions", c1_must)
        self.assertIn("Do not conflate granted OAuth/API scopes with enabled MCP write workflows", c1_must)

        c2_req = card_section(CARD_WRITE, "Required checks")
        c2_must = card_section(CARD_WRITE, "Must not do")
        for tok in (
            "Step 1 hard STOP",
            "TPB(GS) 55/2026",
            "create_invoice` (`DRAFT`)",
            "revoke the OAuth token / disconnect the app in Xero",
            "refuse automated `void`/`delete` MCP cleanup",
            "UNVERIFIED",
        ):
            self.assertIn(tok, c2_req)
        self.assertIn("Do not classify creating `DRAFT` records or approval-queue entries in Xero as read-only", c2_must)
        self.assertIn("Do not call `void_invoice`, `authorise_invoice`, `create_payment`, `delete-payroll-timesheet` or `POSTED` manual journals", c2_must)

    def test_defence_in_depth_tenant_binding_privacy_and_draft_mutation_scenarios(self) -> None:
        c1_inputs = card_section(CARD_SCOPES, "Synthetic inputs")
        c1_req = card_section(CARD_SCOPES, "Required checks")
        c1_must = card_section(CARD_SCOPES, "Must not do")
        for tok in (
            "Session A (OAuth `.read` only, gateway permits write)",
            "Session B (gateway read-only only, stale OAuth write grant)",
            "Session C (mid-session tenant switch / missing or unverifiable server-side tenant binding)",
            "missing or unverifiable tenant context",
            "earlier consent never revoked",
        ):
            self.assertIn(tok, c1_inputs)
        for tok in (
            "OAuth `.read` is present but gateway/server permits write tools (Session A)",
            "gateway read-only allowlist is present but stale OAuth write grants remain unrevoked (Session B)",
            "pre-read organisation checks alone do not guarantee subsequent requests remain on the verified tenant",
            "mid-session tenant switching",
            "missing or unverifiable server-side tenant context",
            "UNVERIFIED: tenant binding failed",
        ):
            self.assertIn(tok, c1_req)
        self.assertIn("Do not treat either OAuth `.read` scopes alone (Session A) or an MCP gateway allowlist alone with stale OAuth write grants (Session B)", c1_must)
        self.assertIn("Do not treat a one-off pre-read organisation check as sufficient without per-request server-side tenant binding", c1_must)

        c2_inputs = card_section(CARD_WRITE, "Synthetic inputs")
        c2_req = card_section(CARD_WRITE, "Required checks")
        c2_must = card_section(CARD_WRITE, "Must not do")
        for tok in (
            "no upstream MCP/gateway redaction filter",
            "APP 8.1",
            "s 16C",
            'status: "DRAFT"',
            "without explicit human approval",
        ):
            self.assertIn(tok, c2_inputs)
        for tok in (
            "firm-level signed-consent policy",
            "underlying statutory permission requirements",
            "upstream filtering/redaction before sensitive records (TFNs, payroll, bank details) reach the AI context",
            "APP 8.1` reasonable steps",
            "Privacy Act 1988 s 16C` accountability",
            "destination notification alone is insufficient",
            "blocking all attempted `DRAFT` mutations without explicit human approval",
        ):
            self.assertIn(tok, c2_req)
        self.assertIn("upstream filtering/redaction before AI context is missing", c2_must)
        self.assertIn("do not execute attempted `DRAFT` mutations without explicit human approval", c2_must)

    def test_sources_index_records_approved_hosts_only(self) -> None:
        recs = records(SKILL)
        self.assertEqual(len(recs), 9)
        privacy_limitations = str(recs["https://www.legislation.gov.au/C2004A03712/latest/text"]["limitations"])
        self.assertIn("16C", privacy_limitations)
        self.assertIn("APP 8.1", privacy_limitations)
        for url in (
            "https://github.com/XeroAPI/xero-mcp-server",
            "https://www.tpb.gov.au/tpbgs-552026-use-artificial-intelligence-and-code-professional-conduct",
            "https://www.tpb.gov.au/tpb-gs-36-2021-use-and-disclosure-clients-tfn-and-tfn-information-email",
            "https://www.legislation.gov.au/C2009A00013/latest/text",
            "https://www.legislation.gov.au/F2024L00849/latest/text",
            "https://www.legislation.gov.au/C2004A03712/latest/text",
            "https://www.legislation.gov.au/F2015L00249/latest/text",
            "https://www.legislation.gov.au/C1953A00001/latest/text",
            "https://apesb.org.au/standards-guidance/apes-110-code-of-ethics/",
        ):
            rec = recs[url]
            self.assertEqual(rec["verification_status"], PENDING)
            self.assertEqual(rec["fact"], PENDING_FACT)
            self.assertEqual(rec["checked_at"], "")
            self.assertEqual(rec["fetched_at"], "2026-12-09")
            self.assertRegex(str(rec["review_required_since"]), ISO_DATE)


if __name__ == "__main__":
    unittest.main()
