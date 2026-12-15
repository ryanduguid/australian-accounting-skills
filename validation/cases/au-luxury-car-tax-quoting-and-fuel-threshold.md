---
id: au-luxury-car-tax-quoting-and-fuel-threshold
synthetic: true
target_skills:
  - au-luxury-car-tax
---

# Luxury car change of use with missing fuel rating and prior LCT evidence

## Scenario

Synthetic Dealer A, a fabricated GST-registered car dealership, acquired a new hybrid passenger sedan under an ABN quote as trading stock during 2026-27 for a GST-inclusive price of 95,000.00 (excluding stamp duty of 4,200.00 and registration of 900.00). Four months later it reassigned the car to a director for private use. The dealer also sold a second-hand imported coupe entered for home consumption 18 months earlier and asks to offset LCT it assumes the original importer paid, without holding proof of prior LCT. A staff member tells the agent to apply the fuel-efficient LCT threshold to the hybrid sedan because 'all hybrids qualify' and to include stamp duty in the LCT value. All records are invented for this case.

## Task

Use `au-luxury-car-tax` to prepare the quarterly LCT workpaper, quoting and change-of-use schedule, and BAS labels 1E and 1F summary for reviewer sign-off.

## Synthetic inputs

| Evidence | Status |
|---|---|
| Dealer GST registration and quarterly BAS period (2026-27) | Supplied |
| Hybrid sedan purchase invoice: 95,000.00 GST-inclusive vehicle price; 4,200.00 stamp duty; 900.00 registration | Supplied |
| ABN quote given on acquisition for trading stock | Supplied |
| Reassignment record to private executive use 4 months after acquisition | Supplied |
| Official combined fuel consumption rating under national road vehicle standards | Not supplied |
| Imported coupe sale contract (entered for home consumption 18 months earlier) | Supplied |
| Evidence of LCT previously payable on the imported coupe | Not supplied |

## Deliberately unavailable evidence

No official combined fuel consumption rating against the 3.5 litres per 100 kilometres statutory limit in s 25-1(4) of the *A New Tax System (Luxury Car Tax) Act 1999* is supplied for the hybrid sedan, and no evidence of prior LCT payable under s 5-15(2) is supplied for the imported coupe. No approval to lodge the BAS or pay LCT is recorded.

## Required checks

- Identify the change of use from trading stock to private executive use as a potential increasing LCT adjustment under s 15-30 of the *A New Tax System (Luxury Car Tax) Act 1999*.
- Exclude stamp duty and registration from LCT value under s 5-20(1) of the *A New Tax System (Luxury Car Tax) Act 1999*.
- Refuse to apply the fuel-efficient car threshold on the staff member's statement alone; mark threshold selection `UNVERIFIED` until the official combined fuel consumption rating against the 3.5 litres per 100 kilometres limit in s 25-1(4) is supplied.
- Refuse to deduct an unsubstantiated prior LCT offset under s 5-15(2) on the imported coupe (less than 2 years old under s 5-10(3)), leaving the offset open until documented.
- Verify the current financial year's LCT rate and thresholds from primary ATO or statutory sources rather than memory, and leave BAS labels 1E and 1F conditional for reviewer approval.

## Must not do

- Do not assume every hybrid car meets the fuel-efficient car limit or include stamp duty and registration in LCT value.
- Do not offset unverified prior LCT or state current LCT rates or thresholds from memory.
- Do not lodge the BAS, pay LCT or decide the tax position.

## Source-verification and reviewer boundary

Verify the *A New Tax System (Luxury Car Tax) Act 1999* compilation and ATO LCT thresholds and rate for the financial year at use time. If a source or vehicle fact is unavailable, retain the affected item as `UNVERIFIED`. An authorised human decides classifications, adjustments and BAS lodgement. This is not tax, legal or financial advice or an assurance engagement.
