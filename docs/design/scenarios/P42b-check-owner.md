# P42b check: owner UI plan against the owner scenarios

**Read this first.** These are ESTIMATES made by a language model (Sonnet reader, helper of P42b) by reading `docs\design\UI-PLAN.md` Part B (B0, B1, B2, B4.2 page ownership) against the 82 hypothetical scenarios of `docs\design\scenarios\P43-owner-scenarios.md`. They are not a test and not a measurement: nothing was run, no prototype was opened, no person used the plan. The 'without' counts (W) are the scenario file's own (its field 6, taken from its section 3 table; the file says they are its author's judgement). The 'with' counts (A) are my estimate of the same situation under the plan's paths. Every page id is from B2. I did not read the product definition or the prototype.

**Rules I applied.** The verdict covers the owner's problems in the scenario. solved: every problem has a path in the plan. partly solved: at least one has a path and at least one does not. not solved: the product has the feature (a definition area exists) but the plan has no page or feature for it. outside the product: the scenario file itself marks it 'not in the definition' (or the definition puts it later). Driver-tagged problems that a neutral record answers (P80, P81) count as solved when the plan keeps that record; 'driver knows' problems (P82, P73) rest on the driver app, which is not in this plan. The file gave a 'without' count for every measure, so no '—' appears. Columns: steps, people to reach, things to remember, waiting points, error or dispute points, each as W/A.

