# P42b: owner UI plan checked against the driver scenarios (owner side)

**Status: ESTIMATES. This is a reading of a plan against hypothetical scenarios. It is not a test and not a measurement.** The 80 scenarios were written by a model (session P44) and are not records of real drivers or households (`docs\design\scenarios\P44-driver-scenarios.md` line 3). The "with the plan" counts below are my estimates from `docs\design\UI-PLAN.md` §B1-§B2; no screen was run. The "without the app" counts are copied from the scenarios' summary table (P44 file, "Summary table (a)", lines 1504-1586).

Session: helper of P42b, kind read, Sonnet. Written 2026-12-08.

## Method and limits

- **In scope:** a scenario with at least one problem tagged `[owner]` or `[both]` (tags are per scenario, in field 5). A problem is an owner/both problem if it carries that tag in at least one scenario. By that rule 79 of 80 scenarios and 44 of 55 problems are in scope.
- **Verdict** is judged on the owner/both problems of the scenario only: solved (every one has an owner-side path in B1/B2), partly solved (some do, or the path misses a part), not solved (none), outside the product (the P44 file itself says "not in the definition" for the whole scenario).
- **After-counts** are for the scenario as a whole with the app, taking the driver side as the definition states it (the scenario's own field 8 cites). The driver's screens are not designed, so the driver-side steps are guessed from the definition lines, not from a plan. Owner-side page ids come from §B2.
- Plan page ids: `home inbox flag evidence decision find setup-* day month trip live driving face-checks money payrun payments payment record-payment balances loan rewards ledger household hh-* edit-* delegates export recovery end-employment spot-check`.
- **Out of scope until the driver side is designed**: DRV-S003 (scenario); DRV-P06, DRV-P09, DRV-P13, DRV-P28, DRV-P36, DRV-P37, DRV-P40, DRV-P41, DRV-P44, DRV-P51, DRV-P54 (problems).
- Feature meaning for OW ids was taken from `docs\learning\P42-ui-learning-record.md` §1 (rows OW-06 to OW-49). Not found in any OW row or B1 spot: a list of fuel fills or odometer readings, a service history (FUEL-027), completed-checklist results or fault reports (WF-25), a rule-change history with effective dates. That is where the gaps below come from.

## Verdicts

| Verdict | Scenarios |
|---|---|
| solved | 44 |
| partly solved | 28 |
| not solved | 2 |
| outside the product | 5 |
| Total in scope | 79 |

## Totals, before and after (79 scenarios, estimates)

| Measure | Without the app (file counts, 79 scenarios) | With the plan (estimate) | Change |
|---|---|---|---|
| Steps | 363 | 260 | -103 (-28%) |
| People to reach | 121 | 75 | -46 (-38%) |
| Things to remember or keep | 222 | 95 | -127 (-57%) |
| Waiting | 111 | 36 | -75 (-68%) |
| Error or dispute points | 245 | 127 | -118 (-48%) |

The file counts are per scenario; sums are over the 79 in-scope scenarios only (the file's totals for 80 minus DRV-S003's 4, 2, 3, 1, 2). The "outside the product" rows are carried over unchanged.

## One row per scenario (before → after)

| Id | Title | Verdict | Owner-side path in the plan (page ids) | Steps | People | Remember | Waiting | Error / dispute points |
|---|---|---|---|---|---|---|---|---|
| DRV-S001 | First day: joining a household | partly solved | setup-signup > setup-invite > home chain > decision (accept profile) > hh-driver (contract, licence mark); terms live in edit-shift, edit-rule. No page holds the agreed terms as one record. | 7 → 4 | 3 → 1 | 6 → 2 | 1 → 1 | 4 → 2 |
| DRV-S002 | Understanding what is watched and what the rules are | partly solved | hh-driver consent marks (OW-55); the notice itself is the driver side. Owner cannot see "told on date X" except through the contract mark. | 4 → 3 | 1 → 1 | 3 → 1 | 0 → 0 | 3 → 1 |
| DRV-S004 | First face-check enrolment, and the choice to refuse | solved | setup-face (code) > hh-driver face settings (edit-rule face) > face-checks | 3 → 3 | 1 → 1 | 1 → 1 | 0 → 0 | 2 → 1 |
| DRV-S005 | Licence expires or is renewed | solved | inbox (licence item 30 days, urgent on the day) > hh-driver status mark; leave day via inbox > decision | 5 → 2 | 2 → 1 | 3 → 1 | 3 → 1 | 3 → 1 |
| DRV-S006 | New phone after the old one is lost, stolen or broken | solved | inbox > decision (approve new phone) > hh-driver | 4 → 3 | 2 → 1 | 3 → 1 | 2 → 1 | 2 → 1 |
| DRV-S007 | The owner changes the hours, the pay rate or a rule | partly solved | edit-shift / edit-rule save the new term. No effective-from date or change list appears among the page things. | 4 → 4 | 2 → 1 | 3 → 2 | 1 → 0 | 3 → 2 |
| DRV-S008 | An ordinary morning: starting work and arriving on time | solved | home Today card > day (timeline) > month | 5 → 3 | 1 → 0 | 2 → 0 | 0 → 0 | 2 → 1 |
| DRV-S009 | Arriving late: transport failure, a jam, oversleeping | partly solved | home Today (not started past grace) > day > month; no advance "I will be late" signal reaches the owner (needs the driver side) | 6 → 4 | 2 → 1 | 2 → 1 | 2 → 1 | 3 → 2 |
| DRV-S010 | "I was there": a dispute about whether and when he arrived | solved | day timeline > day evidence link > evidence | 5 → 3 | 2 → 1 | 3 → 1 | 0 → 0 | 4 → 1 |
| DRV-S011 | Forgetting to start or to end the working day | solved | home Today (open past the cap) > day (correct with a reason) > payrun step 1 (open duty) | 5 → 3 | 1 → 1 | 3 → 1 | 0 → 0 | 3 → 1 |
| DRV-S012 | A long day: staying late, waiting, overtime | solved | month > day > inbox flags > payrun step 1 (hour-flag kinds) | 5 → 4 | 2 → 1 | 4 → 1 | 3 → 0 | 4 → 2 |
| DRV-S013 | The weekly rest day: called in anyway | solved | month (rest-day mark) > day; inbox flag for a worked rest day | 4 → 3 | 1 → 1 | 3 → 1 | 1 → 0 | 3 → 2 |
| DRV-S014 | Asking for leave (a wedding, a funeral, a sick child) | partly solved | inbox > decision (leave) > month. No leave balance page; the month legend counts days used. Cover for the days not covered (P38). | 5 → 4 | 2 → 1 | 4 → 2 | 3 → 1 | 3 → 2 |
| DRV-S015 | A public holiday, Eid and Ramadan | partly solved | month (holiday class) > rewards (rules); an Eid bonus as a custom has no page (outside definition) | 4 → 4 | 1 → 1 | 3 → 2 | 1 → 1 | 3 → 2 |
| DRV-S016 | Falling ill, or a family emergency, in the middle of the shift | partly solved | inbox > decision (leave); mid-shift emergency leave is not in the definition, so no owner path for it | 5 → 4 | 3 → 2 | 3 → 2 | 2 → 1 | 3 → 2 |
| DRV-S017 | A substitute drives for a day | outside the product | none (a substitute is not a role in the definition) | 4 → 4 | 3 → 3 | 3 → 3 | 1 → 1 | 3 → 3 |
| DRV-S018 | "Where are you?": the owner checks in during the day | solved | home Today > live; home Driver card (call, WhatsApp) | 5 → 2 | 1 → 0 | 1 → 0 | 1 → 0 | 3 → 1 |
| DRV-S019 | The daily check that the right person is driving | solved | home Today > day > face-checks | 3 → 2 | 1 → 0 | 1 → 0 | 0 → 0 | 2 → 1 |
| DRV-S020 | The face check does not accept him | solved | inbox > decision (confirm presence / leave as flag) | 3 → 3 | 2 → 1 | 1 → 1 | 1 → 1 | 2 → 1 |
| DRV-S021 | Feeling watched, and the wish to say "no" | solved | hh-driver consent marks; live shows "not offered" off duty | 3 → 2 | 2 → 1 | 1 → 1 | 0 → 0 | 2 → 1 |
| DRV-S022 | The car stays at the driver's house overnight | not solved | none: D-40 off-duty car use is an open risk; live is "not offered" off duty | 4 → 4 | 1 → 1 | 2 → 2 | 0 → 0 | 3 → 3 |
| DRV-S023 | The school run | partly solved | home Today > live; day > trip (stops, waiting); edit-checklist (school-run template). Who was told what is not recorded (P50). | 5 → 3 | 2 → 1 | 2 → 1 | 2 → 1 | 3 → 2 |
| DRV-S024 | Drop at the office and a long wait | solved | day > trip (waiting) > month | 5 → 3 | 1 → 0 | 2 → 1 | 4 → 0 | 2 → 1 |
| DRV-S025 | An errand: bank, pharmacy, groceries, a courier | solved | inbox > decision (errand, expense) > balances (float); inbox daily evidence-gap item | 5 → 4 | 2 → 1 | 4 → 1 | 3 → 1 | 4 → 1 |
| DRV-S026 | A new stop or an unnamed place; the plan changes mid-trip | solved | day > trip (stops, partial, unmatched) ; household > hh-places > edit-place for a new place | 4 → 3 | 1 → 1 | 2 → 1 | 1 → 0 | 3 → 1 |
| DRV-S027 | An address he does not know | partly solved | owner side limited to edit-place and setup-all map packs; the fix lies on the driver side (not designed) | 4 → 4 | 2 → 1 | 2 → 1 | 2 → 1 | 2 → 2 |
| DRV-S028 | A road closure, a procession, a bad jam | solved | inbox (traffic effect sentence) ; home Needs-you when urgent | 5 → 2 | 2 → 0 | 1 → 0 | 2 → 0 | 2 → 1 |
| DRV-S029 | After a drop-off, the owner cannot find the car | solved | home Driver card > find (close mode) | 5 → 2 | 1 → 0 | 2 → 0 | 3 → 1 | 2 → 1 |
| DRV-S030 | The phone rings and buzzes while he drives | solved | home Today > live; home Driver card (call) | 4 → 2 | 2 → 0 | 1 → 0 | 0 → 0 | 3 → 1 |
| DRV-S031 | Two owners give different orders | not solved | none: delegates shows who sees records; nothing records who asked for what | 4 → 4 | 2 → 2 | 2 → 2 | 1 → 1 | 3 → 3 |
| DRV-S032 | An airport run at an odd hour | partly solved | inbox daily notice (duty outside window) > day; hours in payrun step 1. Night allowance not in the definition. | 5 → 4 | 1 → 1 | 2 → 1 | 3 → 1 | 3 → 2 |
| DRV-S033 | A trip out of the city, perhaps overnight | partly solved | day > trip; balances (float); inbox > decision (expense). Meals and lodging allowance not in the definition. | 5 → 5 | 2 → 1 | 5 → 3 | 2 → 1 | 4 → 2 |
| DRV-S034 | An unfair or unsafe demand, or being spoken to badly | outside the product | none (no driver note or safe channel; A8, WF-29) | 4 → 4 | 2 → 2 | 1 → 1 | 0 → 0 | 2 → 2 |
| DRV-S035 | Working where there is no signal | solved | home Today (neutral, "last synced"); month late-data mark | 5 → 2 | 1 → 0 | 3 → 0 | 2 → 1 | 2 → 1 |
| DRV-S036 | The phone dies, is lost or breaks in the middle of the day | solved | inbox (last-sync item, coverage-gap flag) > home Today neutral state | 5 → 3 | 2 → 1 | 2 → 1 | 3 → 1 | 3 → 1 |
| DRV-S037 | Running out of mobile data or phone storage | partly solved | home Today neutral state only; the driver's data cost is not addressed (not in the definition) | 4 → 3 | 1 → 1 | 2 → 1 | 1 → 1 | 1 → 1 |
| DRV-S038 | An ordinary fuel fill | partly solved | hh-car (fuel price); owner meets a fill only through flag > evidence (fuel variant). No page lists fills or odometer readings. | 5 → 3 | 1 → 1 | 4 → 2 | 1 → 0 | 4 → 2 |
| DRV-S039 | A slip that is missing, faded or unreadable | partly solved | flag > evidence (fuel variant) only; no fill list to open a day's fill from | 5 → 3 | 1 → 1 | 2 → 1 | 1 → 0 | 3 → 2 |
| DRV-S040 | Forgetting the odometer reading | partly solved | hh-car > spot-check; no page shows the odometer series | 4 → 3 | 1 → 1 | 3 → 1 | 0 → 0 | 3 → 2 |
| DRV-S041 | "Why is the car using so much fuel?" | solved | inbox > flag > evidence (fuel variant: gap in litres and Rs, baseline label) > confirm sheet | 5 → 4 | 2 → 1 | 5 → 1 | 2 → 0 | 5 → 2 |
| DRV-S042 | Someone else drives, or the phone is left behind | partly solved | inbox flag ("phone not with car") > evidence; hh-car > spot-check. Who held the keys not recorded (P50). | 5 → 4 | 2 → 1 | 3 → 2 | 0 → 0 | 4 → 3 |
| DRV-S043 | The morning vehicle check, and finding a fault | partly solved | edit-checklist (template) only; no page lists completed checks or fault reports | 4 → 4 | 1 → 1 | 3 → 2 | 0 → 0 | 3 → 2 |
| DRV-S044 | A new scratch or dent: who did it? | partly solved | edit-vehicle (reference photos, profile); no page shows dated condition photos | 5 → 4 | 1 → 1 | 2 → 2 | 0 → 0 | 3 → 2 |
| DRV-S045 | The workshop: service, repair, and the bill | partly solved | inbox > decision (expense approval). No service history or bill view. | 5 → 4 | 3 → 2 | 3 → 2 | 3 → 1 | 3 → 2 |
| DRV-S046 | A challan, a toll or a parking ticket | outside the product | none (fines, tolls, parking are not a feature) | 5 → 5 | 1 → 1 | 2 → 2 | 1 → 1 | 3 → 3 |
| DRV-S047 | Stopped by the police: the right papers | partly solved | inbox (licence item, solved) ; balances/decision for money the driver paid out. Police-stop help not in the definition. | 5 → 4 | 2 → 1 | 3 → 2 | 3 → 1 | 3 → 2 |
| DRV-S048 | Two cars, or a new car, in the household | partly solved | edit-vehicle, hh-car (per-vehicle profile and assignment); no per-vehicle history page | 4 → 3 | 1 → 1 | 4 → 2 | 0 → 0 | 3 → 2 |
| DRV-S049 | Pay day: the ordinary month end, paid in cash | solved | home Money card (payday) > money > payrun (stepper) > record-payment (cash) > payment | 6 → 5 | 1 → 1 | 5 → 1 | 2 → 1 | 5 → 2 |
| DRV-S050 | "That is not how many days I worked" | solved | month (day classes) > payrun step 1 (approve hours) > payslip lines | 5 → 3 | 1 → 1 | 4 → 1 | 1 → 0 | 4 → 2 |
| DRV-S051 | The owner pays late | solved | inbox daily money check (OW-49) ; home Money card | 5 → 3 | 2 → 1 | 3 → 1 | 4 → 1 | 3 → 1 |
| DRV-S052 | Being paid by bank or wallet: details, receipt, "received" | solved | money > payrun step 4 / record-payment (bank, wallet) > payments > payment timeline | 5 → 4 | 1 → 1 | 3 → 1 | 2 → 1 | 4 → 2 |
| DRV-S053 | Pay "arrived" in the owner's mind but not in the driver's hand | solved | home Money card (follow-up) > payments > payment (timeline, acts) | 5 → 3 | 2 → 1 | 2 → 1 | 3 → 1 | 4 → 1 |
| DRV-S054 | Asking for an advance | solved | inbox > decision (advance) > balances | 5 → 3 | 2 → 1 | 4 → 1 | 2 → 1 | 4 → 1 |
| DRV-S055 | A larger loan, repaid in instalments, and its changes | solved | balances > loan (plan, instalments, change plan) | 5 → 4 | 1 → 1 | 5 → 1 | 1 → 0 | 5 → 2 |
| DRV-S056 | A deduction from pay on an accusation | solved | inbox > flag > evidence > confirm sheet | 5 → 4 | 1 → 1 | 3 → 1 | 0 → 0 | 4 → 1 |
| DRV-S057 | Why is my pay lower than I expected? | solved | money > payrun (payslip lines) ; balances | 5 → 3 | 1 → 1 | 4 → 1 | 0 → 0 | 4 → 1 |
| DRV-S058 | Expense money: a float, and spending his own | solved | balances (float) ; inbox > decision (expense approval) ; ledger | 5 → 4 | 1 → 1 | 5 → 1 | 1 → 0 | 5 → 2 |
| DRV-S059 | "How much have I earned so far?" | solved | money (pay so far this period) | 4 → 2 | 1 → 0 | 4 → 0 | 1 → 0 | 3 → 1 |
| DRV-S060 | The month's statement: "Confirmed" or "Not confirmed" | solved | money (Statement, answer mark: confirmed / not confirmed) | 3 → 2 | 1 → 1 | 3 → 1 | 0 → 0 | 3 → 1 |
| DRV-S061 | A mistake: the wrong figure entered | solved | day (correction row with reason) ; ledger (voided rows struck through) | 4 → 3 | 1 → 1 | 2 → 1 | 0 → 0 | 3 → 1 |
| DRV-S062 | A record he forgot to make | solved | inbox daily (evidence-gap report) > day evidence | 4 → 3 | 1 → 1 | 3 → 1 | 1 → 0 | 3 → 1 |
| DRV-S063 | A bonus offered: "if you do well this month" | solved | rewards (budget and rules, goals) | 5 → 3 | 1 → 1 | 3 → 1 | 1 → 0 | 3 → 1 |
| DRV-S064 | A streak, his own progress, and a reward put on hold | solved | rewards (progress) ; inbox flag for a held reward | 4 → 3 | 1 → 1 | 3 → 1 | 1 → 0 | 3 → 1 |
| DRV-S065 | "You brake too hard": the owner's complaint about driving | solved | day > driving (weekly score, biggest change, 9 metrics beside averages) | 4 → 3 | 1 → 0 | 2 → 0 | 0 → 0 | 3 → 1 |
| DRV-S066 | Told he was speeding | solved | day > driving ; hh-car > edit-rule (driving limits) | 4 → 3 | 1 → 1 | 2 → 1 | 0 → 0 | 3 → 1 |
| DRV-S067 | An accident | solved | home emergency card (kind, time, place, call) | 6 → 2 | 3 → 0 | 3 → 0 | 3 → 0 | 4 → 1 |
| DRV-S068 | A breakdown or a flat tyre far from home | solved | home emergency card (breakdown) ; expense via inbox > decision | 5 → 2 | 3 → 1 | 3 → 0 | 4 → 1 | 3 → 1 |
| DRV-S069 | An unsafe moment: a threat, a robbery, a mob | partly solved | home emergency card ("other" kind); inbox last-sync and gap flags. A silent alarm is not in the definition. | 5 → 3 | 2 → 1 | 1 → 1 | 3 → 1 | 2 → 1 |
| DRV-S070 | The owner is away and he needs a decision or money | partly solved | delegates (record types) ; inbox > decision. No log of what a delegate decided. | 4 → 4 | 2 → 1 | 3 → 2 | 4 → 1 | 3 → 2 |
| DRV-S071 | The driver decides to leave: the final account | solved | hh-driver > end-employment (settlement lines, loan remainder choice) | 5 → 3 | 1 → 1 | 5 → 1 | 2 → 0 | 4 → 2 |
| DRV-S072 | Being let go suddenly, or replaced | partly solved | hh-driver > end-employment (dues); notice, reason and handover to a new driver not in the definition | 5 → 4 | 1 → 1 | 4 → 2 | 2 → 1 | 4 → 3 |
| DRV-S073 | Proof for someone else: a labour office, the police, a bank, a next employer | partly solved | household > hh-rules > export (owner export); the driver's own export is the driver side | 4 → 3 | 3 → 2 | 3 → 1 | 3 → 1 | 3 → 2 |
| DRV-S074 | A driver who works for two households | outside the product | none (two households at once is not in the definition) | 4 → 4 | 2 → 2 | 5 → 5 | 1 → 1 | 3 → 3 |
| DRV-S075 | A written notice he cannot easily read | partly solved | money statement answer mark; evidence plain explanation (English / Urdu). The owner cannot see that he understood. | 4 → 3 | 2 → 1 | 1 → 1 | 1 → 0 | 2 → 1 |
| DRV-S076 | An hour off in the middle of the day for his own errand | partly solved | inbox > decision (leave); an hour-off is not in the definition | 5 → 4 | 1 → 1 | 2 → 2 | 1 → 1 | 3 → 2 |
| DRV-S077 | A white lie about where he is | solved | home Today > live; inbox mock-location flag | 5 → 2 | 1 → 0 | 2 → 0 | 1 → 0 | 3 → 1 |
| DRV-S078 | A routine step skipped or half done (parking, locking, evening return) | partly solved | edit-checklist (park-and-lock template) only; no page shows which steps were skipped | 5 → 4 | 1 → 1 | 3 → 2 | 0 → 0 | 3 → 2 |
| DRV-S079 | Prayer and meal breaks while waiting | outside the product | none (breaks are not a state; home Today shows stopped / waiting only) | 4 → 4 | 1 → 1 | 2 → 2 | 2 → 2 | 3 → 3 |
| DRV-S080 | The owner takes a cut back after a talk | solved | ledger row > confirm sheet (withdraw a deduction) | 5 → 3 | 1 → 1 | 3 → 1 | 2 → 0 | 3 → 1 |

## Owner/both problems the plan does not solve

"Not solved" has no owner-side path in B1/B2. Each names what would be needed (named, not designed).

| Problem | What is missing | Page or feature it would need |
|---|---|---|
| DRV-P12 | The driver cannot put his side on record; the plan only gives the owner facts and the Confirmed / Not confirmed mark. The definition rules out a driver reply (A8, WF-29). | A driver note or reply with an owner-side view; needs a definition decision first. |
| DRV-P27 | Two owners give different orders; nothing records who asked for what. | An instruction log or shared task note visible to every owner; not in the definition. |
| DRV-P38 | Handover to a substitute or new driver is by word (S014, S016, S017, S072). | A routine / handover sheet per household; not in the definition. |
| DRV-P39 | Fines, tolls, parking have no agreed payer and no trip link (S024, S046, S066). | A charge record attachable to a trip; not in the definition. |
| DRV-P45 | No safe channel for an unfair or unsafe demand (S034). | A concern channel; ruled out by A8, the definition's non-goal. |
| DRV-P46 | Permitted personal use of the car is not told from misuse (S022). | Vehicle-use permission and an off-duty use view; D-40 records it as an open risk. |
| DRV-P50 | Who was told what, and who held the keys (S023, S031, S042, S078). | An instruction and key-holder log; not in the definition. |

Partly solved (the owner path exists but a part is missing), by problem id:

| Problem | Gap | Page or feature needed |
|---|---|---|
| DRV-P01 | Terms and rule changes: no effective-from date or change list among the things on `edit-shift` / `edit-rule` | change list and effective date on the existing edit pages |
| DRV-P14, P15, P16, P17 | The owner meets fuel and odometer only through a flag's evidence; no list of fills or odometer series | a fuel and odometer list per vehicle |
| DRV-P18, P19 | Checklists are defined (`edit-checklist`) but no page lists completed checks, skipped steps, fault reports or dated condition photos | a checklist-results and fault list; photos in the day evidence |
| DRV-P48 | Service history and bills not viewable | service history per vehicle (FUEL-027), `hh-car` has "maintenance and documents later" in OW-11 |
| DRV-P30, P52 | Leave balance, an hour off, mid-shift leave: not in the definition, only leave requests exist | extension of the leave item type, after a definition decision |
| DRV-P20 | What a delegate decided in the owner's absence (S070) | a decision log on `delegates` |
| DRV-P24 | A silent or dead phone is shown as neutral state and a daily item, not as an alert with the car's last place | covered by OW-25 and OW-20; an urgent tier for it would be an owner rule (OW-17) |
| DRV-P33 | Owner cannot see that the driver understood a notice | none beyond the answer mark |
| DRV-P49 | Owner export exists; the driver's own proof is the driver side | driver self-export (PRV-017), driver screens |

## Amendments the plan would need

Ownership is from §B4.2 (the file owner of the page).

| Page id | Piece | Amendment |
|---|---|---|
| `edit-shift`, `edit-rule` | household | Show an effective-from date and a short list of earlier values (S007, S066, P01). |
| new page `fuel-log` (reached from `hh-car`, which is full at 4 things) | household | A per-vehicle list of fills and odometer readings, with the missing-slip case (S038-S040, S042, S048). |
| `day` day-evidence link and `evidence` | day (page `day`) and home (page `evidence`) | Show the completed checklist steps, skipped steps, fault reports and condition photos for the day (S043, S044, S078). Two pieces are involved; the contract between them would need adding to §B4.3. |
| `hh-car` / `edit-vehicle` | household | A service-history entry per vehicle (S045, S048); definition row FUEL-027. |
| `decision`, `inbox` | home | If the definition adds mid-shift leave or an hour off, one more leave variant (S016, S076); not before. |
| `delegates` | household | A list of decisions a delegate took (S070). |
| data stand-in for all of the above | data | New stand-in records for these lists in `data\stand-in.js` (owned by `data`). |

Items that need a definition decision first and so are not amendments yet: a driver reply (P12), an instruction log (P27, P50), a handover sheet (P38), a charge record (P39), a concern channel (P45), off-duty use (P46).


DONE 2026-12-08 00:31 +0500
