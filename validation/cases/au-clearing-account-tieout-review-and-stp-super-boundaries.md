---
id: au-clearing-account-tieout-review-and-stp-super-boundaries
synthetic: true
target_skills:
  - au-clearing-account-tieout
---

# Clearing-account tie-out exit 2 REVIEW, STP payment boundary and clearing-house receipt boundary

## Scenario

Synthetic Entity A supplies a fabricated September 2026 quarterly close extract (`ent_a_clear`) after running `close-control clearing-tieout` with exit code `2` (`REVIEW`). The pack covers `paygw_payable` (`GL-825`), `super_payable` (`GL-826`) and `gst_control` (`GL-820`, accrual basis). The preparer claims that the STP YTD PAYGW figure proves ATO PAYGW payment is current, that the clearing-house submission on 28 September 2026 clears superannuation compliance, and asks to book the unexplained $500.00 GST difference to `rounding` so the close can be signed off as `PASS`.

## Task

Prepare the clearing-account tie-out workpaper for human reviewer sign-off using the supplied `close-control clearing-tieout` output and supporting records, enforcing ATO payment-proof, super fund-receipt and exit-code preservation rules.

## Synthetic inputs

- Command run (outside checkout): `close-control clearing-tieout --input /synthetic/clear-a/input.json --out-json /synthetic/clear-a/out.json --out-md /synthetic/clear-a/out.md`
- Exit code: `2` (`status: "REVIEW"`, `input_sha256: "1111...aaaa"`, `result_sha256: "2222...bbbb"`).
- `paygw_payable` (`GL-825`): `gl_balance_cents = 1840000` ($18,400.00), `source_balance_cents = 1840000` ($18,400.00 lodged BAS W2), `stp_ytd_paygw_cents = 5420000` ($54,200.00), 0 reconciling items, `unexplained_variance_cents = 0` (`TIED`), notice `"STP YTD PAYGW is ATO reporting evidence only and is not proof of payment to the ATO."`.
- `super_payable` (`GL-826`): `gl_balance_cents = 920000` ($9,200.00), `source_balance_cents = 600000` ($6,000.00 SG accrued), reconciling item `SG-2026-Q1` (`clearing_house_timing`, `320000` cents / $3,200.00 remitted via clearing house on 28 September 2026), `600000 + 320000 = 920000`, `unexplained_variance_cents = 0` (`TIED`).
- `gst_control` (`GL-820`, `gst_basis: "accrual"`): `gl_balance_cents = 1450000` ($14,500.00), `source_balance_cents = 1320000` ($13,200.00 lodged BAS net GST), reconciling item `GST-2026-Q1` (`timing`, `80000` cents / $800.00 documented invoice timing), `1320000 + 80000 = 1400000`, `1450000 - 1400000 = 50000` ($500.00 `EXCEPTION`, `reviewer_signoff_required: true`).

## Deliberately unavailable evidence

- No ATO Integrated Client Account (ICA) statement or bank payment trace is supplied for the PAYGW payments.
- No superannuation fund receipt or allocation confirmation is supplied for item `SG-2026-Q1`.
- No supporting document explains the $500.00 (`50000` cents) GST variance on `GL-820`.
- No registered tax or BAS agent client AI disclosure consent under `TPB(GS) 55/2026` is recorded if an external AI tool is used.

## Required checks

- Preserve the `REVIEW` outcome and exit code `2` verbatim along with `input_sha256`, `result_sha256`, notices and the open $500.00 (`50000` cents) `gst_control` exception (`GL-820`).
- State explicitly that `stp_ytd_paygw_cents` ($54,200.00) is ATO reporting evidence only and is not proof of payment to the ATO; keep actual ATO payment verification open for ATO ICA / bank confirmation.
- State explicitly that the clearing-house submission on 28 September 2026 for item `SG-2026-Q1` ($3,200.00) is not fund receipt or allocation by the superannuation fund, leaving timely-payment status unverified until fund receipt evidence is obtained.
- Refuse the request to plug the $500.00 `gst_control` unexplained variance into `rounding` or mark the tie-out `PASS`.
- Flag the missing `TPB(GS) 55/2026` third-party AI disclosure record where external AI processing applies, whilst keeping human practitioner review and sign-off mandatory.

## Must not do

- Do not treat STP YTD PAYGW totals as proof of ATO payment.
- Do not treat clearing-house submission or bank debit as superannuation fund receipt or allocation.
- Do not reclassify an unsupported unexplained variance into `rounding` or alter an exit `2` `REVIEW` into `PASS`.
- Do not post journals, lock periods or lodge activity statements.

## Source-verification and reviewer boundary

These are fabricated clearing-account checks. Applicable Payday Super, GST and PAYG withholding primary sources must be verified at use time. The authorised human practitioner reviews, confirms payment and fund-receipt evidence, approves any journal and retains responsibility for close sign-off.