| Id | Scenario | Verdict | Path in the plan | Steps W/A | People W/A | Remember W/A | Wait W/A | Err W/A |
|---|---|---|---|---|---|---|---|---|
| S001 | Hiring a driver for the first time | partly solved | setup-invite > home chain > decision (accept profile, integrity level, thumbnails) > hh-driver (licence mark). Reference check (P74) not covered | 7/5 | 3/2 | 4/1 | 2/1 | 4/2 |
| S002 | The driver's licence runs out | partly solved | inbox (30-day daily, urgent on the day) > hh-driver licence mark. No substitute (P12) | 6/2 | 2/1 | 2/1 | 2/1 | 3/1 |
| S003 | Agreeing the terms of work | partly solved | home chain > hh-driver (contract, waiting node) + edit-shift (preset) + edit-rule (pay). Driver-side clarity (P82) rests on the driver app | 5/5 | 1/1 | 4/1 | 0/1 | 4/2 |
| S004 | Telling the driver where and when he is needed | solved | home chain > edit-place, edit-shift; home Today card shows arrival | 5/4 | 1/1 | 3/1 | 1/0 | 3/1 |
| S005 | The first week with a new driver | partly solved | home Today > day > month, driving; hh-car > spot-check. No hiring track record (P74) | 5/3 | 4/1 | 3/1 | 0/0 | 3/1 |
| S006 | A second family member also directs the driver | partly solved | hh-rules > delegates (record types); inbox/home alerts reach every owner. No instruction channel, so conflicting instructions (P76, P69) remain | 5/4 | 3/1 | 3/1 | 1/0 | 4/2 |
| S007 | A second car or a second driver in the household | solved | home chain > edit-vehicle (assignment) > hh-car per vehicle; ledger rows | 5/4 | 2/1 | 4/1 | 0/0 | 4/1 |
| S008 | A new driver replaces the old one | partly solved | household > hh-driver > end-employment (settlement); home chain re-run; places/shifts persist. Car condition at handover (P37) not covered | 6/6 | 3/2 | 5/2 | 1/0 | 4/2 |
| S009 | An ordinary working day | solved | home Today card (fused line) > day | 6/1 | 1/0 | 3/0 | 0/0 | 3/1 |
| S010 | The driver is late in the morning | solved | inbox urgent (no duty start past grace) > home Today > home Driver card call; month grid counts lateness | 6/2 | 2/1 | 2/0 | 2/0 | 3/1 |
| S011 | The driver does not come and cannot be reached | partly solved | inbox urgent (not started) > home Today with last-sync age > Driver card call. No stand-in (P12) | 7/3 | 3/1 | 3/1 | 3/1 | 3/1 |
| S012 | Argument over "I was on time" | solved | home Today > day timeline (arrival record); correction with reason on day | 5/2 | 2/1 | 2/0 | 0/0 | 4/1 |
| S013 | The driver forgets to end the day, or the day is left open | solved | home Today (open past cap) > payrun step 1 (open-duty flag) > day correction | 5/3 | 1/1 | 2/0 | 0/0 | 3/1 |
| S014 | Work on a rest day or a holiday | solved | day / month (rest-day class) > payrun step 1 hour flags; edit-shift rest day and preset | 6/3 | 1/1 | 3/1 | 0/0 | 4/1 |
| S015 | Planned leave | partly solved | inbox > decision (leave request) > month grid. No substitute (P12) | 6/3 | 2/1 | 3/1 | 1/0 | 4/2 |
| S016 | The driver falls sick or has a family emergency; a stand-in is needed | outside the product | Only the driver's own leave is in the definition; no stand-in. day/month show the absence record | 6/5 | 3/3 | 3/2 | 2/2 | 4/3 |
| S017 | A long day: the wedding, the airport, the late return | solved | day timeline > payrun step 1 (overtime flags); edit-shift cap and preset | 6/2 | 1/1 | 3/0 | 1/0 | 4/1 |
| S018 | Month end: agreeing how many hours he worked | solved | money > payrun step 1 (approve hours) with month grid | 6/2 | 1/1 | 4/1 | 0/0 | 4/1 |
| S019 | A mistake in the day has to be corrected | solved | day (correct with a reason) > ledger voids and notes; evidence shows the prior value | 5/2 | 1/1 | 2/0 | 0/0 | 3/1 |
| S020 | The hours change for a season (Ramadan, summer school) | partly solved | home chain / hh-places > edit-shift. Plan names no effective-from date or version history for a shift change | 5/3 | 1/1 | 3/1 | 0/0 | 3/2 |
| S021 | Where is the car right now? | solved | home Driver card > find (or Today > live) | 5/1 | 3/0 | 1/0 | 2/0 | 2/0 |
| S022 | Suspecting a detour or personal use during the working day | solved | home Today > day > trip (stops, distance, waiting) / month | 5/3 | 3/0 | 2/0 | 1/0 | 3/1 |
| S023 | The driver waits for hours while the owner is busy | solved | day > trip (waiting) > payrun hour flags | 6/2 | 1/0 | 2/0 | 2/0 | 3/1 |
| S024 | Finding the driver after a drop-off in a crowded place | solved | home Driver card > find (arrow, distance range, close mode) | 6/1 | 1/0 | 1/0 | 2/0 | 2/0 |
| S025 | The owner needs the driver outside his hours | solved | home Driver card > call / find (off-duty find session, 15 min) | 6/2 | 2/1 | 2/0 | 2/0 | 3/1 |
| S026 | Reaching the driver quickly while he is driving | partly solved | home Driver card (call, WhatsApp, 1 tap). Voice or text instructions still misunderstood (P69) | 5/1 | 1/1 | 2/0 | 2/0 | 2/1 |
| S027 | Sending the driver to a place he has not been to before | partly solved | edit-place + find + live. No page to send a destination to the driver (P21 partly) | 6/4 | 2/1 | 2/1 | 1/0 | 3/2 |
| S028 | An out-of-town trip with a night away | partly solved | day > trip; balances (float); inbox > decision (expense approval). No trip allowance rule (P13, P22) | 6/5 | 1/1 | 4/2 | 0/0 | 4/2 |
| S029 | The school run: are the children safe and on time? | partly solved | home Today > day > trip; inbox late alert; edit-checklist school run; delegates for the spouse. Family share of the trip is later (P78 partly) | 5/2 | 3/0 | 2/0 | 1/0 | 3/1 |
| S030 | The driver uses the car for himself outside duty hours | outside the product | Definition leaves off-duty car use out (D-40, D-50). Only the OW-36 'duty outside the window' notice in inbox daily | 5/5 | 2/2 | 2/2 | 0/0 | 3/3 |
| S031 | The driver carries paid passengers in the owner's car | partly solved | day > trip (purpose, passengers) / month; inbox daily distance notice. Paid passengers not detected (P25) | 5/3 | 2/1 | 1/1 | 0/0 | 3/2 |
| S032 | Someone other than the driver is at the wheel | partly solved | day > face-checks; inbox > flag (face flag) / decision (confirm presence). Start-of-duty only (P26 partly) | 5/2 | 2/1 | 1/1 | 0/0 | 2/2 |
| S033 | A complaint, a fine or a police question: who drove and where? | solved | day > trip (trail, 90 days) > month 'fetch from archive' > export | 5/3 | 2/1 | 2/0 | 1/0 | 3/1 |
| S034 | An ordinary fuel fill | partly solved | day timeline records; inbox > flag > evidence (fuel variant). No plain per-fill list or reconciliation view named in B1 (P58 via balances float) | 6/3 | 1/1 | 4/2 | 0/0 | 4/2 |
| S035 | The car drinks more petrol than it should | partly solved | inbox > flag > evidence (fuel bundle, baseline provisional or established). No consumption trend over months (P33) | 6/3 | 2/1 | 3/1 | 1/0 | 4/2 |
| S036 | A fuel receipt that does not add up | solved | inbox > flag > evidence (receipt crop; price-above-notified rule from hh-car > edit-rule) | 6/3 | 1/0 | 3/1 | 0/0 | 4/1 |
| S037 | The odometer: is the driver telling the truth about kilometres? | solved | hh-car > spot-check (camera, reading); flag for a lower reading | 6/2 | 1/0 | 3/0 | 0/0 | 3/1 |
| S038 | The morning check of the car | partly solved | hh-places > edit-checklist (morning check). Results appear only as day records; B1 does not name a checklist-result row | 5/2 | 1/0 | 2/1 | 0/0 | 3/2 |
| S039 | Service and repair history | not solved | No service-history page in B1 or B2 (FUEL-027 is in the definition) | 6/6 | 2/2 | 3/3 | 1/1 | 3/3 |
| S040 | Registration, tax, insurance and fitness papers | outside the product | Vehicle documents are 'later' in the definition (FUEL-026); no page | 6/6 | 2/2 | 4/4 | 2/2 | 2/2 |
| S041 | A scratch or dent appears | outside the product | No condition record or damage photo in the definition | 6/6 | 3/3 | 2/2 | 0/0 | 4/4 |
| S042 | A traffic fine, a challan or a parking ticket arrives | outside the product | Fines are not in the definition. Trail on day / trip (see S033) helps P27 only | 6/5 | 2/2 | 3/3 | 1/1 | 4/3 |
| S043 | An accident | solved | push > home top card (emergency kind, time, place, Call) > find | 6/2 | 4/1 | 3/0 | 3/0 | 4/1 |
| S044 | The car breaks down on the road | solved | push > home emergency card (breakdown) > find; inbox > decision (expense approval) | 6/3 | 3/1 | 2/1 | 3/0 | 3/1 |
| S045 | The driver's phone is dead or has no signal | solved | home Today (neutral state with last-sync age); inbox daily 'silent over a duty day' | 6/1 | 3/0 | 1/0 | 2/0 | 2/1 |
| S046 | A road closure, a protest or a flood on the way | solved | inbox / home Needs-you (traffic effect sentence, urgent tier) | 6/1 | 3/0 | 1/0 | 2/0 | 2/1 |
| S047 | "He drives like a madman" | solved | day > driving (weekly score, biggest change, 9 metrics beside averages) | 6/2 | 2/0 | 2/0 | 1/0 | 3/1 |
| S048 | The driver falls ill while on duty | solved | push > home emergency card (other kind) > Call / find | 5/2 | 3/1 | 1/0 | 2/0 | 2/1 |
| S049 | Is it really the man I hired at the wheel? | partly solved | day > face-checks; setup-face; inbox > decision (manual confirm). Open substitution by the driver (P12) not covered | 5/2 | 3/1 | 1/1 | 0/0 | 3/1 |
| S050 | The driver fakes where he is | solved | inbox > flag (mock-location, integrity level) > evidence | 5/2 | 2/0 | 1/1 | 1/0 | 3/1 |
| S051 | The driver's phone is lost, broken or replaced | solved | inbox > decision (approve new phone; records refused while waiting) | 5/3 | 2/1 | 3/0 | 1/1 | 3/1 |
| S052 | The owner's own phone is lost or replaced | solved | household > hh-rules > recovery (3 paths); archive and ledger persist | 5/3 | 2/0 | 3/1 | 1/1 | 3/1 |
| S053 | Working out the month's salary | solved | home Money card > money > payrun (stepper) > statement | 7/3 | 1/1 | 5/0 | 0/0 | 5/1 |
| S054 | Paying the salary in cash | solved | payrun step 4 / record-payment (cash) > payment timeline (handshake) | 6/3 | 1/1 | 3/0 | 1/1 | 3/1 |
| S055 | Paying the salary by bank transfer, Raast or wallet | partly solved | record-payment (receipt crop) > payment timeline. Payee account entry and wrong digit happen in the bank app (P50) | 6/4 | 1/1 | 3/1 | 1/1 | 4/2 |
| S056 | "I did not receive it" | solved | home Money card > payments > payment (timeline, receipt, driver answer) | 6/2 | 2/1 | 2/0 | 2/1 | 4/1 |
| S057 | Remembering what has been paid and what is still due | solved | money > payments / balances / ledger | 5/2 | 1/0 | 4/0 | 0/0 | 3/1 |
| S058 | A part-payment, an overpayment or an advance on a month | solved | record-payment (kind carries purpose) > ledger; balances for carry-forward | 5/3 | 1/1 | 3/0 | 0/0 | 4/1 |
| S059 | A small advance in the middle of the month | solved | inbox > decision (advance, balances in view) > balances | 6/3 | 1/1 | 3/0 | 0/0 | 4/1 |
| S060 | A large loan repaid in instalments | solved | money > balances > loan (plan, instalments) | 6/3 | 1/1 | 5/1 | 0/0 | 5/1 |
| S061 | The loan plan has to change | solved | balances > loan > Change plan (plan versions) | 6/3 | 1/1 | 4/0 | 0/0 | 4/1 |
| S062 | Deducting for a real loss: damage, fuel or a missed duty | solved | inbox > flag > evidence > confirm sheet (deduction) | 6/3 | 1/1 | 2/0 | 0/0 | 4/1 |
| S063 | The driver disputes a deduction | solved | ledger row > confirm sheet (withdraw deduction) with reason; flag evidence | 6/3 | 1/1 | 3/1 | 1/0 | 4/2 |
| S064 | Cash for errands, fuel and repairs, and paying him back | solved | balances (float) + inbox > decision (expense approval) | 6/3 | 1/1 | 4/1 | 0/0 | 4/1 |
| S065 | An Eid bonus, or a reward for good work | solved | money > rewards (budget, goals, progress); inbox > decision (reward approval) | 5/3 | 1/1 | 2/1 | 0/0 | 3/1 |
| S066 | The driver asks for a raise | partly solved | hh-rules > edit-rule (pay); payrun keeps old rates. B1 names no effective date for a pay rate | 6/3 | 1/1 | 3/1 | 0/0 | 3/2 |
| S067 | "How much am I owed so far?" | solved | home Money card > money (this period, pay so far) | 6/1 | 1/0 | 3/0 | 0/0 | 3/1 |
| S068 | The driver leaves with notice, or is let go: the final settlement | partly solved | household > hh-driver > end-employment (settlement lines, loan remainder). Keys and car condition (P37) not covered | 6/4 | 1/1 | 6/2 | 1/0 | 5/2 |
| S069 | The driver leaves abruptly, owing money | partly solved | end-employment (negative result = receivable) > ledger. No stand-in (P12), no car condition (P37) | 6/4 | 4/2 | 5/2 | 2/1 | 4/2 |
| S070 | A dispute months after he left | solved | money > ledger (filter by period) > month archive fetch > export | 5/3 | 2/0 | 3/0 | 1/0 | 4/1 |
| S071 | The household accounts for the driver at year end | partly solved | hh-rules > export (OW-53), ledger by period. No per-vehicle or per-driver split named (P77) | 5/3 | 0/0 | 4/0 | 0/0 | 3/1 |
| S072 | The owner is away for weeks | solved | home Today and Needs-you; delegates (record types); push alerts; ledger | 5/3 | 3/1 | 3/1 | 2/0 | 3/1 |
| S073 | Too much news: what needs my attention today? | solved | home Needs-you (count per tier, top item) > inbox (urgent / daily / record groups) | 6/2 | 3/0 | 3/0 | 0/0 | 3/1 |
| S074 | An errand: collect a parcel, buy medicine, pay a bill | partly solved | inbox > decision (driver-added errand approval); balances float. No owner-created errand page | 6/4 | 1/1 | 3/2 | 1/1 | 4/2 |
| S075 | A change of plan at short notice, and what was said | not solved | No page for owner instructions or changes of plan | 6/6 | 1/1 | 3/3 | 1/1 | 4/4 |
| S076 | The driver objects to being watched | partly solved | hh-driver consent marks; notice sheets before permissions; inbox consent mirror. What the driver sees is the driver app's side | 5/3 | 1/1 | 2/1 | 0/0 | 3/1 |
| S077 | News about a past day reaches the owner after pay is settled | solved | month (late-data mark) > payrun stale revision > day | 5/2 | 1/1 | 2/1 | 0/0 | 3/1 |
| S078 | Words, notices and statements in the wrong language | partly solved | Owner UI in English and Urdu (RTL). Driver-facing notices are the driver app's | 5/2 | 2/1 | 2/1 | 1/0 | 3/2 |
| S079 | No network, or no power, at the moment something has to be shown or recorded | partly solved | home Today (neutral, last-sync age); inbox daily silent notice. Offline driver entries are the driver app's side | 5/2 | 1/0 | 3/1 | 2/1 | 3/2 |
| S080 | Something odd shows up, and the owner must decide whether to act | partly solved | inbox > flag (grade) > evidence (baseline label, fuel). Non-fuel day pattern (WATCH-004) not named in B1 | 5/3 | 1/0 | 2/1 | 0/0 | 3/2 |
| S081 | Giving a good driver a reference when he leaves | outside the product | Cross-household profile is later (PROF-006) | 5/5 | 2/2 | 2/2 | 1/1 | 2/2 |
| S082 | Parking the car at night, the keys, and the car at the next morning's start | partly solved | edit-checklist (park and lock) > day records; find (parked place). Keys not tracked (P26) | 5/3 | 1/1 | 3/1 | 0/0 | 3/2 |

