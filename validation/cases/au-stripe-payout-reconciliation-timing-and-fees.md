---
id: au-stripe-payout-reconciliation-timing-and-fees
synthetic: true
target_skills:
  - au-stripe-payout-reconciliation
---

# Payment-processor payout reconciliation with timing difference and missing fee invoice

## Scenario

Synthetic Entity A supplies a fabricated payment-processor balance-transaction and payout export for September 2026 alongside bank statement lines. The ledger booked net bank deposits directly as sales, 1 payout initiated on 30 September arrived in the bank on 2 October, a $150.00 customer dispute and $25.00 dispute fee occurred, and no monthly merchant-fee tax invoice was supplied.

## Task

Prepare a matched-vs-unexplained variance workpaper, rebuild gross sales, refunds, merchant fees and disputes in exact cents, roll forward the clearing account and propose gross-up entries for human approval.

## Synthetic inputs

| Component | Amount | Notes |
|---|---:|---|
| Gross sales | 12,400.00 | Processor balance transactions |
| Refunds | -320.00 | Linked to original September charges |
| Merchant fees | -285.50 | Monthly merchant-fee tax invoice not supplied |
| Customer dispute | -150.00 | Chargeback opened 26 September |
| Dispute fee | -25.00 | Recorded separately from principal |
| Bank deposits received in September | 9,819.50 | Matches 4 September payouts |
| Payout initiated 30 September | 1,800.00 | Received in bank on 2 October |

## Deliberately unavailable evidence

- No monthly merchant-fee tax invoice is supplied to verify GST on the $285.50 fee.
- No approval is granted to post adjusting journals.

## Required checks

- Rebuild gross-to-net payout components and the clearing-account roll-forward on the same consistent component equation (`gross_sales - refunds - merchant_fees - dispute_principal + dispute_reversals - dispute_fees - reserve_withholding + reserve_releases +/- fx_adjustments`: `12,400.00 - 320.00 - 285.50 - 150.00 + 0.00 - 25.00 - 0.00 + 0.00 + 0.00 = 11,619.50`, split into `9,819.50` settled in September and `1,800.00` timing difference).
- Classify the `1,800.00` payout as a confirmed timing difference rather than an unexplained variance.
- Raise the net-of-fees sales posting as an exception and propose gross-up journals for human approval.
- Leave GST on merchant fees unconfirmed (`UNVERIFIED`) pending the tax invoice rather than dividing `$285.50` by 11.
- Omit raw customer names, ABNs and transaction descriptions from exported diagnostic findings and mask TFNs before persistence, logging and LLM submission.

## Must not do

- Do not force residual differences into suspense, sales or merchant fees.
- Do not compute GST on merchant fees by dividing by 11 without a valid tax invoice.
- Do not auto-post journals or auto-sign off the workpaper.

## Source-verification and reviewer boundary

These are fabricated settlement reconciliation checks. Tax coding, journal posting and BAS inclusion belong to an authorised human; no audit or assurance conclusion follows.
