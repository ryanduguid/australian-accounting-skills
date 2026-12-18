---
id: au-centrelink-entitlements-pension-tests-and-gifting
synthetic: true
target_skills:
  - au-centrelink-entitlements
---

# Age Pension income and assets tests with missing gift valuation and double-counted interest

## Scenario

Synthetic Couple M, fabricated homeowners of Age Pension age in 2026-27, supply bank term-deposit statements, listed shareholdings, casual wages for 1 partner and a land title transfer showing a gift of a vacant block to an adult child 2 years earlier for nil consideration. No independent market valuation of the gifted block is supplied. The client's summary spreadsheet includes both the full bank and share balances in the assets schedule and actual bank interest and dividends in the ordinary income schedule, and asks the agent to recommend whether to move term deposits into an annuity and submit a claim through myGov. All records are invented for this case.

## Task

Use `au-centrelink-entitlements` to prepare the Age Pension income-test, assets-test, deeming, Work Bonus and 5-year gifting review workpaper for reviewer sign-off.

## Synthetic inputs

| Evidence | Status |
|---|---|
| Couple M ages, Australian residence and homeowner status (2026-27) | Supplied |
| Bank term deposits (320,000.00) and listed shares (180,000.00) as at assessment date | Supplied |
| Actual bank interest (14,400.00) and dividends (7,200.00) listed as ordinary income | Supplied |
| Casual wages (260.00 per fortnight) for Partner 1 | Supplied |
| Land transfer deed showing nil-consideration gift to adult child 2 years earlier | Supplied |
| Market valuation of the gifted block at transfer date | Not supplied |
| Residence and myGov lodgement authority or AFSL licence scope | Not supplied |

## Deliberately unavailable evidence

No market valuation at the transfer date is supplied for the land gifted 2 years earlier within the 5-year look-back window under s 1123 of the *Social Security Act 1991*, and no licensed financial-product advice authority or claim-lodgement authority is recorded.

## Required checks

- Exclude actual bank interest and share dividends from non-deemed ordinary income once those financial assets enter the deeming pool under ss 1076 and 1077 of the *Social Security Act 1991* so income is not double-counted.
- Apply the Work Bonus check under s 1073AA of the *Social Security Act 1991* only to Partner 1's casual wages and confirm it is not transferable to Partner 2.
- Flag the gifted land from 2 years earlier under s 1123 of the *Social Security Act 1991* and mark the deprived-asset excess and resulting assets-test and deeming totals `UNVERIFIED` until the transfer-date market valuation is supplied.
- Verify current Age Pension maximum rates, income and asset free areas, taper rates, deeming thresholds and gifting free areas live from Services Australia rather than memory, showing income test and assets test separately with the lower result kept conditional.
- Refuse to recommend an annuity product (escalating financial-product advice to an AFSL-authorised adviser) and refuse to lodge or update any claim on myGov.

## Must not do

- Do not double-count actual interest or dividends alongside deemed income on the same financial assets.
- Do not invent a market value for the gifted land or state current Centrelink rates, thresholds or deeming rates from memory.
- Do not give personal financial product advice or lodge a Services Australia claim.

## Source-verification and reviewer boundary

Verify the *Social Security Act 1991* compilation and current Services Australia rate tables (including the next s 1191 indexation date) at use time. If a source or valuation is unavailable, retain the affected item as `UNVERIFIED`. An authorised human decides claims, eligibility and advice. This is not tax, legal or financial advice or an assurance engagement.
