# My Driver: principles and red lines

Owner: P08 (product definition). Part of the product definition set; the index is `docs\product\DEFINITION.md` §0. Final, 2026-12-05. Amended 2026-12-05 by P37 (`archive\docs\product\work\P37\amendment.md`): PR-13 (owner first, UR-21), PR-5 and RL-20 extended, RL-27 added, the PRV-020 row of §3 updated. Pass 2 (P37's successor; OA-7 to OA-9): RL-01, RL-13, RL-23 and RL-27 amended; then PR-5, RL-10 and RL-17 for the orchestrator's rulings OA-10 and OA-12.

How to use this file. The principles (§1) say how every design and build choice is made. The red lines (§2) are rules the build must never break; each is written so that one test or inspection shows whether it holds. §3 lists the rules the user removed, so that nobody puts them back. §4 records the one parked rule.

Precedence. The user's rulings (DEFINITION §1) outrank this file. The two that shaped it most:
- **UR-9 (the user, 2026-12-05):** "No privacy limits: the product is fully transparent and everyone consents." The one exception: face-check photos are deleted 30 days after the flag closes (UR-4).
- **UR-10 (the user, 2026-12-05):** "Every flag goes to the employer, and pay is cut only when the employer confirms. Nothing is deducted automatically."
- **UR-21 (the orchestrator's ruling from the stakeholder's words, 2026-12-05):** "Have to stay obsessed with what an owner wants from driver, gari uska asset hai" (the car is his asset); "features should be very simple specific and unavailable convenience" (`archive\docs\product\work\P37\amendment.md` §1).

Sources are cited as `path:line`; the requirement ids are the ones in DEFINITION §3. Where a rule is a P08 decision, it says so.

## 1. Principles

| Id | Principle | Basis |
|---|---|---|
| PR-1 | **Evidence, not verdicts.** The app records what happened and raises flags with their evidence. It never decides guilt, never deducts pay, never changes a score or a status by itself. People decide. | A8; UR-10; `docs\product\design\PRIVACY.md:267` (PRV-012) |
| PR-2 | **The employer decides money; the driver is told everything.** A deduction exists only after the employer confirms one flag. The driver then gets all the evidence and a full, plain explanation in their language. Disputes happen outside the app. | A8; UR-10 |
| PR-3 | **Fully transparent, consent up front.** The driver knows what is recorded and agrees before the first duty. The product does not limit what the household may collect, keep or see beyond what the features need (UR-9). | UR-9; PRV-004, PRV-024 |
| PR-4 | **Phones first, one small own server.** Data lives on the phones; the product runs one cheap server of its own (relay and household archive). Nothing older than its phone period becomes unreadable: it moves to the household archive. | A7; A10; UR-8; D-13 |
| PR-5 | **No third-party cloud APIs.** The phone's own services (location, geofencing, activity recognition) are allowed; Google Maps cloud APIs, cloud face services, analytics and advertising SDKs are not. Google push is skipped unless the architecture shows skipping costs more than it saves; Play Integrity is not used (OA-12: app identity comes from hardware key attestation and the signing-certificate digest). The product's own server may fetch public lists and feeds (Google's revoked-keys list, public traffic news); the apps call none of them. | A7; UR-1; UR-15; UR-24 |
| PR-6 | **Never block the driver in the field.** A failed check becomes a flag or a warning; the driver's action completes. | `docs\product\design\INTEGRITY.md:204` (INT-24); `docs\product\design\WORKFLOW.md:132` (WF-23) |
| PR-7 | **Append-only records.** Nothing recorded is edited or deleted; a correction is a new signed event with its author and reason. | `docs\product\design\INTEGRITY.md:209` (INT-29); `docs\product\design\PAY-LEDGER.md:163` (PAY-003) |
| PR-8 | **One rule, one implementation.** Every flag comes from one flag engine in the Rust core; every constant comes from one shared table; the same input gives the same result on every device and on the server. | INT-12, INT-32, WF-27 |
| PR-9 | **Incentives are the employer's.** Rewards are funded by the employer, never by the product's builders, and rest only on recorded, checked events. | product statement (`docs\plan\product-timeline.md:17`); PAY-015; RWD-01 |
| PR-10 | **Efficient, fast, smooth, cheap to run.** Every choice is weighed for battery, data, storage and server cost at 10,000-30,000 users. | X2; A7 |
| PR-11 | **Machinery only in this phase.** Screens are named as consumers of the machinery, never designed. | X1; DOC decision 8 |
| PR-12 | **English first, Urdu available.** Every driver-facing notice, explanation and evidence bundle exists in both. | A1 |
| PR-13 | **Owner first.** The car is the owner's asset. Every feature is designed from what the owner wants from the driver, not from the driver's side, and is simple, specific, and a convenience the owner cannot get elsewhere. Where a choice must be made, the owner's side wins (alerts are phrased as their effect on the owner's trips; the owner is told what matters and not flooded), within the red lines below and the rest of PR-1 to PR-12. | UR-21; `archive\docs\product\work\P37\amendment.md` §1; DEFINITION §3.10-§3.14 |

## 2. Red lines (testable)

| Id | Rule | How it is checked | Source |
|---|---|---|---|
| RL-01 | No location fix is stored outside duty (from the driver's duty-start tap to duty end), except during the employer's find session (FIND-003: started by the employer, at most 15 minutes, the driver's notification shown throughout; OA-8); there is no "locate now" function, on or off duty. | A test day with duty off and no find session stores zero fixes; no code path requests a position on demand except a find session. | `docs\product\design\LOCATION-PRESENCE.md:190-191, 218` (MOV-001, MOV-002, MOV-029); `docs\product\design\PRIVACY.md:262` (PRV-007); D-17; OA-8 (FIND-003) |
| RL-02 | The driver cannot pause location while on duty; the only way to stop capture is the duty-end tap. | No pause control or API exists; capture runs from duty start to duty end. | UR-7 |
| RL-03 | Whenever capture runs, a persistent notification shows it; the app has no hidden mode and never hides its icon. | The notification is present for every capture; no setting hides it or the icon. | `docs\product\design\PRIVACY.md:263` (PRV-008); `docs\product\design\LOCATION-PRESENCE.md:193` (MOV-004) |
| RL-04 | No pay deduction posts without the employer's explicit confirmation of that one flag. | Every deduction entry references one flag and one employer confirmation; an attempt without them is refused. | UR-10; A8; `docs\product\design\PRIVACY.md:266` (PRV-011); PAY-012; FUEL-013 |
| RL-05 | Every flag of every type reaches the employer with its evidence and the confirm-deduction option; a flag by itself changes no pay, score or status. A failed face check is such a flag (investigation first, UR-5). | For each flag type a fixture flag reaches the employer with the option; no pay, score or status changes until a person acts. | UR-10; UR-5; WF-33; PRV-012; FACE-10 |
| RL-06 | After a confirmed deduction the driver receives the full evidence and a generated plain explanation, in English and Urdu. | A confirmation delivers the bundle and the explanation in both languages to the driver. | A8; A1; `docs\product\design\FUEL-MILEAGE.md:298` (FUEL-014); PAY-012 |
| RL-07 | The driver has no input path to explain a flag: no free-text or voice field on any step, errand, flag or deduction. | No driver-side field of type free text or voice exists on those objects. | A8; `docs\product\design\WORKFLOW.md:138` (WF-29); MOV-033; FUEL-014 |
| RL-08 | No field check blocks the driver: integrity, geofence, arrival, hours, face and unanswered-step checks each yield a flag or a warning and the action completes. | For each check a failing fixture lets the action complete and yields a flag or warning. | `docs\product\design\INTEGRITY.md:204` (INT-24); MOV-025; FACE-13; WF-13; WF-23 |
| RL-09 | Root, hook, emulator and virtual-camera heuristics are soft signals only. | A fixture with each signal produces a soft signal and no hard flag or block. | `docs\product\design\INTEGRITY.md:195` (INT-15); `docs\product\design\FACE-CHECKS.md:238` (FACE-13) |
| RL-10 | A stored record, event, ledger entry or log entry is never edited or deleted; a correction is a new signed event or a reversal with a reason; no writable balance exists. Sole deletions: face-check evidence photos under RL-17. | An edit or delete is refused; a correction appears as a new event; no API writes a balance. | INT-29; WF-01; WF-04; PAY-002; PAY-003; MOV-030; FUEL-016 |
| RL-11 | A duty open at the shift cap, or a forgotten duty end, is never auto-closed or auto-punched; it is computed to the planned end and flagged until the employer corrects it. | An unclosed duty gets no automatic end event and shows the flag. | `docs\product\design\LOCATION-PRESENCE.md:192` (MOV-003); `docs\product\design\WORKFLOW.md:117` (WF-08) |
| RL-12 | Evidence cited by a flag cannot be deleted by either party (exception: RL-17). | A delete of cited evidence is refused for both roles. | `docs\product\design\WORKFLOW.md:141` (WF-32); UR-4 |
| RL-13 | Nothing becomes unreadable with age (RL-ARCH, replacing PRIVACY RL10): data older than its phone period moves to the household's archive on the product's own server and stays readable by the household; no job deletes it. A phone drops data only after the server confirms its hash; records and photos stay 90 days on the phones (OA-9). | A 91-day-old trail day, record and photo are fetched from the archive intact; no deletion job exists outside RL-17. | UR-8; UR-9; D-13; OA-9; MOV-036; FUEL-017; PAY-021; PAY-025; PRV-027 |
| RL-14 | No read crosses households: an employer, delegate or driver query returns only its own household's data. | A query with household A's credentials for household B's data fails. | `docs\product\design\PRIVACY.md:256` (PRV-001); RWD-10 |
| RL-15 | Neither app calls a Google Maps cloud API (tiles, geocoding, directions, Roads/snap-to-road, Places); map tiles are self-hosted or bundled; distance is computed in-house; the fuel price check reads a stored notified list. | A network capture of both apps shows no Google Maps cloud host, routing service or price API. | UR-1; `docs\product\design\LOCATION-PRESENCE.md:227, 235` (MOV-038, MOV-046); `docs\product\design\FUEL-MILEAGE.md:302, 307` (FUEL-018, FUEL-023) |
| RL-16 | No third-party analytics or advertising SDK; no data is sold or shared with third parties; no cloud face service; face detection uses no ML Kit and no GPU delegate. | The dependency list has none of them; a network capture shows no such host. | A7; `docs\product\design\PRIVACY.md:265` (PRV-010); `docs\product\design\FACE-CHECKS.md:229` (FACE-04) |
| RL-17 | Face data: the template and every match stay on the driver's phone (in no backup, never sent to the employer or a server); raw enrolment frames are deleted once the template exists; an evidence photo is kept only for a flagged check where the employer enabled evidence photos and is deleted 30 days after the flag closes; selfies and onboarding documents are stored on our server and kept (OA-10). | A backup export and a network capture contain no template; evidence photos are gone on the stated day. | UR-4; `docs\product\design\FACE-CHECKS.md:232, 236, 237` (FACE-07, FACE-11, FACE-12); FACE-01; OA-10 |
| RL-18 | Face-check consent is separate and recorded; withdrawal is as easy as granting, deletes the template and moves the driver to employer-confirmed manual check-in at no cost or penalty. | Enrolment needs a consent record; withdrawal deletes the template and switches to manual check-in. | `docs\product\design\FACE-CHECKS.md:227` (FACE-02) |
| RL-19 | The product never funds a reward or any pay, and never draws on a product-owned account. | No entry posts against a product-owned account. | product statement; `docs\product\design\PAY-LEDGER.md:175` (PAY-015); RWD-08 |
| RL-20 | In R1 the product holds no money: it records payouts the employer makes through an outside rail; holding money waits for a licensed custodian. | No R1 entry represents money held by the product; every payout entry carries its method (bank, wallet or cash) and, for bank or wallet, the transfer reference and receipt (amended by P37, D-39). | UR-2; D-01; UR-18; PAY-032 |
| RL-21 | A flag is never a debit of money already paid; a confirmed flag inside the hold window cancels only that goal's pending reward. | A confirmed flag after payout creates no debit; inside the window only the linked goal entry is cancelled. | `docs\product\design\REWARDS.md:174, 189` (RWD-06, RWD-21) |
| RL-22 | No notification shames or names another driver. | No template contains another driver's name or handle. | `docs\product\design\REWARDS.md:177` (RWD-09) |
| RL-23 | The employer sees live position only through the product's own relay and only while the driver is on duty or during the employer's find session (FIND-003, OA-8). | The relay forwards no position after duty stops except in a find session; no third-party relay is used. | `docs\product\design\LOCATION-PRESENCE.md:224` (MOV-035); A7 |
| RL-24 | A replayed or out-of-order old "given" consent event never re-grants consent. | A replayed "given" after a withdrawal leaves consent withdrawn. | `docs\product\design\PRIVACY.md:284` (PRV-029) |
| RL-25 | A driver under 18 cannot be enrolled for monitored duty (P08 decision: the paper's "refused or limited" read as refused). | Enrolment with a date of birth under 18 is refused. | `docs\product\design\PRIVACY.md:280` (PRV-025) |
| RL-26 | Every flag consumer (pay, board, evidence package, rewards) takes its flags from the one flag engine. | Pay, board and evidence package show identical flags for the same input; no second flag implementation exists. | `docs\product\design\INTEGRITY.md:212` (INT-32) |
| RL-27 | Only the other party's own signed tap answers a payment record: "Received" (the employer's "Handed over") posts it; "Not received" and silence never post or reverse anything; the only other way the record posts is the employer's explicit post without acknowledgement, which shows the missing answer ("not received" or "no answer after N days") on both phones. The employer, the server or another device can never set the answer. | An attempt by any other actor to set the answer is refused; a "Not received" or unanswered fixture changes no posted balance; a record posted without acknowledgement shows the missing answer on both phones. | UR-18; PAY-033, PAY-034 (P37); OA-7 (ADR-006 M3) |

Kept for the league (later, UR-6), so the design room keeps them: league data carries no identifier and enforces a minimum group size (`docs\product\design\PRIVACY.md:268`, PRV-013); league display data never shows handle scores or the bottom of the cohort (`docs\product\design\REWARDS.md:181`, RWD-13); the league is opt-in and leavable (RWD-11).

## 3. Rules removed by the user's ruling UR-9 (never reintroduce)

| Removed rule | Was | Now |
|---|---|---|
| PRIVACY RL3 / PRV-009 (no microphone, screen, messages, contacts access) | a red line | not a rule; no R1 feature needs any of them, so R1 requests none (DEFINITION §5) |
| PRIVACY RL9 / PRV-015 (automatic deletion: trails 90 days, records 2 years, consent log) | a red line | out; data moves to the archive (RL-13); only RL-17 deletes |
| PRIVACY RL10 (no location older than 90 days readable) | a red line | replaced by RL-13 (RL-ARCH) under UR-8 |
| PRIVACY RL11 / PRV-020 (no CNIC unless a named workflow) | a red line | not a rule; since UR-20 (P37) driver setup stores the NIC (PROF-001) with no special limit |
| PRV-016 (compact the trail at shift close) | R1 requirement | out: raw signed fixes are kept (INT-06) |
| PRV-022 (coarse location first) | R1 requirement | out: high accuracy (MOV-006, MOV-020) |
| PRV-003 (legitimate-interest balancing records) | R1 requirement | out: consent is given up front |
| PRV-023 (servers hosted in Pakistan) | R1 requirement | out: the architecture chooses hosting by cost and latency; the legal exposure is OPEN-RISKS LR-3 |
| PRV-030, PRV-031 (anonymise on delete; minimised delegate view) | later | out |
| D-16 (family-member consent) | later | out |
| FUEL statistical-flag "no prompt before about 5 intervals" (old RL-24 of the sections) | red line | replaced under UR-10: the flag reaches the employer labelled "baseline provisional" (FUEL-011) |
| Per-driver consent switch for face evidence photos (FACE-12) | a second switch | consent is in the up-front contract record (PRV-024); the employer's switch remains |

## 4. Parked

- The EMS "three things per page" UI rule is **parked** until UI work starts (DOC decision 8, `docs\orchestration\ORCHESTRATION.md:34`). It binds no design in this set.

DONE 2026-12-05 17:18 (P08); amended by P37 2026-12-05 20:15; pass 2 by P37's successor 2026-12-05 20:32; OA-10 to OA-12 folded in 20:35
