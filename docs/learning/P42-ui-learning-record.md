# P42 UI learning record: My Driver, owner side first

Session P42 (63d18622), UI/UX design lead, kind analyse, Opus high. This is step 1 of the user's process (learn, then discuss the user's method, then one settled plan, then a prototype). It is learning only: no design proposal, layout, classification verdict or recommendation.

Status: written from eight Sonnet reader units (`.harness\units\P42-*.md`). Sections 1, 2 and 4 group the requirement rows into features. The row-level detail, with every requirement id, is in the unit files, which are part of this record.

## 0. Sources, marks and how this was read

**Citation tags** (paths under `docs\`):
- `DEF` = `product\DEFINITION.md` (canonical)
- `PRI` = `product\PRINCIPLES.md`
- `ORK` = `product\OPEN-RISKS.md`
- design papers: `dWF` = `product\design\WORKFLOW.md`, `dPAY` = `PAY-LEDGER.md`, `dRWD` = `REWARDS.md`, `dPRV` = `PRIVACY.md`, `dLOC` = `LOCATION-PRESENCE.md`, `dINT` = `INTEGRITY.md`, `dFUEL` = `FUEL-MILEAGE.md`, `dFACE` = `FACE-CHECKS.md`
- `EAI` = `architecture\EDGE-AI-SOLUTIONS.md`
- `ARCH` = `architecture\ARCHITECTURE.md`
- `A001`, `A003`, `A005`, `A006`, `A007` = `architecture\adr\ADR-00n-*.md`
- `BP` = `plan\BUILD-PLAN.md`

A citation reads `TAG:line "quote"`. Line numbers are as read on 2026-12-08.

**Marks.** **R** means read in the document. **I** means inferred (by this session or a reader); the inferred part is named. In the tables, "Side" is often I, because most requirement rows name no person. "—" means the documents give nothing for that cell.

**Precedence used.** DEF is canonical. Where a design paper or an ADR differs from DEF, the row shows DEF, and the difference is listed in §3.6. UR-29 (on-device AI in R1) is not yet written into DEF; its text is the amendment table `EAI:412-428` (A-1 to A-15), and rows it adds or changes are marked "UR-29".

**Units.** Each unit is the work of one Sonnet lean-read helper. Session 63d18622 read seven units in full; its successor P42b read `P42-design-a.md` in full and wrote §0.1 from it.

| Unit | Source read | Rows |
|---|---|---|
| `P42-rulings.md` | DEF §0-§2, §4, §5, §7, §8; PRI; ORK (searched for UI terms) | about 105 rulings, 51 feature rows, 15 gaps |
| `P42-scope-a.md` | DEF §3 domains 1-4 (L207-375) | 145 rows |
| `P42-scope-b.md` | DEF §3 domains 5-8 (L376-535) plus UR-29 amendments | 143 rows |
| `P42-scope-c.md` | DEF §3 domains 9-14, Counts, Unsettled (L536-670) plus PROF-012 | 74 rows |
| `P42-design-a.md` | dLOC, dINT, dFUEL, dFACE | 109 rows (58 owner, 21 driver, 25 both, 5 no side) |
| `P42-design-b.md` | dWF, dPAY, dRWD, dPRV | 83 rows |
| `P42-edgeai.md` | EAI in full; P39 record L294-337 | 24 rows |
| `P42-arch.md` | ARCH, ADR-RULINGS, A001, A003, A005, A006, A007, BP | 61 rows |

**Not read:**
- DEF §6, the EMS trace (L717-1115).
- ADR-002, 004, 008, 009, 010.
- MODULE-MAP.

None of these was needed for features a person sees.

### 0.1 Design-paper unit A
Points from `P42-design-a.md` (read in full by P42b; R unless marked):
- Quoted wording in those four papers is only "face check could not verify" (dFACE:114), "verified by employer" (dFACE:115) and "this happened; confirm to deduct their pay?" (dFUEL:174).
- Language is stated only for the fuel evidence bundle: rule text in English and Urdu (dFUEL:296).
- dLOC gives no flag severities; dINT gives hard / soft (dINT:101-103).
- "Selfie evidence only" mode is undefined: the mode exists, nothing about its capture, storage or display is decided (dFACE:282, AS-2).
- Which side sees the duty badge is not stated (dLOC:60-70).
- dLOC leaves open which debounce applies to which prompt (dLOC:88); DEF:230 reads departure 1 h, home entry 10 min.
- All four papers are "machinery only": screens are named as consumers, never designed (dLOC:7, dINT:3, dFUEL:3, dFACE:4). Named there beyond §4.1: place-editor map, ShiftsCard, duty badge, "syncing" badge, consent screen, enrolment with one-time code, selfie-gap list.
- The employer cannot tune the face match threshold or attempt limits (dFACE:130). The employer app does no face processing (dFACE:51).
- Photos: kept downscaled on the employer phone and dropped from the driver phone after sync (dFUEL:207); fuel interval results and baselines are seen by the driver only inside a confirmed bundle (dFUEL:333-336).
- Market idea recorded, not decided: "show a range, not a verdict" for fuel (dFUEL:265).

## 1. Owner-side features

"Owner" is the documents' "employer". Rows group the requirement ids that make one feature. Release is R1 unless the row says otherwise. Later and out features are in §1.6.

### 1.1 Account, household and people

| Id | Feature (req ids) | Citation | What the owner does or sees | Who acts · trigger | How often (as stated) | Prerequisites (stated) | Data in | Data shown | States / values (as stated) | Rel | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| OW-01 | Sign-up and role (PROF-007, PROF-008) | DEF:589 "the user picks driver or owner at sign-up"; DEF:590 "signs up with a passkey ... no SMS" | Picks owner role in the one Android app, or uses the separate iPhone app; signs up with a passkey | owner · first launch | once | — | role, passkey | — | role driver / owner; the other role's functions unreachable in that install | R1 | R |
| OW-02 | Owner recovery (PROF-008, D-48) | DEF:590; A007:181 "synced passkey or a second enrolled device, plus saved recovery codes (64-bit, hashed, single use)" | Recovers the account after losing a phone | owner · device loss | on loss | passkey sync, second device or saved codes | recovery code | — | three paths: synced passkey, second device, recovery code; a code works once | R1 | R |
| OW-03 | Invite a driver (PROF-009, D-48) | DEF:591 "invite code or a QR code the owner's phone shows in person (single use, valid 10 minutes, at least 8 characters, refused after 5 wrong tries" | Shows a code or QR to the driver in person | owner · adding a driver | per join | in person | — | code / QR | single use; 10 min; at least 8 characters; refused after 5 wrong tries | R1 | R |
| OW-04 | Accept or decline the driver's profile (PROF-001, PROF-002, PROF-012, INT-04) | DEF:584 "The employer sees the submitted profile and accepts or declines the driver"; DEF:273 "employer sees the driver's integrity level at enrolment" | Sees photos, NIC, licence, selfie and integrity level; accepts or declines; later sees new versions | owner · driver submits or changes profile | per submission / change | profile submitted | accept / decline | driver photo(s), NIC number and front/back, licence number, expiry and front/back, selfie, integrity level | not yet accepted (driver cannot start duty), accepted, declined; versions 1, 2 (never edited); integrity L-hardware / L-unlocked / L-software / L-none | R1 | R |
| OW-05 | Approve a new driver phone (PROF-010, INT-16) | DEF:592 "joins the household only by the owner's in-person approval"; DEF:285 "shown to the employer as a new-device-chain event" | Approves the driver's new or reset phone in person; sees a new-device-chain event | owner · driver's new phone, reinstall or reset | on event | owner in person | approval | notice to both; new-device-chain event | before approval: records refused; old key revoked | R1 | R |
| OW-06 | Delegates and other owners (PRV-002) | DEF:505 "three roles: employer (all household records), delegate (only the record types the employer names), and driver"; A007:159-161 "owner (one or more, equal rights)" | Invites a delegate and names the record types they may see; may add another owner | owner · on wish | not stated | household exists | grantee, record types | — | roles employer, delegate, driver; granted / revoked | R1 | R |
| OW-07 | Licence expiry notices (PROF-003, D-28) | DEF:585 "told 30 days before expiry (daily tier) and on the day (urgent ...), and an expired licence shows as expired" | Gets a daily item 30 days ahead, an urgent one on the day; expired licence marked | system · expiry date | twice per licence | expiry date | — | notice; status | daily at 30 days; urgent on the day; expired (not refused at setup) | R1 | R |
| OW-08 | Face enrolment code (FACE-03, FACE-16) | DEF:353 "Enrolment starts only after the employer confirms with a one-time code shown in person"; DEF:366 "model change requires re-enrolment with the employer present" | Shows a one-time code in person to start the driver's face enrolment; is present again after a model change | owner · driver enrolment / model change | once; on model change | owner present | — | one-time code | 3 failed enrolment transactions = "failure to enrol" | R1 | R |

### 1.2 Household setup and rules

| Id | Feature (req ids) | Citation | What the owner does or sees | Who acts · trigger | How often (as stated) | Prerequisites (stated) | Data in | Data shown | States / values (as stated) | Rel | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| OW-09 | Named places (MOV-017, -018, -021, -024, -026, -047, FUEL-038) | DEF:231 "define many named circular places (home, parking spot, office, school, frequent destinations)"; DEF:240 "place and edit places on a map (screen named only)"; DEF:261 "defaults a radius to 150 m and refuses a radius under 100 m"; DEF:345 "mark a named place ... as a fuel station" | Creates and edits circle or polygon places on a map; marks fuel stations | owner · setup / edit | not stated (setup) | — | name, kind, circle or polygon (holes allowed), radius | map, places | kinds home, parking spot, office, school, frequent destination; radius default 150 m, under 100 m refused; self-intersecting polygon refused; BSSID list per place (who enters it: not stated) | R1 | R |
| OW-10 | Shifts and duty rule set (MOV-027, MOV-003, WF-05, -06, -10, -11) | DEF:241 "start, end, a weekday mask and a grace (default 10 min), and may be overnight or split"; DEF:385; DEF:389; DEF:390 "Punjab domestic worker preset" | Sets working days, segments, grace, zone, workweek start, hours preset, whether waiting counts, shift cap | owner · setup / edit | not stated | — | weekday mask, segments, overnight/split, grace, zone, workweek start, preset, waiting-counts, shift cap | rules (driver sees the same, dWF:155) | grace default 10 min; shift cap default 14 h; Punjab preset 8 h/day, 48 h/week, max 56 h, weekly rest day; versioned with valid_from (past days unchanged) | R1 | R |
| OW-11 | Vehicles (FUEL-004, FUEL-026) | DEF:311 "tank capacity, fuel type, rated economy, and plate/dashboard reference photos"; DEF:333 "several vehicles per household, the driver-to-vehicle assignment, and per-vehicle fences" | Adds vehicles, assigns drivers, sets a parking fence per vehicle | not stated (I: owner) · setup | not stated | — | tank, fuel type, rated economy, photos, assignment, fence | vehicle profile | maintenance and documents later | R1 | R (actor I) |
| OW-12 | Fuel price list (FUEL-018) | DEF:325 "official notified fuel-price list that the employer or an operator updates" | Updates the notified fuel price | owner or operator · price change | not stated | — | price list | — | — | R1 | R |
| OW-13 | Checklist (SOP) templates and schedules (WF-16 to WF-20) | DEF:395 "ordered steps of type check, choice, number, photo, place and time, each required or optional"; DEF:397 starter templates; DEF:398 pause points; DEF:399 recurrence | Builds templates, publishes versions, binds each to a pause point or schedule | owner · setup / edit | not stated | — | steps, order, type, required flag, pause point or recurrence, exceptions | starter templates; skipped dates | step types check/choice/number/photo/place/time; published version immutable; starters: morning vehicle check, school run, office drop, wait, evening return, park and lock with odometer photo; pause points duty start, before trip, on arrival, park and lock, duty end; DAILY/WEEKLY/MONTHLY/INTERVAL/COUNT/UNTIL | R1 | R |
| OW-14 | Face-check settings per driver (FACE-01) | DEF:351 "sets, per driver, the face-check mode (off / selfie evidence only / on-device match), when it runs and whether evidence photos are kept" | Chooses mode, schedule and evidence-photo keeping per driver | owner · setup / edit | per driver | — | mode, schedule, evidence-photo flag | — | off, selfie evidence only, on-device match; default one check per shift, random re-checks off (DEF:185) | R1 | R |
| OW-15 | Pay settings (G-01, PAY-010, D-02, PAY-034, G-11) | DEF:542 "the period must be the employer's choice ... an explicit cut time"; DEF:433 configurable deduction floor; DEF:1143 acknowledgement window 72 h, employer setting; DEF:552 advance formula | Sets pay period and cut time, deduction floor, acknowledgement window, advance policy | owner · setup / edit | floor before first deduction | floor set before the first deduction posts | period, cut time, floor, window, advance policy | — | floor may be zero, excess carried forward; window default 72 h; advance policy ships OFF (enabled, absolute cap, cap fraction, cooldown, auto-approve threshold, dPAY:255) | R1 | R |
| OW-16 | Driving settings (DRIVE-002, DRIVE-004, D-30) | DEF:600 "the employer's tolerance (default 10 km/h)"; DEF:602 "flag margin ... (default 20 km/h)" | Sets speeding tolerance, maximum speed and flag margin | owner · setup / edit | not stated | — | tolerance, maximum, margin | — | tolerance 10 km/h for 10 s; maximum 100 km/h; flag margin 20 km/h | R1 | R |
| OW-17 | Watchdog tiers (WATCH-002) | DEF:613 default urgent list; DEF:1140 "the employer can move any kind to urgent" | Moves any item kind between urgent, daily and record | owner · on wish | not stated | — | tier per kind | default list | urgent / daily / record | R1 | R |
| OW-18 | Reward budget, rules and goals (RWD-03, -07, -22) | DEF:477 "the employer has proposed a specific number and the driver has accepted it"; DEF:481 "reward budget, per-period cap and every reward rule are stored before the period starts" | Sets budget, cap and rules before each period; proposes goals | owner · before each period / per goal | per period | before period start | budget, cap, rules, goal target | — | goal proposed / accepted; thresholds reachable in about 3-5 weeks | R1 | R |
| OW-19 | Contract record (PRV-024) | DEF:527 "driver contract record carries the monitoring clause" | (Owner side not stated; driver accepts, DR-05) | — | once | — | clause version | clause | — | R1 | R (owner part I) |

### 1.3 Watching the day

| Id | Feature (req ids) | Citation | What the owner does or sees | Who acts · trigger | How often (as stated) | Prerequisites (stated) | Data in | Data shown | States / values (as stated) | Rel | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| OW-20 | Today, month grid, day detail, trip detail (MOV-042, MOV-028, WF-09, MOV-045) | DEF:256 "today, a monthly grid, a day detail and a trip detail with provenance captions (screens named only)"; DEF:242 "present ..., late ... or no-show"; DEF:388 | Sees the day's and month's attendance and day class; opens a day or a trip | owner · opens | per day / per trip | shift defined | — | day class, provenance captions, late-data marker | present, late, no-show; rest, holiday, leave, absent, half, present + late, order_violation; pay window marked when late data lands | R1 | R |
| OW-21 | Live position on duty (MOV-035, MOV-006) | DEF:249 "sees the driver's live position ... only while the driver is on duty or during the employer's find session" | Watches the driver's live position on an offline map | owner · opens | while on duty | driver on duty | — | live position | none after duty stops; batching off while watching | R1 | R |
| OW-22 | Trips, stops and trail (MOV-009 to -015, -036, -048, INT-31) | DEF:224 "start, stop, waypoints, purpose, passengers and waiting time"; DEF:227 "distance marked partial"; DEF:262 "near X, on Y road"; DEF:300 per-day evidence query | Sees trips with distance, waiting and stops; reads places as text; fetches days older than 90 days from the archive | owner · opens | per trip | — | — | trip record, distance and method shares, partial marker, arrival time, reverse lookup in English and Urdu | moving / stopped / waiting; partial; matched / interpolated / unmatched (A003:103); 90 days on phone, then archive | R1 | R |
| OW-23 | Find my driver (FIND-001 to -006, UR-25) | DEF:636 "guided to the driver: the direction ... and the distance, shown as a range ..., updated live"; DEF:640 "switches to 'close': it shows the parked fix and offers the one-tap call and WhatsApp" | Opens find; sees direction and distance range, both points on a map; near the car, "close" mode with parked fix, photo, call and WhatsApp | owner · after a drop-off, on wish | per session, at most 15 min, updates at least every 5 s | compass; own location permission asked at first open | own location and heading | direction, distance range, both accuracy radii, parked fix, level/pillar photo | live; close (about 50 m or radii overlap); parked fix used when live accuracy is worse; low-accuracy notice when either radius exceeds 30 m; on or off duty; only the owner starts it | R1 | R |
| OW-24 | One-tap call and WhatsApp (PROF-004) | DEF:586 "One-tap call and WhatsApp ... through the phone's own dialler and WhatsApp" | Calls or opens WhatsApp with the driver | owner · tap | on demand | WhatsApp installed (else not offered) | — | — | no contacts permission | R1 | R |
| OW-25 | Last sync per driver phone (WATCH-008) | DEF:619 "sees, for each driver phone, when it last synced" | Sees when each driver phone last synced; daily item if silent | system | daily | — | — | last-sync time | silent 24 h over a scheduled duty day = daily item; over a rest day none | R1 | R |
| OW-26 | Driving (DRIVE-002, -003, -007) | DEF:601 "distance, moving time, top speed, the share of moving time over the limit, speeding episodes, harsh acceleration, braking and cornering counts per 100 km, and speed variation, each beside the driver's own average of the previous 4 weeks"; DEF:605 "driving score from 0 to 100" | Sees per-trip and per-week driving figures and a weekly score | owner · opens | every trip; every week | — | — | 9 metrics beside 4-week average; weekly score beside previous 4 weeks | limit label posted / inferred / employer maximum; score 0-100, not a pay or reward input | R1 | R |
| OW-27 | Face-check results (FACE-01, -09, -12, -20, -21) | DEF:351 "the day's selfie"; DEF:370 "selfie-gap list"; DEF:371 "`no selfie` flag and a 14-day selfie-gap report"; DEF:359 "verified by employer" | Sees the day's selfie, the gap list and 14-day report, a flagged check's evidence photo; confirms presence manually | owner · opens / flagged check | per day; 14-day report | selfies on for that driver | manual confirmation | selfie, gap list, evidence photo | "verified by employer"; evidence photo deleted 30 days after the flag closes | R1 | R |
| OW-28 | Odometer spot check (FUEL-015) | DEF:322 "can take an odometer spot-check photo at any time" | Photographs the odometer, on Android or iPhone | owner · on wish | at any time | — | photo | — | kind = employer spot check | R1 | R |
| OW-29 | Evidence views and reports (WF-31, INT-31) | DEF:410 "evidence-gap report ... to both parties"; DEF:300 "employer and driver views (screens named, not designed)" | Sees items with evidence still pending over N days and a day's evidence | system | N = 2 days default | closed item, evidence pending | — | report; day's records, verdicts, mock flags, crossings, corrections | pending more than N days | R1 | R |

### 1.4 Being told: watchdog, flags and deductions

| Id | Feature (req ids) | Citation | What the owner does or sees | Who acts · trigger | How often (as stated) | Prerequisites (stated) | Data in | Data shown | States / values (as stated) | Rel | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| OW-30 | Urgent pushes (WATCH-001, -002, -003, -006) | DEF:612 "urgent (pushed to the employer's phone at once)"; DEF:613 default list; DEF:614 "grouped into the first push, which shows their count"; DEF:617 "within 2 minutes" | Gets a push at once for urgent items | system · item raised | at once; grouped over 30 min | owner phone online | — | push with kind and count | the 10 default urgent kinds: no duty start by shift start plus grace; hard integrity flag; failed face check; driving flag (speeding on an inferred limit is daily); no location over 15 min on duty; duty open past the shift cap; "not received" payment answer; licence expiring that day; traffic on a trip in progress or a pickup within 2 h; driver emergency | R1 | R |
| OW-31 | Daily "needs attention" digest (WF-34, WATCH-001) | DEF:413 "per-day 'needs attention' digest groups open flags"; DEF:612 | Reads a daily digest of open flags and daily-tier items | system | daily | — | — | digest | every flag not on the urgent list; WATCH-004, -008, PAY-034, -042, -044 items | R1 | R |
| OW-32 | Flag list and record tier (WATCH-001, -005) | DEF:612 "every flag also stays in the employer's flag list"; DEF:616 "the employer's later action (opened, dismissed, deduction confirmed)" | Browses all flags and record-tier items | owner · opens | — | — | open / dismiss / confirm | flag list | tiers urgent, daily, record; actions opened, dismissed, deduction confirmed; flag status open, prompted, confirmed, dismissed, waived (dWF:166) | R1 | R |
| OW-33 | Flag with evidence and confirm-deduction (INT-12, -13, WF-33, PAY-012, FUEL-013, FACE-10, DRIVE-004, UR-10) | DEF:412 "Each flag reaches the employer with its evidence and a confirm-deduction prompt"; dWF:66 "this happened; confirm to deduct their pay?"; DEF:435 | Opens a flag, reads the evidence package, confirms a deduction (proposed or entered amount) or not | system raises · owner decides | per flag | — | confirmation, amount (per-operation authentication, A007:136) | flag kind, grade, integrity level, evidence package (English and Urdu, verifiable offline) | hard / soft; proposed deduction then confirmed; nothing deducted without confirmation; flag kinds listed in §1.4a | R1 | R |
| OW-34 | Withdraw a deduction (PAY-013) | DEF:436 "Withdrawing a confirmed deduction posts a reversal and notifies the driver" | Withdraws a confirmed deduction | owner · on wish | on event | confirmed deduction | — | reversal | reversal keeps original date | R1 | R |
| OW-35 | Fuel evidence bundle (FUEL-008, -011, -012, -039, -040) | DEF:315 "in litres and PKR"; DEF:318 "'baseline provisional' with its interval count"; EAI:421 "typed figure differs from the photo reading"; EAI:422 re-read | Reads the fuel bundle: gap in litres and rupees, baseline label, photos and the phone's own re-read | owner · opens a fuel flag | per flag | re-read only where the cross-phone measurement passed | — | readings, photos, hashes, trace summary, coverage, band, arithmetic, rule text; both values and the crop | "baseline provisional" (under about 5 full-to-full intervals); re-read difference shown, never posted; "no station source" | R1 (UR-29 parts) | R |
| OW-36 | Daily notices (WATCH-004) | DEF:615 "day's distance is more than 1.5 times the median ... or ... duty started or ended more than 1 hour outside the shift window" | Gets a daily notice (not a flag) | system | per duty day | 4 past same weekdays | — | notice | 1.5 x median; over 1 h outside the window | R1 | R |
| OW-37 | Driver emergency (WATCH-009, D-49) | DEF:620 "the driver can raise an emergency with one tap and a kind (accident, breakdown, other), with no text" | Gets an urgent push with kind, time, position and a call button | driver · emergency on duty | on event | driver on duty | — | kind, time, position, call button | accident, breakdown, other; urgent, not a flag; goes to every owner | R1 | R |
| OW-38 | Traffic alerts (TRAF-001 to -005, UR-24) | DEF:628 "names the affected place and the trip, errand or pickup it may delay (for example 'closure near School: the 14:00 pickup may be late')" | Gets an alert phrased as its effect on a trip or pickup | system · relevant incident | per incident | relevant place or corridor | — | alert text | urgent if a trip in progress or a pickup within 2 h, else daily; city-only items record; expiry 3 h; duplicates (300 m, 30 min) shown once; kinds closures, jams, accidents, protests, route closures | R1 | R |
| OW-39 | Hours, corrections and approval (WF-04, -08, -13, -14, MOV-030) | DEF:383 "A correction is a new event with a required reason"; DEF:387 "flagged open_duty until the employer corrects it"; DEF:393 "employer approves hours per pay period" | Corrects a day with a reason, resolves a forgotten duty end, approves hours each period | owner · on event / per period | per pay period | — | correction, reason, approval | hours, flags, revision | open_duty; flags over_daily, over_weekly, over_cap, short_rest, no_rest_day, late, absent, open_duty; revisions n, n+1 | R1 | R |
| OW-40 | Workflow decisions (WF-15, -28, -38, -39) | DEF:394 leave; DEF:407 errand states; DEF:417 "waive an instance or step with a reason"; DEF:418 "pending_review until the employer approves" | Requests or cancels errands, approves leave, waives a step with a reason, approves driver-added items | owner · on event | on event | — | errand, approval, reason | errand status, pending items | errand requested, accepted, en_route, at_place, waiting, done, abandoned, cancelled; instance waived; pending_review, merged_into; leave requested / approved (no other state named) | R1 | R |

**§1.4a Flag kinds the owner can receive** (as named; R):
- Location: coverage gap, silent or stale sampler, permission or location-setting change, contradicted crossing, passed shift cap, mock fix (DEF:247); sampling gap (DEF:227).
- Integrity: hard flag on a failed proof (DEF:276), clock drift of 120 s or more (DEF:295), mock location (hard on L-hardware, soft otherwise, DEF:302), root/hook/emulator as soft signals (DEF:284).
- Fuel: "phone not with car", "odometer low" (DEF:313); tank capacity, double fill, odometer not increasing, odometer-vs-GPS band, location not at a station, fuel type, price above notified, off-shift fill (DEF:316); statistical z and CUSUM (DEF:317); "typed figure differs from the photo reading" (EAI:421).
- Face: "face check could not verify" with attempt log (DEF:358), failed check (DEF:360), root/emulator/virtual camera (DEF:363), `no selfie` (DEF:371).
- Workflow: over_daily, over_weekly, over_cap, short_rest, no_rest_day, late, absent, open_duty (DEF:392); done_with_gaps (DEF:402); missed (dWF:44-52).
- Driving: a speeding episode over the flag margin, or a severe harsh event (DEF:602).
- Consent: withdrawal (DEF:509).
- Money: hold past maximum age (DEF:432); recomputation mismatch (DEF:461); late payment (DEF:572).
- Pay-document evidence flags: mock GPS, outside fence, clock drift, no location, no selfie, order (DEF:543).

### 1.5 Money

| Id | Feature (req ids) | Citation | What the owner does or sees | Who acts · trigger | How often (as stated) | Prerequisites (stated) | Data in | Data shown | States / values (as stated) | Rel | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| OW-41 | Pay run and payslip (PAY-008, -031, -038, G-04, G-05) | DEF:431 "A pay run per period produces payslip lines ... re-runs as a numbered revision"; DEF:461 "both parties see them ... 'pay so far this period' preview" | Runs pay for the period; sees payslip lines naming their source; previews pay so far | owner · period end | per pay period (monthly default, weekly allowed, dPAY:72) | approved hours | period | lines: gross, advance recovery, loan instalments, confirmed deductions, paid, each with its source; floor; carry-forward | revision n; stale when late data touches it; rates snapshotted | R1 | R |
| OW-42 | Release or hold pay (PAY-009) | DEF:432 "pending payable record that is then recorded paid ..., partly paid ..., voided, or held with a reason and a maximum age" | Releases, part-pays, voids or holds the net | owner · after the run | per pay run | pay run | outside payout and reference; hold reason | pending payable | pending, paid, partly paid, voided, held; prompted at maximum hold age (value not stated) | R1 | R |
| OW-43 | Record a payment (PAY-032, -043, -045, -047, D-39, D-41, UR-18, UR-29) | DEF:455 "Every money movement made outside the app, in either direction, is one payment record"; DEF:466 "reference code derived from the payment id, each with a copy button"; EAI:416-419 | Records a payout by bank, Raast, wallet or cash with receipt; confirms each money field pre-filled from the receipt; sees the driver's pay details with a reference code; is warned on an account mismatch | owner · after paying outside the app | per payment | bank/Raast/wallet: at least one receipt; cash: none | kind, method, amount, paid date, reference, receipt (camera, gallery, share sheet, photo or PDF), allocation lines; step-up authentication | pay instructions (IBAN or Raast ID), reference code, copy buttons; proposed fields beside their crops | kinds: pay-run payout, partial payout, advance, loan, reward, expense reimbursement, float funding, driver's repayment, float returned; methods: bank transfer, Raast, mobile wallet, cash; field proposed / empty; reader pre-fill / shadow / off; reused receipt or reference refused until the first record is voided; masked-account warning | R1 | R |
| OW-44 | Payment handshake outcome (PAY-033, -034, RL-27) | DEF:456 "pending until that party answers"; DEF:457 "A 'Not received' answer reaches the employer as an urgent watchdog item" | Sees the driver's answer; on "Not received" or silence, adds evidence, voids and re-records, or posts without acknowledgement; answers driver-recorded payments | driver answers · owner follows up | per payment; reminder daily | — | evidence, void, post choice; own answer | state on both phones | pending, posted, posted without acknowledgement; "Received", "Not received", "Handed over"; "not received" or "no answer after N days" shown on both phones; window default 72 h | R1 | R |
| OW-45 | Advances (PAY-011, G-11 to G-14) | DEF:434; DEF:552 "Advance available = max(0, min(balance, accrued x bps / 10000, absolute cap))"; DEF:554 | Approves or rejects the driver's advance requests, or grants one | driver requests · owner decides | per request | policy on (ships OFF) | approval, rejection reason | available amount | pending, disbursed, failed (retryable), rejected (reason 1-512 characters, dPAY:255); one open request | R1 | R |
| OW-46 | Loans (PAY-035, -036, -037, D-31) | DEF:459 "A loan has a repayment plan the employer configures at grant"; DEF:460 "each change is a new plan version with a reason" | Grants a loan with instalments; changes the plan with a reason; reads the book | owner · per loan | instalments per period | — | instalment amount or count, first period, reason | book: amount, date, disbursement, plan, repayments, outstanding | no interest or fee; plan versions; last instalment takes the remainder | R1 | R |
| OW-47 | Expense float (PAY-014) | DEF:437 "employer funds an expense float; expenses are recorded with evidence and approved" | Funds a float, approves expenses, sees unexplained float age | owner · funding / approval | not stated | — | amount, approval | float age | approved; out-of-pocket reimbursed next run; unexplained float ages | R1 | R |
| OW-48 | Period statement (PAY-044, D-42) | DEF:467 "One-tap period statement: ... 'Confirmed' or 'Not confirmed', signed, with no free text" | Sends the statement; sees the driver's answer | owner sends · driver answers | per period | — | — | payslip lines, payments, advance and loan balances | Confirmed / Not confirmed ("Not confirmed" is a daily item) | R1 | R |
| OW-49 | Daily money check (PAY-042) | DEF:465 "reports expected items past due ..., as daily-tier watchdog items" | Gets daily items for money loose ends | system | daily | — | — | each kind with its oldest age | past due with no record; pending past window; posted without acknowledgement; unallocated credits | R1 | R |
| OW-50 | Final settlement (PAY-039, D-38) | DEF:462 "When the employer ends a driver's employment, the final settlement uses the same function" | Ends employment and sees the settlement | owner · end of employment | once | — | loan remainder choice | settlement lines | loan remainder whole (default) or instalments due; negative = no payout, debt shown on both phones | R1 | R |
| OW-51 | Rewards (RWD-06, -08, -10, -21, PAY-015, RWD-09) | DEF:495 "only the employer's approval writes the money"; DEF:484 "their own driver's progress and rewards"; dRWD:111-113 notifications | Approves reward proposals, pays in the run or at once, sees the driver's progress; gets a weekly summary and "reward due" | owner · per reward / weekly | weekly summary | — | approval, payout | progress, rewards | reward pending, payable, paid, cancelled; recognition rewards with a reason | R1 | R |
| OW-52 | Ledger rows and notes (G-08, G-09, PAY-003) | DEF:549 "Mandatory human note on every row, shown to the worker"; DEF:550 "reason up to 512 characters, voided_by, voided_at" | Writes a note on each row; voids a row with a reason | owner · on entry / void | per row | — | note, reason | — | voided (a second void changes nothing); a correction is a reversal | R1 | R |

### 1.6 Data, privacy and device

| Id | Feature (req ids) | Citation | What the owner does or sees | Who acts · trigger | How often (as stated) | Prerequisites (stated) | Data in | Data shown | States / values (as stated) | Rel | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| OW-53 | Household export (PRV-018) | DEF:521 "The employer can export its household's data" | Exports household data | owner · on wish | on demand | — | — | export | — | R1 | R |
| OW-54 | Archive (PRV-027, PAY-021, MOV-036) | DEF:530 "readable by the household's roles" | Fetches records older than 90 days | owner · on demand | on demand | — | — | old records | 90 days on phone, then archive | R1 | R |
| OW-55 | Consent mirror (PRV-005, -006) | DEF:509 "sent to the employer as a flag"; dPRV:64 "mirrored to the employer's phone" | Sees the driver's consent changes | system | on event | — | — | flag on withdrawal | given / withdrawn | R1 | R |
| OW-56 | Notices before permissions (PRV-004, UR-29) | DEF:507 "shown before each runtime permission"; EAI:424 training-photo sentence | Reads a notice before each permission prompt | system | before each runtime permission | — | — | notice in English and Urdu | version, hash | R1 | R |
| OW-57 | Map packs (A003 MAP-04, -05, -17) | A003:83; A003:164 "storage use is reported"; A003:138 OSM attribution on every map view | Phone downloads country and city map packs; maps work offline | system · first use | first use; replaced by version | network | — | storage use; attribution | — | R1 | R |

**Later, out or not ruled (owner side):**
- in-app calling and chat (PROF-005, later, DEF:587)
- paid SMS sign-in (PROF-011, later)
- payment gateway (PAY-040, later)
- QR confirm between offline phones (PAY-046, later)
- learned watchdog ranking (WATCH-007, later)
- league tier view (RWD-10 with consent; league later, UR-6)
- in-app turn-by-turn (MOV-050, later)
- minimised delegate view (PRV-031, out)
- owner analytics on accepted values (EAI:358, P-10, not ruled)
- "read from receipt, confirmed by <role>" provenance line (EAI:144, not ruled)
- off-duty car tracking (non-goal, DEF:712)

**Owner count:**
- 57 R1 owner features (OW-01 to OW-57)
- 11 later, out or not-ruled items
- 9 groups of flag kinds (§1.4a)

## 2. Driver-side features

### 2.1 Joining and setup

| Id | Feature (req ids) | Citation | What the driver does or sees | Who acts · trigger | How often (as stated) | Prerequisites (stated) | Data in | Data shown | States / values (as stated) | Rel | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| DR-01 | Join a household (PROF-007, -009) | DEF:589; DEF:591 | Picks the driver role and enters the owner's code or scans the QR | driver · with the owner, in person | per join | in person | code / QR | — | single use, 10 min, 5 wrong tries | R1 | R |
| DR-02 | Profile (PROF-001, -002, -012, D-27, UR-29) | DEF:583 "Driver setup asks for ... at least one driver photo, NIC ..., licence ..., selfie"; EAI:427 "pre-filled from the onboarding photos ... confirmed by the driver" | Takes photos with the app's camera; confirms NIC number, licence number and expiry pre-filled from them; resubmits on change | driver · setup / change | once, plus changes | — | photos, NIC (13 digits), licence number, expiry, selfie | pre-filled fields | missing item refused; gallery image refused; field failing format stays empty; reader off = typed; profile versions; before acceptance duty cannot start | R1 | R |
| DR-03 | Permissions and disclosures (MOV-039, -040, PRV-004, PRV-021, A001:91) | DEF:253 "asks notifications, then foreground location (with activity recognition), then the battery exemption last, and never blocks"; DEF:254 "re-offered while on duty, with per-vendor guidance"; dPRV:194 prominent disclosure "even when the app is closed" | Reads a notice before each permission, grants permissions in order, gets vendor battery guidance | system · onboarding / on duty | once; battery re-offered on duty | — | permission answers | notice, disclosure, rationale screen, vendor guidance | refusal never blocks; app usable if background location declined (A001:158) | R1 | R |
| DR-04 | Consent and contract (PRV-005, -006, -024, FACE-02, RL-18) | DEF:509 "withdrawal ... takes effect at the next duty end, after which duty cannot start until consent is given again"; DEF:352 "separate, explicit, recorded consent"; DEF:527 | Gives consent per purpose with a tap; accepts the monitoring clause; can withdraw where it was given | driver · before first duty / on wish | once; withdrawal any time | notice shown | tap per purpose | notice, clause | given / withdrawn; purposes shift location, background location, fuel and expense photos, selfie check, face match, pay ledger (dPRV:64-76); face consent withdrawal moves to manual check-in at no cost | R1 | R |
| DR-05 | Face enrolment (FACE-03, -16) | DEF:353 "3-5 captures ... 3 failed enrolment transactions" | Enrols the face with the owner present | driver with owner · setup / model change | once; on model change | owner's one-time code | 3-5 captures | frame rejection | "failure to enrol" | R1 | R |
| DR-06 | New phone (PROF-010) | DEF:592 | Gets the owner's in-person approval for a new phone | driver and owner · new phone | on event | owner in person | — | notice | records refused before approval | R1 | R |
| DR-07 | Payout details (PAY-043, RWD-08) | DEF:466; DEF:482 "a change of payout details needs a risk-based step-up" | Enters or changes IBAN, Raast ID or wallet number | driver · on change | on change | step-up | IBAN, Raast ID, wallet | — | — | R1 | R |

### 2.2 Duty and the road

| Id | Feature (req ids) | Citation | What the driver does or sees | Who acts · trigger | How often (as stated) | Prerequisites (stated) | Data in | Data shown | States / values (as stated) | Rel | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| DR-08 | Duty on and off (MOV-001, -004, -034, -041, -003, RL-02) | DEF:215 "Duty starts and stops only by the driver's tap"; DEF:218 "persistent notification"; DEF:248 "duty badge shows neutral ... when offline or loading"; DEF:255 shift-start reminder | Taps duty on and off; sees the persistent notification and duty badge; gets a reminder at shift start | driver · tap | per duty | accepted profile; consent | tap | notification, badge | on / off; neutral badge; no pause; duty past cap stays open (expired) | R1 | R |
| DR-09 | Trip prompts (MOV-016, MOV-010) | DEF:230 "prompts a trip start and entering home prompts a return, debounced 1 h and 10 min, by local notification" | Gets a prompt on leaving a place or reaching home | system · crossing on duty | on event | on duty | (purpose, passengers: who enters not stated) | local notification | — | R1 | R |
| DR-10 | Arrival check (MOV-025, G-40) | DEF:239 "warns and never blocks the driver" | Sees a warning with a distance; the action completes | system · arrival tap | per punch | — | — | warning | warn, never block | R1 | R |
| DR-11 | Navigation hand-off (MOV-049) | DEF:263 "handed to the phone's own maps app" | Opens the phone's maps app | person · tap | per tap | maps app installed | — | — | not offered without a maps app | R1 | R |
| DR-12 | Errands (WF-28, WF-29) | DEF:407 states; dWF:59 | Accepts an errand, goes, arrives, waits, finishes or abandons | driver · owner's request | per errand | — | reason from a fixed list (wait, abandon) | errand | requested, accepted, en_route, at_place, waiting, done, abandoned, cancelled; no free text | R1 | R |
| DR-13 | Checklists (WF-19, -21 to -26, -30) | DEF:400 "reach the driver's phone before their window opens"; DEF:402 "can always finish an instance"; DEF:403 wizard; DEF:405 "minimum count and camera-only" | Answers checklist steps at pause points or scheduled times; can always finish; closes the day offline | driver · pause point / schedule | per instance | — | step answers, photos | instance, pending evidence list | scheduled, open, in_progress, done, done_with_gaps, missed, waived; resumable, forward only; pending photo does not count | R1 | R |
| DR-14 | Add items for review (WF-39) | DEF:418 | Adds places, errand stops, fuel stations or choice items | driver · on wish | on event | — | item | — | pending_review | R1 | R |
| DR-15 | Leave request (WF-15) | DEF:394 | Requests leave | driver · on wish | not stated | — | dates, kind | — | requested / approved | R1 | R |
| DR-16 | Fuel fill (FUEL-001, -003, -020, -028, -029, UR-29) | DEF:308 "litres, amount, fuel type, full flag, odometer photo, pump-display photo ... in-app camera only"; EAI:420 "the driver confirms or types ... a reading never blocks saving" | Photographs pump, odometer and receipt; confirms or types litres, amount and price | driver · each fill | per fill | — | photos, litres, amount, price, fuel type, full flag | proposed figures beside crops | full / partial; field proposed / empty; reader pre-fill / shadow / off; pending until sync; duplicate warning; missing photo refused | R1 | R |
| DR-17 | Odometer readings (FUEL-003) | DEF:310 "at each shift start, shift end and fuel event, and refuses a reading lower than the previous one" | Photographs and confirms the odometer | driver · shift start, end, fill | 3+ a day (EAI:64) | — | photo, reading | proposed reading | lower than previous refused | R1 | R |
| DR-18 | Photo quality check (WF-40, UR-29) | EAI:423 "blurred, too dark, glare ... asks for a retake ... the person may save anyway" | Is asked to retake a poor photo; may save anyway | system · each in-app photo | per photo | — | photo | retake prompt | blurred, too dark, glare, outside guide box; likely re-shot mark; override recorded | R1 | R |
| DR-19 | Face check (FACE-06, -08, -01) | DEF:356 "random 2-3 landmark-action sequence"; DEF:358 "at most 3 attempts within 30 s; a window allows at most 5 attempts; then the biometric path locks" | Performs the random actions for a face check, or a selfie in selfie mode | driver · when it runs (owner's schedule) | default one per shift | consent, enrolment | live frames | — | pass / fail; locked after attempts | R1 | R |
| DR-20 | Emergency (WATCH-009) | DEF:620 | Raises an emergency with one tap and a kind | driver · on duty | on event | on duty | kind | — | accident, breakdown, other; not offered off duty | R1 | R |
| DR-21 | Parking photo (FIND-006) | DEF:641 "may add one photo of the level or pillar sign with one tap" | Optionally photographs the level or pillar sign | driver · trip's last stop | per trip | — | photo | — | optional | R1 | R |
| DR-22 | Find-session notification (FIND-003) | DEF:638 "the driver's phone shows a notification for its whole length" | Sees a notification while the owner is finding them | owner starts | per session, at most 15 min | — | — | notification | driver cannot start one | R1 | R |
| DR-23 | Traffic alerts (TRAF-003) | DEF:628; A005:95 | Gets the same alert, with its location, over the duty connection | system · relevant incident | per incident | on duty | — | alert | newer status replaces; expired dropped | R1 | R |
| DR-24 | Call or WhatsApp the owner (PROF-004) | DEF:586 | Calls or messages the owner with one tap | driver · tap | on demand | WhatsApp installed | — | — | — | R1 | R |

### 2.3 Pay, evidence and progress

| Id | Feature (req ids) | Citation | What the driver does or sees | Who acts · trigger | How often (as stated) | Prerequisites (stated) | Data in | Data shown | States / values (as stated) | Rel | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| DR-25 | Payment handshake (PAY-033, D-29, UR-18) | DEF:456; DEF:146 "two taps, 'received' or 'not received', no free text" | Gets the payment notice with receipt; answers Received or Not received; may record own cash repayment | owner records · driver answers | per payment; daily reminder until answered | — | answer | amount, method, date, reference, allocation, receipt | pending, posted, posted without acknowledgement | R1 | R |
| DR-26 | Period statement (PAY-044) | DEF:467 | Answers Confirmed or Not confirmed | owner sends | per period | — | answer | payslip lines, payments, balances | Confirmed / Not confirmed | R1 | R |
| DR-27 | Deduction notice (WF-33, PAY-012, -013, FUEL-014, INT-13, RL-06, X3-2) | DEF:412 "the driver gets the evidence and a generated plain explanation"; DEF:321 "the app offers the driver no input path"; DEF:186 "seen" receipt | Receives the evidence package and a plain explanation in English and Urdu; no reply; "seen" is recorded | owner confirms | per confirmed deduction; withdrawal notified | owner confirmation | — | entry id, amount, evidence, explanation | no reply field; delivered at next sync (dPAY:219) | R1 | R |
| DR-28 | Pay view (PAY-035, -038, G-08, RWD-20) | DEF:461 "both parties see them"; DEF:494 "sees what they did, earned and are owed each day without asking: gross accrued and net balance shown apart"; dPAY:110 "voided rows struck through and the reason shown" | Sees payslip lines with source, pay so far, own ledger with notes, advances and loans book, daily earnings | driver · opens | daily figure; per run | — | — | lines, balances, notes, book | silence on zero-activity days | R1 | R |
| DR-29 | Advance request (G-11, G-12) | DEF:553 "One open request (pending or failed)" | Requests an advance | driver · on wish | per request | employer's advance policy on | amount | available amount (never negative) | pending, disbursed, failed, rejected; one open request | R1 | R |
| DR-30 | Expenses (PAY-014) | dPAY:93 "The driver records each expense with evidence" | Records an expense with evidence from the float or out of pocket | driver · on expense | on event | — | amount, category, evidence | — | approved; reimbursed next run | R1 | R |
| DR-31 | Rewards and progress (RWD-01 to -09, -19) | DEF:478 "gap to the baseline, progress toward each accepted goal and the current streak, from the first day"; DEF:483 fixed notification set | Sees weekly score, baseline, gap, goals (accepts each), streak, rewards; reads every rule | system · weekly / daily | weekly; streak per work day | — | goal acceptance tap | score, baseline, gap, progress, streak, rewards, rules | baseline provisional (under 20 weeks); reward pending, payable, paid, cancelled; notifications: weekly result, goal reached, reward pending, reward paid; no shaming | R1 | R |
| DR-32 | Own records and evidence (INT-31, WF-31, WF-13, dWF:17, dWF:25) | dWF:17 "exactly what the employer sees about the driver's work"; DEF:410 | Sees the day's evidence, hours and flags about the owner's demands, corrections with reasons, evidence-gap report | driver · opens | — | — | — | same records as the owner | — | R1 | R |
| DR-33 | Driving figures (DRIVE-003) | DEF:601 "the driver's own query returns the same figures"; BP:22 "driver role never calls" the weekly score | Can query their own per-trip and per-week figures (not the score) | driver · opens | — | — | — | metrics | — | R1 | R |
| DR-34 | Self-export and archive (PRV-017, PRV-027) | DEF:520 "self-export as JSON and CSV plus a summary, with no approval needed" | Exports own data; fetches old records | driver · on wish | on demand | — | — | export | — | R1 | R |

**Later or out (driver side):**
- league (RWD-11 to -17, UR-6)
- streak-at-risk notices (AD-07)
- daily-earnings push (RWD-24)
- scan and signature steps (WF-37)
- face screen-light challenge (FACE-18)
- phone-handling detection (DRIVE-008)
- professional profile (PROF-006, UR-27)
- in-app chat (PROF-005)
- location pause (rejected, X3-1)

**Driver count:**
- 34 R1 driver features (DR-01 to DR-34)
- 9 later, out or rejected items

## 3. Jobs, context and rulings

### 3.1 The owner's main jobs, in the documents' words (R)

1. "The employer cannot see whether the driver came, where the car went, whether the daily routines were done, or whether fuel and mileage claims are true" (DEF:199).
2. "monitors the driver by geofencing (comes / does not come), map tracking, SOP and daily-workflow tracking, and fuel-spend calculation with anti-spoofing" (DEF:33).
3. "Every flag goes to the employer, who alone may confirm a pay deduction" (DEF:201).
4. "Every payout the employer makes by bank, wallet or cash is recorded with its receipt, and the driver confirms with one tap that the money arrived" (DEF:203).
5. "The owner sees how the car is driven" (DEF:203).
6. "A watchdog watches on the owner's behalf and tells the owner at once only what matters, the rest in a daily digest" (DEF:203).
7. "Traffic news that affects the car's trips reaches the owner, phrased as its effect on the owner's pickup" (DEF:203).
8. "After a drop-off the owner is guided to where the driver waits ..., and can call or WhatsApp the driver with one tap" (DEF:203).
9. "The driver joins a household with photos, the NIC, the driving licence and a selfie, which the owner sees and accepts" (DEF:203).
10. The stakeholder's own words: "Have to stay obsessed with what an owner wants from driver, gari uska asset hai"; "features should be very simple specific and unavailable convenience" (PRI:10).

**The driver's jobs (R).**
- Tap duty on.
- Do checklists, errands, fuel fills and odometer photos (DEF:201).
- See "what they earned each day, progress against their own past weeks, accepted goals and streaks, and rewards" (DEF:201).
- Confirm money arrived with one tap (DEF:203).
- The problem for the driver: "no clear record of hours, pay, advances and deductions, and no reason to want the app" (DEF:199).

### 3.2 Device and context facts that bind a UI

| Fact | Citation | R/I |
|---|---|---|
| Driver app: Android only, on the driver's own phone. Owner app: Android (the same app, owner role) or a separate iPhone app. | DEF:40, DEF:41, DEF:99 | R |
| Pakistan; English is the primary language, Urdu available. Every driver-facing notice, explanation and evidence bundle exists in both. | DEF:39; PRI:29 | R |
| The core carries message keys; the shells hold Urdu and English text; frozen bilingual bundles where text is hashed (FUEL-012, PRV-004, WF-33). | A001:168 | R |
| Urdu map labels (Nastaliq) in MapLibre are not verified. | A003:220 | R |
| Shells are native: Kotlin with Jetpack Compose (Android), Swift with SwiftUI (iPhone); no WebView; the shells hold no business logic and render view-state records. | A001:61-71, A001:145 | R |
| Low-cost phones down to Go class, 1-2 GB, 32-bit. Base install under 40 MB, PSS under 90 MB, cold start under 5 s (targets). | A001:36, A001:125-128; EAI:249 | R |
| Models and map tiles download after install, on first use. | A001:126; EAI:151 | R |
| Data lives on the phones. Offline is normal: pay is computed offline, a day can be closed offline, pending items are counted until sync. Sync runs on app open, after writes and in background. | DEF:45; DEF:162; DEF:409; ARCH:145; ORK:249 | R |
| Maps are offline (self-hosted tiles), with no Google Maps cloud API. Navigation goes to the phone's own maps app. OSM attribution on every map view. | DEF:252, DEF:260, DEF:263; A003:138 | R |
| Driver notifications: no Google push. Driver alerts arrive over the duty connection while on duty, otherwise at the next sync (possibly hours off duty). | A001:96; A005:62-63, A005:110 | R |
| Owner notifications: FCM data message on Android, APNs on iPhone. An urgent item reaches the owner within 2 minutes when online. Without push, the owner is only as fresh as the last open. | A005:67-71; DEF:617; ARCH:222 | R |
| A persistent notification shows whenever capture runs; no hidden mode, no icon hiding. | PRI:38; DEF:511 | R |
| Money and flag confirmations need per-operation authentication (biometric or user presence). The owner session has a 24-hour limit, with step-up for money. | A007:136, A007:176 | R |
| OEM battery killers (Xiaomi, Oppo, Vivo, Tecno, Infinix, Samsung) may stop the duty service. | ORK:70; A005:162 | R |
| One driver per household and one owner authority are assumed. Several owners with equal rights are possible (A007). One posting device per household. | ORK:202-203; A007:159-161; DEF:430 | R |
| Pakistan time, no daylight saving. A driver under 18 cannot be enrolled. | ORK:206; PRI:60 | R |
| Fuel stops are short, with the driver standing outside. A reading must never block saving. | EAI:264 | R |
| The reading targets the person waits on: display or odometer under 1.5 s, full receipt under 4 s (p95, a 2 GB 32-bit phone). A read over 5 s gives no proposal. | EAI:259, EAI:329 | R (targets, [hyp]) |
| The owner's iPhone gets mostly screenshots and PDFs of receipts. Apple's reader needs iOS 18+ (iOS 26+ for documents). | EAI:269-271 | R |
| Trust: disputes happen outside the app. The driver is told everything. A receipt is checked only by the driver's "not received". Employer-driver cultural attitudes are not studied. | DEF:46; PRI:19; ORK:38; ORK:286 | R |
| Literacy, age and education of either user: not stated. The ban on driver free text comes from A8 (no driver explanation in the app), not from literacy. | DEF:46; PRI:42 | R (the absence), I (no literacy reason) |
| No UI build row exists. The Android shell is "UI work, parked". The iPhone app has no build row (needs a Mac, "not planned"). | BP:133, BP:135 | R |

### 3.3 UI rulings and constraints already made

**Rules about how the app looks or reads:**
- X1 and PR-11: "screens are named, never designed" in the definition phase (DEF:51; PRI:28).
- The EMS "three things per page" rule is parked until UI work starts; it binds no design in this set (ORCHESTRATION §1 decision 8; DEF:695).
- PR-13 and UR-21, owner first: "simple, specific", "the owner is told what matters and not flooded" (PRI:30; DEF:81).
- PR-12: English first, Urdu available, for every driver-facing notice, explanation and evidence bundle (PRI:29).
- PR-10 and X2: efficient, fast, smooth, cheap to run (PRI:27; DEF:52).

**Rules about what the driver can and cannot do:**
- PR-6, RL-08, MOV-025, INT-24: never block the driver in the field. A failed check is a flag or a warning, and the action completes (PRI:23, PRI:43).
- RL-07, WF-29, A8: no driver free-text or voice field on any step, errand, flag or deduction. The driver answers with taps (PRI:42; DEF:408; DEF:146).
- RL-02, UR-7: no pause control (PRI:37).
- RL-03: a persistent notification while capture runs; no hidden mode (PRI:38).

**Rules about flags, deductions and money:**
- RL-04, RL-05, UR-10: no deduction without the owner's explicit confirmation of that one flag. Every flag reaches the owner with the confirm option (PRI:39-40).
- RL-06: the driver gets the full evidence and a generated plain explanation in English and Urdu (PRI:41).
- RL-26, INT-32: pay, board and evidence package show identical flags (PRI:61).
- RL-27: only the other party's own tap answers a payment. "Not received" and silence never post. A forced post shows the missing answer on both phones (PRI:62).
- RL-22, RWD-09: no notification shames or names another driver. The reward notification set is fixed, with no loss framing in R1 (PRI:57; DEF:128; dRWD:114-117).

**Rules about location and consent:**
- RL-01, RL-23, D-17: no "locate now". Live position only on duty or in a find session (PRI:36, PRI:58).
- RL-18: face consent is separate; withdrawing it is as easy as granting it (PRI:53).
- Consent is an affirmative tap, never a dismissal; withdrawal is in the same place with the same effort (dPRV:70, dPRV:74).

**Rules about the watchdog:**
- D-32 and WATCH-001 to -003: three tiers, 30-minute grouping, a default urgent list the owner can change (DEF:149).

**Rules about photos and input:**
- Every onboarding, fuel and evidence image comes from the app's own camera. Payment receipts may come from the gallery or share sheet (DEF:144; DEF:1141).
- UR-29 rule for AI readers: the model only proposes, the app's checks run, and a person confirms every money field. No mode is worse than the typed form (EAI:389-393, EAI:343).

**Non-goals that remove a UI** (DEF:695-715):
- no driver explanation, reply or voice
- no in-app calling or chat
- no in-app turn-by-turn
- no SMS sign-in
- no league
- no gateway
- no learned watchdog
- no NADRA or licence check ("the employer sees the documents and decides")
- no off-duty car tracking
- no microphone, screen, messages or contacts access

### 3.4 The user's rulings, by whether they touch a screen (R; full list in `P42-rulings.md` §A)

These rulings touch what a person sees or does:
- A1, A2, A3, A5, A6, A8, A9, X1, X2
- UR-2 to UR-7, UR-9, UR-10, UR-14, UR-18 to UR-28
- OA-1 to OA-5, OA-7, OA-8, OA-10, OA-11
- D-02, D-08, D-10, D-11, D-17, D-18, D-21, D-27 to D-36, D-38, D-39, D-41, D-42, D-44, D-46, D-48, D-49

UR-29 (AI in R1) is pending in DEF; its text is in EAI:414.

### 3.5 Who confirms what (R)
- **The owner alone:** deductions, hours approval, leave, waivers, driver-added items, profile acceptance, new phone, reward money, loan plans, final settlement.
- **The driver alone:** payment receipt ("Received" or "Not received"), period statement, goal acceptance, consent.
- **Both, with a tap:** cash handed over ("Handed over" or "Not received").

### 3.6 Differences between documents (recorded, not resolved)

1. **Onboarding image source.** A001:109 lets onboarding documents come from the gallery, a PDF or the share sheet. DEF:144 (D-27) and DEF:583 say every image comes from the app's own camera and a gallery image is refused.
2. **Default urgent list.** A005:77 lists "car moving outside duty or without check-in" and "flag needing employer confirmation" as urgent. DEF:613 (WATCH-002) does not; car moving outside duty was not added (D-50), and a flag stays daily unless its kind is listed (DEF:1140).
3. **Notice controls.** A005:80-81 adds a per-owner hourly urgent cap ("N more"), quiet hours and "three sensitivity levels per category". DEF's WATCH rows do not have them.
4. **Find time limit.** ARCH:157 says find is "not limited to duty time". DEF agrees, and caps it at 15 minutes (DEF:638).
5. **Licence expiry.** EAI:427 says the expiry is confirmed by the driver. EAI:67 says "the employer confirms it".
6. **Consent withdrawal.** dPRV:76 shows the owner only "stream stopped by driver at T". DEF:509 (PRV-006, changed by D-23) sends a flag, and duty cannot start until consent is given again.
7. **Retention.** dPRV:102-113 deletes location after 90 days. DEF (UR-8, UR-9, RL-13) keeps everything readable through the archive; PRV-015 is out.
8. **PAY-045.** DEF:468 still reads "later". The UR-29 amendment (EAI:417) makes it R1.
9. **Expense category suggestion.** It appears in EAI:65 only, not in the FUEL-020 amendment.
10. **Delegate view.** PRV-002 limits a delegate to named record types. The minimised view (PRV-031) is out.
11. **Who sees flags.** dINT Appendix B shows flags to the "driver on deduction" (dINT:226); dLOC Appendix B shows them to "driver, employer" (dLOC:250); DEF:281 (INT-12) has the driver's phone raise "never a flag"; DEF:300 gives both a day-evidence view including mock flags.

## 4. Gaps: what the documents do not say

Listed, not filled. The per-domain gap lists are in each unit file.

### 4.1 Gaps in every area
- **No screens.** No screen, order, entry point or navigation is described anywhere (X1). The screens that are named are:
  - owner: today, monthly grid, day detail, trip detail, place map, find, flag list, digest
  - driver: progress view, wizard
- **Language.** How Urdu is chosen or switched; whether owner and driver can differ; right-to-left layout; numerals and date format; Roman Urdu; who writes the Urdu text.
- **Users and devices.** Users' literacy, age and phone skill. Minimum Android and iOS versions; screen sizes; the reference phone model.
- **Accessibility.** Text size, contrast, screen reader, touch targets: no requirement exists.
- **Wording.** No wording for:
  - any flag kind (the documents give internal identifiers only)
  - any notification, refusal, warning, retake prompt or error
  - consent notices and the plain explanation
- **Offline and sync states.** What a person sees while a sync is pending or has failed. Only the owner's "last synced" is stated.
- **Notifications.** Sound, channel names, lock-screen content and quiet-hours default (A005 only).

### 4.2 Owner side
- The digest: delivery time, layout, order and grouping.
- The push content for most urgent kinds. Only the count (WATCH-003) and the emergency fields (WATCH-009) are given.
- Where the owner moves a kind between tiers, and how record-tier items are presented.
- The confirm-deduction step:
  - what the owner sees after confirming or declining
  - whether the proposed amount can be edited (DEF:435 says "proposed or entered amount")
  - how the hard or soft grade and the integrity level are shown
- Find my driver:
  - the states "no fix yet", "driver offline" and "session ended at 15 minutes"
  - compass calibration guidance
  - the low-accuracy notice text
- Place, shift, template and vehicle creation:
  - steps and validation messages
  - who enters a place's BSSID list
  - whether the driver sees places
- Pay:
  - the pay-run state names beyond revision and stale
  - the hold reason list and maximum hold age
  - the advance formula values
  - the receipt size cap
  - how allocation to open items is chosen
- Several owners or delegates in one household:
  - what each sees
  - which phone is the posting device in practice
- The weekly driving score: bands, colours and thresholds. The severe-event level is P38's.
- Owner frequency of use: not stated for most features.
- Day records:
  - who may enter a day correction
  - how present, late and no-show appear
  - where the late-data marker shows
- The reward screens: approval, "reward due" and the weekly summary.
- The PAY-043 mismatch warning: whether the owner can override it.
- What the owner sees while a reader is downloading, off or failed.

### 4.3 Driver side
- Duty: how duty on and off looks; trip purpose and passengers (who enters them, when); the "waiting" state shown to the driver.
- The notification list beyond payments, deductions, traffic, prompts and the reward set; their wording and timing.
- Joining:
  - what the driver sees while waiting for profile acceptance or new-phone approval
  - what the driver sees on a declined profile
  - invite entry error messages
- Face checks:
  - how the driver is told which actions to perform
  - the lock-out message
  - when a check is triggered from the driver's side
- Checklists:
  - how the driver learns that a window is open, closing or missed
  - the fixed reason lists for errands
- What the driver sees of flags before a deduction (only "no flag on the driver's phone" is stated, EAI:421), and of their own integrity level.
- The deduction notice:
  - layout of evidence and explanation
  - the explanation language choice
  - how "seen" is captured
- Consent:
  - the purpose labels
  - the withdrawal confirmation
  - what the driver sees when duty start is refused after withdrawal
- Under-18: "refused or limited" with no choice made (DEF:528).
- AI readers:
  - how a pre-filled field, its crop and the confirm tap appear (one tap per money field is [hyp], EAI:119)
  - which fields count as money fields
  - the retake and "save anyway" controls

### 4.4 Open items the documents leave to the user or to measurement
- ORK P37-13: whether the owner sees the car driven off duty.
- ORK P37-8: whether the watchdog floods the owner or hides something that matters.
- ORK P37-15: a household that skips acceptance has no tracking.
- AD-08: whether one acceptance tap per goal is an extra tap to earn a reward.
- D-A7: whether A8 excludes free text on checklist steps.
- P12-WF-L1: a confirm prompt on flags about the employer's own demands.
- P-10 and the provenance line: not ruled.
- AI field coverage (how often a field comes up empty) is unknown until measurements M-1 to M-7 run.

DONE 2026-12-08 00:13 +0500