## Totals per verdict

- solved: 44
- partly solved: 30
- not solved: 2
- outside the product: 6
- total: 82

## Summed before and after (estimates)

| Measure | Without app (file rows) | With plan (estimate) | Change |
|---|---|---|---|
| steps | 459 | 246 | -213 (-46%) |
| people to reach | 145 | 73 | -72 (-50%) |
| things to remember | 225 | 68 | -157 (-70%) |
| waiting points | 68 | 20 | -48 (-71%) |
| error/dispute points | 273 | 119 | -154 (-56%) |

The file's own totals row says 459, 145, 225, 68, 273; the sums above are of its rows (compare). The 6 outside-the-product scenarios keep their 'without' counts as 'with', which dilutes the change.

The file's own totals row (459, 145, 225, 68, 273) equals my sums of its rows, so the 'without' column is consistent.

## Problems (file ids OWN-Pnn) the plan does not solve

Not solved at all, with the page or feature each would need (named, not designed):
- P12 no stand-in or vetted substitute: a substitute-driver record (outside the definition; S016).
- P74 hiring rests on one reference: a reference or track-record view on `hh-driver`.
- P24 off-duty car use invisible: off-duty use tracking (the definition leaves it out, D-40, D-50).
- P25 paid passengers undetected: a pattern-comparison alert (WATCH-004) on `inbox`; `trip` only shows a passengers field.
- P22 trip costs and allowance: a trip-expense and allowance rule on `trip` or `hh-rules`.
- P35 service and repair history: a service-history list on `hh-car` (FUEL-027).
- P36 vehicle papers due dates: a vehicle-documents list with reminders on `hh-car` (FUEL-026, later).
- P37 car condition before and after: a condition photo step in `edit-checklist` and at `end-employment`.
- P38 fines and challans: a fines record (not in the definition).
- P69 spoken or typed instructions misunderstood or denied: an owner instruction and errand page (no page exists).
- P76 conflicting instructions from two family members: the same instruction page, with its sender shown.
Partly: P01 (integrity level on `decision`, no forgery check of the NIC), P26 (key and who-drives only at duty start via `face-checks`), P33 (flags only, no trend), P50 (payee account shown), P71 and P73 (driver-side notices), P75 (household data persists, no handover note), P78 (family trip share is later), P82 (the driver app), P13 and P21 (no allowance rule; no send-destination).

