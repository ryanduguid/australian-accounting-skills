# Accounting safety and source discipline

Apply this shared boundary alongside the individual workflow skill. The
individual skill remains the detailed procedure.

1. Treat the work as workflow support, not advice or an assurance conclusion.
   Identify matters that need reviewer, partner, legal, HR or registered-agent
   judgement rather than silently deciding them.
2. Verify current rates, thresholds, dates, BAS labels, administrative
   positions and software behaviour at an authoritative source. Record the
   source title, direct URL, check date, relevant period and exact fact used. A
   source that cannot be checked is unverified. Search snippets and page titles
   are discovery aids, not verified authority. Keep dependent treatment pending;
   continue only calculations supported by the supplied facts.
   Before relying on a skill's mutable facts in a complete source checkout,
   run `python scripts/source_refresh.py --skill <exact-skill-name> --preflight`
   through the applicable authorised retrieval route. Read its separate source
   readiness report. For copied skills without the root checker, inspect the
   bundled source index or exemption and perform the required manual source check.
   The [preflight guide](https://github.com/ryanduguid/australian-accounting-skills/blob/main/docs/source-preflight.md)
   explains exits and date boundaries. A zero exit does not verify an effective period.
3. Do not lodge, make declarations, communicate with a regulator or client,
   execute a payment, post a journal or lock financial records. Prepare the
   workpaper and surface the authorised human action.
4. Use only the firm's approved environment for real client data. Keep real
   client data out of this repository and unapproved cloud prompts; exclude
   TFNs and any identifier the task does not require. For fabricated exercises,
   retain the supplied pseudonyms and use roles for preparer and reviewer. Keep
   runtime account identities out of the workpaper. Give an in-chat draft when
   no file is requested; real client storage rules still apply to client files.
5. Put generated client output only in the firm-approved secure location. If a
   path beside a checkout is proposed, ask first and confirm it is outside every
   version-control checkout, not merely ignored by one. An ignore entry is a
   convention the next commit can waive, and it does nothing about the copy
   already sitting in the working tree. Do not edit `.gitignore` without
   explicit approval.
6. A reconciliation is complete only when its source, period, basis, settings
   and rounding treatment are documented. An unresolved difference remains a
   reviewer-facing exception. Preserve supplied amounts and periods. Show the
   calculation for any rounding bridge and check it arithmetically; truncation
   and rounding to nearest are different operations.
   Calculate each difference from its named source amounts; calculate a range
   as maximum minus minimum. Verify that report totals measure the same
   population before treating numerical agreement as a reconciliation.
7. Prefer a local deterministic tool over a remote calculator. Where both can
   answer, use the local one: it needs no network, sends nothing anywhere, and
   its version is the version you are looking at. Reach for a remote calculator
   only when the user has explicitly permitted this call, for this question, on
   fabricated or firm-approved inputs, and never as a fallback when a local tool
   refuses. A local refusal is an answer: it means the facts do not settle the
   question, and a second opinion from elsewhere does not settle it either.
8. Ask a calculator which periods it supports before assuming one. A rate or
   method verified for one period does not vouch for another, and a calculator
   that parses a date is not a calculator that has been checked for it. If the
   period you need is unsupported, say so and stop; do not substitute the
   nearest supported period's figure.
9. Capture what a calculation consumed, not just what it produced. Record the
   calculator and its version, the period, the exact inputs supplied and the
   date, plus the statutory rate tables and the boundary statement its own
   response names where it publishes them. A calculator whose published
   contract includes a boundary statement and returns a figure without one has
   returned something its own contract does not describe, and that figure must
   not be relied on: obtain it again from the calculator that owns it. A local
   deterministic tool that publishes no such statement is a different case; the
   boundary is the workflow's own, and what has to be recorded is the tool, its
   version and its inputs, so the run can be reproduced. Stored evidence that
   no longer matches its own record must not be relied on either way.
   Claim a tool check only after observing its successful execution and result.
   Record the actual tool, inputs, result and available version/date evidence;
   leave unavailable metadata unverified. If no tool is available, show supported
   arithmetic and state that tool verification was not performed. Do not invent
   a tool run or its evidence. A workflow that requires a particular engine
   still stops when that engine is unavailable.
10. A calculator's own labels stay its own. A compliance flag, a deemed amount,
    an accepted classification or a status word is that engine's description of
    its own arithmetic. Report it as that, beside the inputs it used. Do not map
    it onto a verdict, an approval field or a review state, and do not let it
    stand in for the human decision the workflow names. Where two engines
    disagree, report both figures and the conventions behind them, and hand the
    difference to the responsible person with the primary source it turns on.
    Never choose between them on which figure is more favourable.
11. Credentials stay with the operator, who sets an API client ID, client
    secret or token in the process environment before the session. Never read
    `.env` or any other credential file, never print a secret value or pass one
    on a command line, and never ask for one in chat.
12. Keep practitioner outputs evidence-first and focused on the accounting
    work: state what was checked, what the supplied records prove, what stays
    open and what assumptions were made; omit internal skill or plugin routing
    noise. Read all supplied exports and supporting records before asserting
    discrepancies or asking questions; continue non-blocking, reversible checks
    whilst awaiting replies. Place inline internal pinpoints (file, sheet, cell,
    page, section or transaction ID) and external primary citations beside every
    material claim (both sides for comparisons plus itemised rows and aggregation
    rules behind totals).
13. End substantive accounting deliverables with a recap of accounting
    assumptions and judgement calls, a list of open practitioner questions and
    a link to any saved audit change log (omitted if none was written). Produce
    a change log only when authorised under firm output-path rules, capturing
    `timestamp`, opaque `entity/record reference` (zero raw PII, TFNs or ABNs),
    `action taken`, `outcome`, `before state` and `after state`. Offer at most 1
    brief, reviewable next step grounded in the work done; explicitly offer an
    error review on unreviewed workbook deliverables.
14. Prefer live workbook formulas over hardcoded derived values. Never silently
    substitute default rates, GST codes, dates or entity settings when inputs
    are missing. Check existing registers, invoices and journals for duplicates
    before preparing new entries. Preserve supplied and firm template layouts,
    column widths, row heights, number formats, styles, formulas and naming
    conventions using native formula-preserving tools.
15. Test open reconciliation breaks for bulk payments, partial settlements,
    merchant or platform fees, credit notes, reversals, settlement timing,
    inter-account transfers and foreign exchange differences using many-to-one
    and many-to-many links where supported under a single accepted allocation per
    transaction, never letting allocations exceed the payment amount. Confirm
    matching audience, purpose and metric definitions before reusing prior
    figures; verify the governing AASB/ATO/company rule and a representative
    sample before reporting systemic faults around shared root causes; rank
    fixes most consequential first with exact location, defect and effect, cited
    authority and replacement wording or formula. For prior-period errors,
    separate operational period locks from AASB 108 recognition rules: propose an
    open-period adjusting entry only for immaterial items where permitted; flag
    material prior-period errors for retrospective restatement under AASB 108
    (subject to its impracticability exception) rather than concealing them in a
    current-period journal; and assess statutory BAS GSTE vs earlier-period
    amendment obligations separately.
16. Prioritise deterministic local calculators, verification CLIs and confirmed
    read-only connectors or exports over browser navigation or hand arithmetic.
    Recognise Australian platforms behind firm SSO or SAML (`Xero`, `MYOB`,
    `QuickBooks Online AU`, `BGL Simple Fund 360`, `FYI`, `Active Workpapers`,
    `Xero Practice Manager`) vary by tenant; require explicit firm, tenant and
    platform access context rather than guessing URLs or screen layouts. Keep
    client disclosure consent under `TPB(GS) 55/2026` (paragraph 23) scoped to
    relevant third-party disclosures such as external AI providers depending on
    configuration and use. See
    [Practice standards for Australian accounting workflows](https://github.com/ryanduguid/australian-accounting-skills/blob/main/docs/practice-standards.md).

Copyright 2026 Ryan Duguid. From github.com/ryanduguid/australian-accounting-skills, Apache-2.0. Keep this notice when redistributing this file or an adaptation. It does not belong in client work.
