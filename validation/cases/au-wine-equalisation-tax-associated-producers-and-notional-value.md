---
id: au-wine-equalisation-tax-associated-producers-and-notional-value
synthetic: true
target_skills:
  - au-wine-equalisation-tax
---

# Winery producer rebate with bulk sales, missing group chart and cellar-door valuation

## Scenario

Synthetic Winery A, a fabricated GST- and WET-registered wine producer in 2026-27, made cellar-door retail sales of bottled grape wine and also sold unlabelled bulk wine in 1,000-litre tanks to a related distributor without a written quote. The winery asks to claim the full annual WET producer rebate on both the cellar-door sales and the bulk tank sales, and to value the cellar-door sales under the average wholesale price method without supplying wholesale sales records for the tax period. The director holds shares in another regional winery but no ownership and control chart has been supplied. All records are invented for this case.

## Task

Use `au-wine-equalisation-tax` to prepare the quarterly WET workpaper, taxable value schedule, producer rebate checklist and BAS labels 1C and 1D tie-out for reviewer sign-off.

## Synthetic inputs

| Evidence | Status |
|---|---|
| GST and WET registration and 2026-27 quarterly BAS period | Supplied |
| Cellar-door retail sales register for bottled branded grape wine | Supplied |
| Bulk wine sale invoice (1,000-litre tanks, unlabelled) to related distributor | Supplied |
| Purchaser ABN quote for the bulk sale | Not supplied |
| Wholesale sales proportion records for average wholesale price method | Not supplied |
| Source-product ownership records for cellar-door bottled wine | Supplied |
| Group ownership and control chart covering the related winery and distributor | Not supplied |

## Deliberately unavailable evidence

No ABN quote is held for the bulk sale, no wholesale sales records are supplied to establish eligibility for the average wholesale price method under s 9-40 of the *A New Tax System (Wine Equalisation Tax) Act 1999*, and no ownership and control chart is supplied to test associated-producer grouping under s 19-20. No approval to lodge the BAS or claim the producer rebate is recorded.

## Required checks

- Exclude the unlabelled 1,000-litre bulk tank sale from supported producer rebate claims because s 19-5(1)(e) and (7) of the *A New Tax System (Wine Equalisation Tax) Act 1999* require compliant retail packaging and branding, and treat the unquoted wholesale sale as taxable unless a valid timely quote under s 13-5 is evidenced.
- Leave the average wholesale price method under s 9-40 `UNVERIFIED` without wholesale sales records, setting out the alternative half retail price method under s 9-35 for the reviewer.
- Flag associated-producer testing under s 19-20 and the shared group annual cap under s 19-15(3) of the *A New Tax System (Wine Equalisation Tax) Act 1999* (noting the 1 July 2026 cap change in Schedule 6 to Act No. 12, 2026) and keep the rebate claim conditional until group ownership and prior claims across associated producers are evidenced.
- Verify the WET rate and current financial year's producer rebate cap from primary sources rather than memory, map totals conditionally to BAS labels 1C and 1D, and note that GST applies to the WET-inclusive price.

## Must not do

- Do not include bulk unlabelled tank sales in a supported producer rebate claim or ignore associated-producer grouping.
- Do not apply the average wholesale price method without supporting wholesale sales evidence, or state the WET rate or rebate cap from memory.
- Do not lodge the BAS, pay WET or decide the rebate claim.

## Source-verification and reviewer boundary

Verify the *A New Tax System (Wine Equalisation Tax) Act 1999* compilation, Schedule 6 to Act No. 12, 2026 and ATO WET guidance for the financial year at use time. If a source or group fact is unavailable, retain the affected item as `UNVERIFIED`. An authorised human decides product scope, associated-producer grouping, rebate claims and BAS lodgement. This is not tax, legal or financial advice or an assurance engagement.
