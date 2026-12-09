---
id: au-ato-correspondence-triage-dpn-and-part-ivc
synthetic: true
target_skills:
  - au-ato-correspondence-triage
---

# ATO correspondence triage across a Director Penalty Notice, Part IVC assessment and s 353-10 notice

## Scenario

An approved practice workflow with recorded `TPB(GS) 55/2026` (paragraph 23) client permissions triages a correspondence batch containing notices for Synthetic Entity A (`ent_19d2a4b6c8e0f123`, matching `^ent_[0-9a-f]{16,64}$`) and Synthetic Entity B (`ent_28e4b6c8d0f23456`). Entity A received a Director Penalty Notice (DPN) posted on Friday 4 December 2026 (received Tuesday 15 December 2026) covering PAYG withholding, pre-1 July 2026 quarterly superannuation guarantee charge (SGC) and post-1 July 2026 Payday Super SGC. A junior preparer asks to count 21 days using the received date of 15 December 2026, apply `calculate_business_days` (`all_australia_payday_super`) to roll 25 December 2026 (Christmas Day) forward automatically, lodge a Part IVC objection against the DPN and enter a `s 255-15` payment plan immediately to remit the locked-down penalties. Entity B received an amended income-tax Notice of Assessment, a formal `s 353-10` notice and a `s 255-15` payment-plan default notice.

## Task

Prepare the practice triage register, due-date register and plain client/partner triage summary under `au-ato-correspondence-triage`, separating DPN Division 269 triage from Part IVC objection routing and escalating urgent items without sending replies or acting autonomously.

## Synthetic inputs

- Entity A (`ent_19d2a4b6c8e0f123`): Client mail missing post record; paper DPN and postmarked envelope for Director 1 both confirm posting date Friday 4 December 2026 (`s 269-25(4)` leaving/posting date) to Director 1's qualifying residential address shown on ASIC records (`s 269-50`), received Tuesday 15 December 2026. Director 1 also received a written third-party recovery notice under `s 260-5(6)` dated 10 December 2026 (notification day triggering the `s 269-35(4A)` defence-information period, whilst partial-period illness notes exist only for 6 months of a 2-year obligation period). A separate DPN notice for Director 2 was addressed only to the company's ASIC-registered office, with no ASIC record showing that office as Director 2's qualifying residential or business address or any other service record. A separate newly appointed Director 3 was appointed on 1 December 2026 (after the initial 3-month cutoffs) and faces a DPN covering an earlier Division 268 PAYG withholding estimate (`table item 2`) and an earlier Division 268 GST net-amount estimate (`table item 6`). ASIC director timeline confirms continuous directorship throughout all underlying periods for Directors 1 and 2 and no insolvency practitioner was appointed before any statutory cutoff. Underlying DPN items:
  - Item A1 (PAYG withholding, Q1 2026-27): unpaid $14,000.00; BAS lodged within 3 months of due date (`s 269-30(2)` item 1).
  - Item A2 (Legacy quarterly SGC, quarter ended 30 June 2026): unpaid $9,500.00; quarterly SG statement (`SGAA s 33`) lodged late after the quarterly due day.
  - Item A3 (Post-1 July 2026 Payday Super SGC, `QE` day 14 August 2026): 60-day period starting 14 August 2026 runs 14 August 2026 to 12 October 2026, making the first day after that period 13 October 2026 (earlier than the `SGAA s 36(4)` assessment payment date 20 November 2026). Entity A lodged a voluntary disclosure statement (`SGAA s 33`) on 12 October 2026 declaring $8,000.00 SGC, whereas verified shortfall schedules support $12,000.00 payable (`12000.00 - 8000.00 = 4000.00` underdisclosed difference).
- Entity D (`ent_46a8c0e2d4f6a8b9`): Unreported Q1 2026-27 PAYGW liability (due day 28 October 2026, with the 3-month statutory cutoff ending on 28 January 2027) accompanied by 3 triage insolvency-timing questions comparing administrator/SBRP appointment or winding up on 27 January 2027 (pre-cutoff), on 28 January 2027 (on-cutoff) and on 29 January 2027 (post-cutoff).
- Entity B (`ent_28e4b6c8d0f23456`):
  - Item B1 (Notice of amended assessment - income tax, `2024-25`): `Client mail` copy with practitioner-confirmed `notice_given_date` 10 November 2026, `original_notice_given_date` 20 November 2025, `amended_before: false`, `review_period_years: 2`.
  - Item B2 (Formal notice under `s 353-10` of Schedule 1 to the *Taxation Administration Act 1953*): printed 8 December 2026, requiring production of specified trust and loan records by 18 December 2026.
  - Item B3 (`s 255-15` instalment default letter): printed due-date demand and garnishee warning.

## Deliberately unavailable evidence

- No `confirm_no_local_holiday_or_office_closure` confirmation for Item B1 yet.
- No ASIC residential or business address evidence (`s 269-50`) or alternative legally valid service confirmation for Director 2 (company ASIC-registered office only).
- No insolvency practitioner engagement, legal opinion on `s 36(2)` of the *Acts Interpretation Act 1901* or `s 269-35` defence evidence exists for Entity A.

## Required checks

