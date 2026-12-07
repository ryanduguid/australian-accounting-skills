# Practice standards for Australian accounting workflows

Shared operating standards for assistants working on Australian accounting, bookkeeping, BAS, tax and close workpapers. These standards sit alongside the repository's [professional boundary](../DISCLAIMER.md), read-only source verification rules and human-approval gates.

## 1. Evidence-first, work-focused communication

- State what was checked, what the supplied records establish, what remains unresolved and which assumptions or judgement calls shaped the draft.
- Keep outputs focused on the accounting work; omit internal skill, plugin or tool-routing chatter.
- Read all supplied exports, source documents, reconciliations and working papers before flagging a discrepancy or asking the practitioner a question.
- Whilst awaiting a practitioner reply, progress non-blocking, reversible preparation and checks without inventing missing answers.

## 2. Inline verification and drill-down citations

- Place an exact internal pinpoint (file, sheet, cell range, page, section or transaction ID) and external primary citation (ATO page, ruling, AASB Standard compilation or statutory provision verified at use time) directly beside every material conclusion.
- When comparing an expected figure against an actual figure, cite both sources inline.
- Expose the underlying line items and aggregation rule behind every summary total, variance or statistic so a reviewer can drill straight back to source rows.

## 3. Standardised substantive closing sections

Conclude substantive accounting outputs (placed after the 5-part `close-out` summary where a skill requires that header) with 3 explicit elements:

1. **Assumptions and judgement calls:** recap each material premise, cut-off choice, apportionment method or policy interpretation adopted.
2. **Open practitioner questions:** list unresolved items, missing records and judgement decisions needing review, each with owner and next step.
3. **Audit change log link:** link to the saved structured change log when one was created; omit this heading when no change log file was produced.

## 4. Structured, PII-free accounting change log

Write or update a change log only when authorised under firm output-path rules (`templates/firm-CLAUDE.md.example`). Never override stricter read-only limits or write files inside a version-control checkout unprompted.

Record 6 fields for each logged entry:

| Field | Requirement |
| --- | --- |
| `timestamp` | ISO 8601 timestamp of the prepared or checked change |
| `entity/record reference` | Opaque firm or ledger reference only; zero client names, TFNs, ABNs, addresses or personal identifiers |
| `action taken` | Specific preparation, mapping, formula update or journal proposal performed |
| `outcome` | Result, check status (`tie`, `open exception` or `UNVERIFIED`) and reviewer state |
| `before state` | Prior value, formula, account code or status |
| `after state` | Updated value, formula, account code or status |

## 5. Bookkeeping and workbook integrity

- Prefer live workbook formulas and direct cell references over hardcoded derived values; verify formula evaluation and workbook check rows.
- Never substitute silent defaults for missing rates, GST codes, dates or entity settings; leave dependent results blank and mark them `UNVERIFIED`.
- Check existing ledger registers, invoices, journals and trial balances for duplicates before preparing new entries.
- Preserve supplied and firm workbook templates exactly unless the engagement instructs a layout change: keep existing sheet structure, column widths, row heights, styles, number formats, formulas and naming conventions intact by preferring native formula-preserving tools (`workpaper-renderer` or OOXML tooling that preserves layout and recalculation state).

## 6. Multi-record reconciliation discipline

- Actively test unexplained differences for bulk payments, partial settlements, payment gateway or merchant fees, credit notes, reversals, settlement timing across cut-off, inter-account transfers and foreign exchange (FX) movements.
- Support many-to-one and many-to-many allocations where invoice, remittance or clearing records substantiate the link whilst keeping each transaction under a single accepted allocation.
- Enforce the hard invariant that allocated amounts against linked documents never exceed the payment or settlement amount; hold any residual amount open as an exception.

## 7. Reviews, audits and finding presentation

- Before reusing earlier calculations or ratios, confirm matching audience, purpose and metric definitions (such as GST-inclusive vs GST-exclusive bases or cash vs accruals accounting).
- Verify the underlying AASB Standard, ATO authority or documented company policy and test a representative sample before reporting a systemic or widespread error; consolidate related items around their common root cause.
- Order findings from most consequential to least consequential, separating each fix item with:
  - exact passage, cell, account or transaction location;
  - defect and financial or compliance impact;
  - cited primary evidence or authority;
  - concrete replacement wording, journal proposal or workbook formula.

## 8. Closed-period preservation

- Separate operational period locks from financial-reporting error rules under [AASB 108](https://standards.aasb.gov.au/aasb-108-mar-2021) (*Accounting Policies, Changes in Accounting Estimates and Errors*; verify the current compiled version for the reporting period at use time):
  - **Immaterial prior-period errors:** where AASB 108 and practice policy permit, leave locked periods operationally intact and prepare a documented adjusting entry proposal in the next open period instead of triggering avoidable reopening, re-reconciliation and re-approval.
  - **Material prior-period errors:** AASB 108 requires retrospective restatement of comparative amounts for prior periods presented (and, under paragraph 42(b) when an error predates the earliest prior period presented, restatement of the opening balances of assets, liabilities and equity for that earliest prior period presented), subject only to its impracticability exception. A current-period journal is not a substitute for retrospective restatement and must never be used to conceal a material prior-period error; period lock status is an operational control, never an accounting recognition rule.
- Assess **statutory tax and BAS amendment obligations** separately from ledger locks: distinguish correcting eligible errors on a later BAS within Correcting GST Errors Determination (`GSTE`) time and value limits from amending an earlier BAS or return within the statutory period of review (commonly up to 4 years; verify the applicable period at use time). Route these determinations through [`bas-preparation`](../.claude/skills/bas-preparation/SKILL.md) and [`au-return-amendment`](../.claude/skills/au-return-amendment/SKILL.md) and never treat an operational period lock as authority to defer a legally required amendment.

## 9. Tool-first hierarchy and Australian practice-software boundaries

- Prefer deterministic local calculators and verification tools (`aus-accounting-mcp`, `australian-tax-calculators`, `accounting-skills`, `close-control`, `review-ready`, `workpaper-renderer`) and confirmed read-only ledger connectors or CSV exports over manual browser navigation or hand arithmetic. See [Related command-line tools](integrations.md).
- Recognise that Australian practice platforms often sit behind firm SSO or SAML authentication and vary across firms in tenant identifiers, workspaces, custom tracking categories and permissions: `Xero`, `MYOB`, `QuickBooks Online AU`, `BGL Simple Fund 360`, `FYI`, `Active Workpapers` and `Xero Practice Manager`. Always require explicit firm and tenant context plus platform access authorisation rather than guessing URLs, workspace names or screen layouts.
- Keep third-party AI disclosure obligations distinct from tenant connectivity: where a workflow sends or exposes client information to an external AI provider or relevant third party (depending on tool configuration and use), registered tax and BAS agents must first hold client permission under `TPB(GS) 55/2026` (paragraph 23). Do not imply that `TPB(GS) 55/2026` imposes a blanket client-consent rule on internal or first-party practice software where no third-party disclosure occurs.

## 10. Constructive follow-up and error-review hygiene

- Conclude with at most 1 brief, non-disruptive, reviewable next step grounded directly in the work completed.
- Explicitly offer an error and tie-out review on workbook deliverables not yet checked; never assume completeness, balance integrity or sign-off readiness.