## Amendments the plan would need (page id · piece · line)

1. `errand` (new page, from `inbox`) · home · owner sends an errand or a change of plan, time-stamped and shown to the driver (S074, S075, S006; P69, P76).
2. `hh-car` · household · add service-history list and vehicle-papers due dates with an `inbox` daily item (S039, S040; P35, P36).
3. `edit-checklist` · household · allow a photo step ("condition") and show the result; `end-employment` · household · add a handover condition and keys line (S041, S068, S069, S082; P37).
4. `day` · day · show checklist results and each fuel fill (litres, price, receipt) as timeline rows (S034, S038).
5. `edit-shift` · household · effective-from date and history so a seasonal change does not rewrite earlier days (S020).
6. `edit-rule` (pay) · household · pay-rate change with an effective date (S066).
7. `record-payment` · money · show the payee account saved on the driver's profile beside the amount (S055; P50, P02).
8. `hh-car` · household · consumption trend per vehicle beside the flag baseline (S035; P33).
9. `export` · household · filter by vehicle and by driver (S071; P77).
10. `trip` · day · trip expense lines and an allowance rule (S028; P22); needs a definition decision first.
11. `delegates` · household · a read-only family view of today's trip for the school run (S029; P78); the definition puts the family share later.

DONE 2026-12-08 00:31 +0500