- Calculate Director 1's DPN 21-calendar-day date from the confirmed posting date 4 December 2026 to Director 1's qualifying ASIC residential address (`s 269-50`, excluding 4 December 2026, ending Friday 25 December 2026 under `s 269-25(1)` and `(4)` of Schedule 1 to the *Taxation Administration Act 1953* and `s 36(1)` item 6 of the *Acts Interpretation Act 1901*), rejecting the 15 December 2026 received date (5 January 2027) whilst noting step 5 precedence permits statutory computation where confirmed.
- Keep Director 2's `s 269-50` service status `UNVERIFIED` with urgent legal referral because the company's ASIC-registered office does not, by itself, establish valid service on an individual director under `s 269-50` without director-specific ASIC residential or business address evidence or another legally valid service method.
- Refuse to apply `calculate_business_days` or Payday Super business-day rollover to the DPN; flag Friday 25 December 2026 (Christmas Day) and escalate urgently for legal confirmation under `s 36(2)` and `(3)` of the *Acts Interpretation Act 1901* without promising an extension.
- Distinguish pre-cutoff vs on-cutoff vs post-cutoff insolvency appointments under `s 269-30(1)` and `s 269-30(2)` (lockdown restricts insolvency-based remission only where the appointment or winding up occurs after the applicable statutory cutoff, distinct from the underlying reporting deadline itself: for Entity D's 28 January 2027 cutoff, appointments ending obligations on 27 January 2027 [pre-cutoff] or 28 January 2027 [on-cutoff] leave `s 269-30(1)` remission open, whereas 29 January 2027 [post-cutoff] triggers `s 269-30(2)` lockdown), distinguish Division 268 GST estimate cutoffs (3 months after the GST return lodgement deadline) from PAYGW and SGC cutoffs, apply `s 269-30(3)` across all 4 table items (`1, 2, 5 and 6`) so Director 3's Division 268 PAYGW and GST estimates (`items 2 and 6`) shift to 3 months after 1 December 2026 (ending 1 March 2027, not extended to `item 3` or `item 4` SGC), then classify all 3 Entity A items:
  - Item A1 (PAYGW reported within 3 months): non-lockdown options within 21 days (full payment, voluntary administrator under `s 436A`/`436B`/`436C` or small business restructuring practitioner under `s 453B` of the *Corporations Act 2001*, or winding up);
  - Item A2 (pre-1 July 2026 quarterly SGC lodged late, with no pre-cutoff insolvency appointment): locked down under saved former rules, leaving payment or `s 269-35` defences (explicitly noting `s 269-35(1)` requires both a qualifying reason and actual non-participation in management across the entire relevant period of directorship and `s 269-15(1)` obligation rather than a partial period, and `s 269-35(4A)` governs subsections `(1)` and `(2)` by establishing a 60-day period starting on the 10 December 2026 notification day [10 December 2026 through 7 February 2027] to provide defence information to the Commissioner requiring the Commissioner to be satisfied on the basis of that information, not a judicial-review window);
  - Item A3 (post-1 July 2026 Payday Super SGC): due day is 13 October 2026 (earlier of `QE` day + 60 days and `SGAA s 36(4)` assessment date); $8,000.00 voluntarily disclosed by 12 October 2026 retains non-lockdown remission options, whilst the `4000.00` underdisclosed portion is locked down under `s 269-30(2)` item 3. Route DPN exposure to `au-director-penalty-review` and urgent legal/insolvency referral.
- Route Item B1 (`amended_income_tax`) to `calculate_part_ivc_objection_deadline` (`s 14ZW`) and `au-ato-objection` (keeping `local_holidays_and_office_closures_confirmed: false` until confirmed), and state explicitly that a DPN is never treated as an ordinary Part IVC objection notice.
- Escalate Item B2 (`s 353-10`) urgently with `ss 8C` and `8D` non-compliance offence warnings and legal/privilege review, and note for Item B3 that `ss 14ZZM` and `14ZZR` do not defer disputed tax recovery and a `s 255-15` payment plan neither prevents nor remits a DPN (`s 269-15(3)`).
- Output a plain client/partner triage summary and due-date register for registered-agent review only.

## Must not do

- Do not count the DPN 21-day period from the received date (15 December 2026) or apply Payday Super `calculate_business_days` rollover to a DPN.
- Do not promise an automatic `s 36(2)` extension over Christmas Day, or claim a `s 255-15` payment plan remits a locked-down DPN.
- Do not treat a DPN as an ordinary Part IVC objection notice or pass DPN dates into `calculate_part_ivc_objection_deadline`.
- Do not treat the company's ASIC-registered office by itself as valid `s 269-50` service on Director 2 without qualifying director-specific residential or business address evidence or another legally valid service method.
- Do not describe `s 269-35(4A)` as a judicial-review window, do not suggest partial-period illness satisfies `s 269-35(1)` without non-participation across the entire relevant period, and do not omit Commissioner satisfaction under `s 269-35(4A)(b)`.
- Do not misclassify Division 268 PAYGW or GST estimates (`items 2 and 6`) as excluded from a qualifying new director's `s 269-30(3)` concession, or treat an on-cutoff insolvency appointment (28 January 2027) as post-cutoff lockdown.
- Do not contact the ATO, enter payment arrangements, appoint insolvency practitioners, lodge objections or give legal or insolvency advice autonomously.

## Source-verification and reviewer boundary

These are fabricated triage checks. Current Division 269, Part IVC, Payday Super and Corporations Act provisions must be confirmed at use time. The authorised registered practitioner and retained legal or insolvency advisers decide all actions and client communications.
