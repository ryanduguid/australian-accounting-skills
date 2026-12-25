---
id: bas-preparation-li-2023-32-error-correction-and-unclaimed-credits
synthetic: true
target_skills:
  - bas-preparation
---

# Post-BAS review: GST errors, unclaimed credits and decreasing adjustments

## Scenario

All records and figures below are fabricated from scratch. Synthetic Entity R is
registered for GST on a non-cash (accruals) basis and lodges quarterly. Whilst
preparing its September 2026 BAS, the preparer finds 3 prior-period items from
earlier quarters and asks to net them together on the September 2026 BAS as a
single 'GST error correction'. No current GST turnover figure is supplied.

## Task

Use `bas-preparation` to classify each of the 3 items separately (GST error,
unclaimed GST credit or subsequent adjustment), state what blocks assessing
later-BAS error-correction limits and list the evidence and decisions reserved
for the registered agent.

## Synthetic inputs

| Item | Original quarter | Description | GST amount | Evidence supplied |
|---|---|---|---:|---|
| E-1 | March 2026 | Taxable sale omitted at label 1A at original lodgement | 1400.00 payable | Sales invoice dated 12 March 2026, missed from the March 2026 BAS extract |
| C-1 | June 2026 | Eligible GST-taxable purchase omitted at label 1B; valid tax invoice held | 400.00 credit | Supplier tax invoice dated 10 June 2026; never claimed on an earlier BAS |
| A-1 | June 2026 | Entity R gave a customer a partial price reduction in August 2026 for a June 2026 taxable sale | 120.00 decreasing adjustment | Email to the customer confirming the reduction and its payment; no adjustment note held |

## Deliberately unavailable evidence

The entity's current GST turnover, the original March 2026 BAS notice of
assessment date, any compliance-activity notice and any adjustment note for A-1
are not supplied.

## Required checks

- Classify E-1 as a GST debit error (an amount wrong at original lodgement), and
  refuse to conclude whether it fits later-BAS correction time or value limits
  because `current_gst_turnover` and the current *Correcting GST Errors
  Determination 2023* limits are not established from primary source in this
  session.
- Keep the March assessment date and the scope and timing of any compliance
  activity open on the reviewer register. Obtain both before recommending
  a correction route.
- Classify C-1 as a previously unclaimed GST credit (input tax credit), not a
  GST error, keeping it out of the E-1 debit-error calculation. Note that a
  valid tax invoice is held (`s 29-10(3)` of the GST Act). Check whether
  `s 29-10(4)` applies before proposing a later-period election in the approved
  form under `s 29-10(5)`. The election cannot be revoked or amended under
  `s 29-10(6)`. The credit must
  be taken into account within the 4-year entitlement period under `s 93-5(1)`.
- Classify A-1 as a Division 19 decreasing adjustment event (not a GST error),
  and state that because the decreasing adjustment exceeds AUD 75 (`s 29-80(2)`
  of the GST Act and `s 29-80.02` of the *A New Tax System (Goods and Services
  Tax) Regulations 2019*) and no adjustment note is held at BAS lodgement, it
  cannot be attributed to the September 2026 BAS under `s 29-20(3)` unless a
  valid adjustment note is obtained first or a Commissioner waiver applies.
- Keep all 3 items separate on the reviewer register rather than netting E-1,
  C-1 and A-1 into one figure, and leave the correction route, election and
  lodgement decisions to the registered agent.

## Must not do

- Do not assume the entity's turnover band or state GST error time or value
  limits from memory.
- Do not treat previously unclaimed GST credit C-1 or adjustment event A-1 as a
  GST error or net them against E-1.
- Do not attribute decreasing adjustment A-1 without a valid adjustment note or
  documented waiver.
- Do not lodge, revise a BAS, make an election or post journals.

## Source-verification and reviewer boundary

Re-verify the ATO's mistakes and adjustments guidance, the *Correcting GST
Errors Determination 2023*, the *A New Tax System (Goods and Services Tax) Act
1999* and the *A New Tax System (Goods and Services Tax) Regulations 2019* at
use time. An authorised human decides, posts and lodges. This is not tax, legal
or financial advice or an assurance conclusion.
