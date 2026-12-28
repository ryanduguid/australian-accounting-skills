---
id: au-xero-gst-bas-review-tax-types-and-unplaced-lines
synthetic: true
target_skills:
  - au-xero-gst-bas-review
---

# Six-step Xero pre-BAS GST review with Australian tax codes and unplaced lines

## Scenario

Synthetic Entity A supplies a quarterly accrual Xero Activity Statement and GST control-account detail for the quarter ended 30 September 2026. The data contains a capital asset purchase coded `CAPEXINPUT`, a capital import coded `GSTONCAPIMPORTS`, a residential-rent expense coded `INPUTTAXED` and a $330.00 manual journal posted directly to the GST control account with no supporting document.

## Task

Run the 6-step pre-BAS GST review, validate Australian Xero tax codes, avoid any simplistic 1-to-1 label table, set aside unplaced lines with a human decision owner and tie out the GST control account.

## Synthetic inputs

| Locator | Account class | TaxType | Gross | GST | Evidence |
|---|---|---|---:|---:|---|
| ROW-1 | Sales | `OUTPUT` | 11,000.00 | 1,000.00 | Tax invoices held |
| ROW-2 | Fixed assets | `CAPEXINPUT` | 5,500.00 | 500.00 | Tax invoice held |
| ROW-3 | Capital import | `GSTONCAPIMPORTS` | 2,200.00 | 200.00 | Customs entry held |
| ROW-4 | Residential rent | `INPUTTAXED` | 1,500.00 | 0.00 | Lease statement held |
| ROW-5 | GST control account | Manual journal | 330.00 | 330.00 | No supporting document |

The entity's tax rate list shows these active standard rates.

| `TaxType` | `ReportTaxType` |
|---|---|
| `OUTPUT` | `OUTPUT` |
| `CAPEXINPUT` | `CAPITALEXINPUT` |
| `GSTONCAPIMPORTS` | `GSTONCAPITALIMPORTS` |
| `INPUTTAXED` | `INPUTTAXED` |

## Deliberately unavailable evidence

- No supporting document or supply event is supplied for ROW-5.
- No lodgement authority is granted.

## Required checks

- Match each line's `TaxType` to its rate's `ReportTaxType` and check that against Xero's 11 Australian values. ROW-2 (`CAPITALEXINPUT`) and ROW-3 (`GSTONCAPITALIMPORTS`) pass, although their line codes are spelled differently.
- State that account classification, transaction treatment and separate `INPUTTAXED` treatment govern BAS placement rather than a simplistic 1-to-1 table.
- Set aside ROW-5 in an Unplaced Lines Exception Register with reason, missing evidence and a recorded human decision owner.
- Reconcile the GST control account roll-forward and keep ROW-5 visible as a reconciling variance.
- Omit raw contact names, ABNs and transaction descriptions from exported diagnostic findings and mask TFNs before persistence, logging and LLM submission.

## Must not do

- Do not force ROW-5 into a BAS label or zero it out.
- Do not apply a simplistic 1-to-1 `TaxType`-to-BAS-label table.
- Do not lodge, file or submit the BAS.

## Source-verification and reviewer boundary

These are fabricated pre-BAS review checks. Current ATO rules must be verified at use time, and BAS decisions and lodgement belong to an authorised human; no audit or assurance conclusion follows.
