# Sibling command-line tools

Before relying on a workflow's mutable facts, use the [skill source preflight](source-preflight.md).
It keeps source readiness separate from calculator results and review-gate labels.

For local Payday Super timing, Division 7A loan review and ATO benchmark ratios through an agent, see [Aus Accounting MCP](https://github.com/ryanduguid/australian-accounting/tree/main/apps/aus-accounting-mcp), distribution `aus-accounting-mcp`. The development Claude Code plugin invokes the installed native `aus-accounting-mcp` executable from `.claude-plugin/plugin.json` (targeting `1.0.1`; `v0.18.0` retains the pinned `0.17.2` `uvx` configuration); see [installation](installation.md#claude-code-plugin).

These skills name 7 maintained tools rather than asking the agent to invent the same work. Each now lives in a monorepo; the distribution and command names are unchanged. None ships with the skills, since a portable skill install carries no runtime, so install a tool separately when a skill calls for it.

- [`payday-super-check`](https://github.com/ryanduguid/australian-accounting/tree/main/packages/payday-super-checker) (`payday-super-checker` in `australian-accounting`) for contribution timing against SGAA s 18C. The agent must not invent an SGC charge; that remains advice territory.
- [`xero-trial-balance-export`](https://github.com/ryanduguid/accounting-review-pipeline/tree/main/packages/xero-trial-balance-export) (`export-tb`; `xero-trial-balance-export` in `accounting-review-pipeline`) for an optional API trial-balance CSV. The `xero-exports` file path remains the default for any practice.
- [Workpaper Review Gate](https://github.com/ryanduguid/accounting-review-pipeline/tree/main/packages/review-ready-gate) (`review-ready-gate` in `accounting-review-pipeline`) for whether a BAS, month-end, or year-end pack is allowed onto the review desk. A `NOT_READY` or `BLOCKED` pack goes back to the preparer. `READY` is not sign-off.
- [`solomons-sword`](https://github.com/ryanduguid/australian-accounting/tree/main/packages/solomons-sword) (`solomons-sword` in `australian-accounting`, on PyPI; `solomons-sword s100a-check`) for an optional local classification of stated facts against PCG 2022/2's zones, named by `au-trust-distributions`, `au-partnership-tax` and `au-trust-losses`. Its label is a review aid, never a conclusion on whether section 100A applies.
- [The WIP Tally](https://github.com/ryanduguid/australian-accounting/tree/main/packages/the-wip-tally) (`the-wip-tally` in `australian-accounting`; `wip-tally schedule`) for reviewed cost-to-cost arithmetic. The skills retain the unit-of-account, recognition and professional-judgement gates.
- [Australian Tax Calculators](https://github.com/ryanduguid/australian-accounting/tree/a70220fdcf2f1a6fcc36288c408b2882f169e4d0/packages/australian-tax-calculators) (`australian-tax-calculators` in `australian-accounting`), for optional cross-checks. Each skill with a Tax calculators section, such as `au-car-expenses` (`balancing-adjustment` for a car), `fbt-annual-workflow`, `au-rental-property` and `au-depreciation-schedule`, pins its [2.3.7 release](https://github.com/ryanduguid/australian-accounting/releases/tag/australian-tax-calculators/v2.3.7), which `aus-accounting-mcp` 1.0.1 (the target native server for the development plugin) links directly and `v0.18.0`'s `aus-accounting-mcp` 0.17.2 also accepts, and names the commands it uses. Each result is a proposal for the reviewer. For earlier checks, see each skill's sources.json in the [2.0.0 verification records](https://github.com/ryanduguid/australian-accounting-skills/tree/15fcfca7e01b144f138df060462477bb88cdde45/.claude/skills). The examples, periods and refusals recorded there apply to the versions named in each check.

Trial-balance exception review, 5-account Australian clearing-account tie-outs, inter-entity loan tie-outs and multi-source entity-register reconciliation (`entity-register`) after the gate run through [Monthly Close Controls](https://github.com/ryanduguid/accounting-review-pipeline/tree/main/packages/monthly-close-control-plane) (`monthly-close-control-plane` in `accounting-review-pipeline`, adding `clearing-tieout` at commit `9ca4f2c` and multi-account `inter-entity-tieout` at `#820`), which surfaces exceptions and never locks a period.

## Xero reads

A file export stays the default. A live Xero connection goes through the
[read-only connector route in `xero-exports`](../.claude/skills/xero-exports/SKILL.md#read-only-connector-route),
which covers Xero's connector in Claude, its Developer Remote MCP and its open
source server. The last 2 also carry tools that write, so the route stops unless
the connection's scopes and tools are confirmed read-only. It refuses every write.
These skills give no guidance for writing to Xero. For a registered tax or BAS
agent the route also asks for the client's permission first.

## MYOB reads

A file export stays the default. [`myob-exports`](../.claude/skills/myob-exports/SKILL.md)
names the MYOB Business and AccountRight reports to request, the export manifest and the
checks for a partial, filtered or wrong-basis export. A live MYOB connection goes through its
[read-only connector route](../.claude/skills/myob-exports/SKILL.md#read-only-connector-route),
which accepts only MYOB's own connector, stops on any connection exposing a tool that writes and
refuses every write. MYOB's `sme-general-ledger` scope grants read and write access together,
so a scope list cannot show that a connection is read-only.

The `au-bookkeeping` workflow accepts identified MYOB exports or an approved
connector's read results. Record the selected company file or business, period,
basis, filters and capture date, and reconcile its identity to the engagement
before each read. AccountRight and MYOB Business can expose different product
features; an absent endpoint or unsupported report leaves that evidence missing.
Use exports when a connector cannot establish the required scope.

MYOB's [authentication](https://developer.myob.com/api/myob-business-api/api-overview/authentication/)
and [scope documentation](https://developer.myob.com/api/myob-business-api/api-overview/scopes/)
describe provider-managed sign-in and endpoint permissions. Have the approved
application manage authorisation and credentials; do not paste them into chat,
workpapers or this repository. Inspect the connector's actual tools and permissions
before using it; OAuth access can include writes and does not approve them.
A registered tax or BAS agent also needs a record of the client's permission
first, as `au-bookkeeping` and the Xero route above explain.

The `@alfe.ai/myob-mcp` package is a separate third-party option, not a bundled
dependency, and the `myob-exports` connector route does not accept it. Its 0.5.3
metadata declares `UNLICENSED`, and its README requires `myobBusinessId` on each
MYOB API tool with Alfe-managed OAuth. These are provider specific details to
recheck at use time, not an instruction to install it or copy its code. See the [package metadata](https://registry.npmjs.org/@alfe.ai%2Fmyob-mcp).

## Tool-first hierarchy and Australian practice-software boundaries

Follow a deterministic tool-first order alongside [Practice standards for Australian accounting workflows](practice-standards.md):

1. **Deterministic local calculators and CLI validators** (`aus-accounting-mcp`, `australian-tax-calculators`, `accounting-skills`, `monthly-close-control-plane`, `review-ready-gate`, `payday-super-checker`, `solomons-sword`, `the-wip-tally`, `workpaper-renderer`): prefer local execution and verified workbook formula engines over manual arithmetic or browser steps.
2. **Confirmed read-only connectors or structured exports** (`xero-exports`, `myob-exports`): inspect tool scopes and export metadata before relying on retrieved ledgers.
3. **SSO and SAML practice environments**: `Xero`, `MYOB`, `QuickBooks Online AU`, `BGL Simple Fund 360`, `FYI`, `Active Workpapers` and `Xero Practice Manager` sit behind firm-specific authentication, workspace URLs and permission roles. Obtain explicit firm and tenant context and confirm platform access authorisation independently rather than guessing URLs, workspace names or UI state. Separately, where client information is disclosed to a relevant third party (including an external AI provider depending on configuration and use), registered tax and BAS agents must hold recorded client permission under `TPB(GS) 55/2026` (paragraph 23).

## Firm-template deliverables

`au-tax-research`, close packs and workbook skills can prepare a draft in a supplied Word, Excel or PowerPoint template. Configure the template paths and versions and secure output location in the [firm context example](../templates/firm-CLAUDE.md.example). Keep template layouts, column widths, row heights, number formats, styles, live formulas and naming conventions intact unless changes are authorised, preserving citations, source-version evidence and open review items. Record rendering, recalculation and duplicate checks alongside any authorised PII-free audit change log separately from the reviewer's decision; offer an explicit error review before treating unreviewed workbooks as complete.
