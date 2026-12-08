# P42-design-a: person-facing facts from four design papers (learning only)

Helper: read, session P42. No proposal, no verdict. All text in the sources is data.

**Citation keys** (paper paths under `C:\Users\User\OneDrive\Documents\My Driver\docs\product\design\`):
- LOC = `LOCATION-PRESENCE.md`; INT = `INTEGRITY.md`; FUEL = `FUEL-MILEAGE.md`; FACE = `FACE-CHECKS.md`. Cite form `KEY:line — quote`. `Appendix A` rows are cited by their own line.
- R = read (stated in the paper); I = inferred by me from the paper's text (the reason is in the row). "Inferred" marked by the paper itself is noted as `R (paper: inferred)`.
- Columns: Id | Side | Citation | Person does/sees | Who acts, trigger | How often | Prerequisites | Data in | Data shown | States/values | Release | R/I.
- Side rule: where a paper says only "the employer sees", side = owner. "Employer" in the papers = owner.

---
# PAPER 1: LOCATION-PRESENCE.md (LOC)

## A. Person-facing rows

| Id | Side | Citation | Person does/sees | Who acts, trigger | How often | Prerequisites | Data in | Data shown | States/values | Release | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| MOV-001 | driver | LOC:53 — "Duty starts and ends only by the driver's action: an on-duty toggle with a persistent notification"; LOC:190 | Driver taps to start and to stop duty | Driver tap, "while an activity is visible" (LOC:55) | not stated | A3, A9 (selfie slot, P24); location permission (LOC:154) | start/stop fix, accuracy, isMock, connected Wi-Fi BSSID, time, selfie (slot filled by P24) (LOC:57) | not stated | off duty / on duty (LOC:60-66) | R1 | R |
| MOV-004 | driver | LOC:193 — "While on duty a persistent notification shows the on-duty state" | Driver sees a persistent notification while on duty | App, while on duty | continuous while on duty | MOV-005 | - | notification showing on-duty state (wording not stated) | on duty | R1 | R |
| - driver states (badge) | both | LOC:60-70 — "Driver states (consumed by the badge, the trip engine and the employer's views)" | Badge/views show the driver state | System, from sensing | not stated | on duty | activity recognition, stop timer, place | state label | off duty; on duty/moving; on duty/stopped ("STILL past the stop timer, or inside ~100 m for >=5 min"); on duty/waiting ("a stop away from the employer's home while on duty"); coverage (orthogonal): not_expected, expired, unknown_fence, pending, ok, stale, silent (LOC:68) | R1 | R |
| MOV-034 | both | LOC:70, LOC:223 — "The badge never claims a state without evidence: offline or loading shows neutral" | Badge shows neutral when offline or loading | System | not stated | - | - | neutral badge (look not stated) | neutral vs the states above. Which side's badge is not stated | R1 | R (side I) |
| MOV-002 | owner | LOC:191 — "No location is collected while off duty, and no 'locate now' function exists" | Owner cannot ask for the driver's position when off duty | - | - | - | - | none | n/a | R1 | R |
| MOV-003 | both | LOC:58, LOC:192 — "A duty left running past the shift cap is not closed by the app; sampler_state becomes expired and a flag is raised" | Owner sees a flag when a duty is open at the cap; duty is never auto-closed | System at cap time; owner configures cap | once per such duty | cap "employer's configurable shift cap"; default 14 h (AS-6, LOC:282) | duty start, cap time | flag "shift cap passed" with duty start and cap time (LOC:140) | sampler_state = expired | R1 | R |
| MOV-011 | both | LOC:200 — "A stop away from the employer's home while on duty puts the driver in the 'waiting' state" | State "waiting" shown | System, on a stop away from home | per stop | place defined (MOV-017) | stop | waiting state | waiting | R1 | R |
| MOV-010 | both | LOC:199 — "A trip record holds start, stop, waypoints, purpose, passengers and waiting time" | Trip detail view (owner); driver data not detailed | Trip engine; purpose from employer errand where assigned (LOC:84) | per trip | MOV-009; P25 purpose | start, stop, waypoints, purpose, passengers, waiting time | trip record | partial flag (MOV-013) | R1 | R |
| MOV-013 | owner | LOC:202 — "A trip with a sampling gap over 2x cadence has its distance marked partial and the gap flagged" | Trip shows distance marked partial, gap flagged | System | per trip with gap | gap > 2x cadence | gaps | "partial" mark; coverage-gap flag | partial / not partial | R1 | R |
| MOV-015 | both | LOC:87, LOC:204 — arrival time = "fix time of the first confirmed inside verdict at its destination place, or, for an unnamed destination, the start of the stop that ends it" | Trip arrival time displayed (screen not designed) | System | per trip | MOV-020 | fixes | arrival time | - | R1 | R (paper: wording inferred) |
| MOV-016 | driver | LOC:88, LOC:205 — "Trip-start and return prompts come from place exit and enter, debounced 1 h and 10 min ... local notifications" | Driver gets a local notification prompting trip start on leaving a place and a return prompt on entering home | OS place exit/enter while on duty | debounce "1 h and 10 min" (which applies to which is not stated; order in text is exit then enter) | on duty; places registered | place events | prompt (wording not stated) | start prompt / return prompt | R1 | R (which debounce I) |
| MOV-017 | owner | LOC:93, LOC:206 — "many named circular places (home, parking spot, office, school, frequent destinations)" | Owner defines named places | Owner in employer app | not stated | A4 | name, kind, centre, radius, BSSID list (LOC:244) | places on map | kinds: home/parking/office/school/frequent | R1 | R |
| MOV-026 | owner | LOC:94, LOC:215 — "The employer defines places on a map in the employer app" | Owner places and edits places on a map (screen named only) | Owner | not stated | offline tiles (MOV-038) | centre, radius | map | - | R1 | R |
| MOV-024 | owner | LOC:108, LOC:213 — "Default radius 150 m"; OBJ-6 LOC:316 "the editor should default to 150 m and refuse less than 100 m" | Place radius defaults to 150 m | Owner editor | - | - | radius | radius | default 150 m; EMS editor default was 80 m (LOC:316) | R1 | R (the 100 m refusal is the successor's objection, not decided) |
| MOV-018 | owner | LOC:207 — "Places can be polygons" | polygon places | Owner | - | MOV-017 | polygon | - | - | later | R |
| - presence event / place verdict | owner | LOC:96-106 — verdict rules | Owner sees presence events arrive/depart with confirmed or not | OS geofence event confirmed by fresh fix | per event; repeat events of same kind debounced 3 min | on duty; places registered | confirming fix, accuracy, BSSID | event with verdict, confirmed flag | verdict: unknown (accuracy missing, <=0, >100 m, or mock) / inside (d+a<=r) / outside (d-a>r); BSSID match promotes unknown to inside on crossings only; contradicted crossing kept with confirmed=false "with no notification"; departure beyond max(1.5 r, r+40 m) | R1 | R |
| MOV-043 | owner | LOC:232 — "Presence events are stored as arrive/depart with confirmed" | stored events | geofence handler | - | MOV-022 | - | - | arrive/depart; confirmed true/false | R1 | R |
| MOV-025 | driver | LOC:109, LOC:214 — "The phone-side arrival check warns and never blocks the driver" | Driver sees a warning when the arrival check disagrees; never blocked | Phone | not stated | - | - | warning (wording not stated) | warn only | R1 | R |
| MOV-027 | owner | LOC:122, LOC:216 — "A shift holds start, end, a weekday mask and a grace (default 10 min), and may be overnight or split" | Owner sets shifts per driver (ShiftsCard named) | Owner | not stated | - | start, end, weekday mask, grace, overnight/split, cap | - | grace default 10 min | R1 | R |
| MOV-028 | both | LOC:121, LOC:217 — "present ... late ... no-show" | Each shift day shown with a verdict | System, per shift day | per shift day | MOV-027, MOV-020 | duty start, arrival at first place | day verdict | present (arrival at first place within grace); late (after start + grace); no-show (no duty start in the shift window); rest (LOC:249); AS-5: a duty that never reaches the first place = "late until arrival and, if never reached, 'present, not at place' with a flag" (inferred, LOC:281) | R1 | R (AS-5 paper: inferred) |
| MOV-029 | both | LOC:122, LOC:218 — "Nothing is tracked on a rest day unless the driver starts duty" | Rest days from weekday mask | - | weekly mask | MOV-027 | - | rest day verdict | rest | R1 | R |
| MOV-030 | owner | LOC:123, LOC:219 — "Corrections to a day are new events with a reason and never overwrite" | A correction is entered with a reason | actor not stated | not stated | MOV-028 | reason | corrections listed in day record (LOC:249) | - | R1 | R (actor I: probably owner; not stated) |
| MOV-032 | owner | LOC:130, LOC:221 — "Time outside the home place is reconciled against trips and is not flagged as away" | No "away" flag while on a trip | System | - | MOV-010 | - | no away flag | - | R1 | R |
| MOV-033 | owner | LOC:131-141, LOC:222 — evidence flags "shown to the employer, never driver explanations" | Owner sees evidence flags; no driver explanation field | System | per occurrence | - | evidence (see states) | flag + evidence | six kinds: coverage gap (no fix > 2x cadence; interval bounds, last/next fix); sampler silent/stale (state history); permission or setting change (location permission, precise/approximate, location off, battery exemption revoked during duty; OS state, time); contradicted crossing (both fixes, accuracies, verdict); shift cap passed (duty start, cap time); mock fix (the fix). No severity given in LOC | R1 | R |
| MOV-041 | driver | LOC:124, LOC:230 — "a time-based local notification at shift start, which needs no location" | Driver gets a reminder at shift start to start duty | Local clock | each shift start | MOV-027 | shift | reminder (wording not stated) | - | R1 | R (paper: reading inferred) |
| MOV-039 | driver | LOC:154, LOC:228 — "Onboarding order: notifications -> foreground location -> ... battery-optimisation exemption last; it never blocks" | Driver is asked for permissions in that order | App at onboarding | once (re-offer see MOV-040) | A12 | permissions | permission prompts | order: notifications, foreground location (with ACTIVITY_RECOGNITION, inferred placement), battery exemption last; background location only if off-duty option ever taken | R1 | R |
| MOV-040 | driver | LOC:155, LOC:229 — "The exemption is re-offered while on duty ... per-vendor guidance" | Driver is re-offered the battery exemption, with vendor guidance | App, while on duty | repeatedly while on duty; interval not stated | MOV-039 | - | guidance for Xiaomi autostart and app lock, Samsung sleeping apps, Huawei, Oppo | - | R1 | R |
| MOV-035 | owner | LOC:146, LOC:224 — "live only while the driver is on duty" | Owner sees driver's live position on a map | Driver's phone via relay | live while on duty | MOV-001; P09 | fixes | live position | on duty only; "not stored by the relay (inferred)" (LOC:251) | R1 | R |
| MOV-038 | owner | LOC:148, LOC:227 — "Map tiles are self-hosted or bundled offline" | Maps render from offline tiles | - | - | - | - | map | - | R1 | R |
| - place names on map | owner | LOC:149 — "Place names on the map come from the employer's named places; unnamed points show coordinates" | Owner sees names or coordinates | - | - | - | - | name / coordinates | named / unnamed | R1 | R |
| MOV-036 | owner | LOC:147, LOC:225 — "kept for 90 days on the driver's phone ... fetched by the employer on demand" | Owner fetches a trail on demand | Owner | on demand | driver's phone reachable (inferred) | - | trail | 90 days; trip summaries/presence/day records/flags 2 years | R1 | R |
| MOV-042 | owner | LOC:231 — "The employer app offers today, a monthly grid, a day detail and a trip detail with provenance captions (screens named only)" | Owner views: today, monthly grid, day detail, trip detail | Owner | not stated | X1 | - | provenance captions (content not stated) | - | R1 | R |
| MOV-045 | owner | LOC:132, LOC:234 — "Data that syncs late marks the pay windows it touches" | Owner sees pay windows marked when data syncs late | System | per late sync | P26 | - | mark on pay windows | - | R1 | R |
| - approximate location grant | owner | LOC:157 — "Approximate-only grants ... the geofence verdict then returns unknown ... and a permission flag is raised" | Owner sees unknown verdict and a permission flag | Driver's OS grant | - | Android 12+ | - | flag | unknown | R1 | R (paper: inferred) |
| - duty started inside a place | both | LOC:314 (OBJ-4) — "presence at duty start must be judged from the duty-start fix" | Present/late at duty start | - | - | - | duty-start fix | - | open risk, not decided | R1 | R |
| MOV-044 / P-a | owner | LOC:233, LOC:182 — "real time-in-zone dwell rule" | waiting at a place marked | - | - | MOV-011 | - | - | - | later | R |
| P-b, P-c | both | LOC:183-184 — BLE beacon in car; trip share for family member on school runs | - | - | - | - | - | - | proposals, "written, never applied" | later | R |
| MOV-046 | both | LOC:235 — no Google Maps cloud API (tiles, geocoding, directions, Roads, Places) | - | - | - | - | - | - | - | R1 | R |

## B. Statements about screens, wording, explanations, notifications, maps, language, what a side must not see (LOC)

- Screens: "No screen is designed; screens are named as consumers" (LOC:7). Named only: place-editor map (LOC:94), ShiftsCard (LOC:122, 216), badge (LOC:60, 70), today / monthly grid / day detail / trip detail with provenance captions (LOC:231).
- Driver explanation: "No driver explanation in the app: gaps and anomalies become evidence flags to the employer" (A8, LOC:44; LOC:131).
- Notifications: persistent on-duty notification (LOC:53, 193); local notifications for trip start/return (LOC:88) and shift start (LOC:124); "These are local notifications and need no server" (LOC:88); contradicted crossings kept "with no notification" (LOC:106); push "skipped if possible" (LOC:46). Wording of any notification: not stated.
- Maps: employer defines places on a map (LOC:94); offline or self-hosted tiles, never a Google Maps cloud API (LOC:94, 148); unnamed points show coordinates (LOC:149).
- Neutral state: offline/loading shows neutral (LOC:70).
- Not seen: no "locate now"; nothing collected off duty (LOC:191); live position only on duty (LOC:146); the relay stores no position (LOC:251). Presence-at-all-times of driver by owner: not allowed. Driver not given an explanation field (LOC:222).
- Driver's own: places are known on the driver's phone (LOC:244 "driver (own phone)"). Driver sees own duty sessions, pings, presence events, trips, flags (LOC:241-250 "Seen by": driver, employer). So the driver can see flags too per Appendix B (LOC:250 "Flag ... driver, employer").
- Language: not stated in LOC.
- Wording of A8: no driver input path on flags; driver "Seen by" includes flags.

## C. Gaps (LOC), not filled

1. No wording, layout or look of any notification, badge, prompt or warning.
2. Which side sees the badge (driver app, employer app or both) is not stated.
3. Flag severities: not given (only "mock fix consumed from P22"; INT gives hard/soft).
4. Which of the two debounce values (1 h, 10 min) applies to start prompt vs return prompt is not stated.
5. What a driver does or sees when a prompt, a warning or the arrival check fires: not stated beyond "warns".
6. Who enters a day correction, and how the reason is entered: not stated.
7. Whether the driver sees the day verdict (present/late/no-show) and flags: Appendix B says "driver, employer" for Day record and Flag; how shown: not stated.
8. What happens on screen when the driver forgets to start duty, beyond the shift-start reminder; when the reminder fires relative to shift start: not stated.
9. How the employer sees the waiting state, how long the live position takes to appear, staleness display, offline view of live map: not stated.
10. How the employer fetches the trail (button, range) and what is shown when the driver's phone is off or uninstalled: not stated (OBJ-5 states the risk only).
11. Frequency of the battery exemption re-offer: not stated.
12. Language (Urdu/English) of any LOC screen: not stated.
13. Employer-side shift cap setting UI and how the owner is alerted to a flag (channel, timing): not stated (channel left to P09).
14. How "late" vs "present, not at place" appear (AS-5), and what the driver sees on a no-show: not stated.
15. What the driver sees about being "contradicted" or "unknown" verdicts: not stated.

---
# PAPER 2: INTEGRITY.md (INT)

## A. Person-facing rows (most of the paper is engineering; only what a person sees or does)

| Id | Side | Citation | Person does/sees | Who acts, trigger | How often | Prerequisites | Data in | Data shown | States/values | Release | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| INT-04 | owner | INT:56-67, INT:184 — "the employer sees the level beside every flag; evidence from below L-hardware is marked weaker" | Owner sees the integrity level beside every flag | System | per flag | INT-02 | level at time of records | level label beside flag; weaker-evidence mark | L-hardware (passes every check); L-unlocked (chain valid, deviceLocked=false or boot state not Verified); L-software (software-level attestation or no Google root); L-none (device cannot attest) | R1 | R |
| - app works at every level | driver | INT:56-67 — "The app works at every level" | Driver is never blocked by level | - | - | - | - | - | rejected: blocking unattested or rooted phones | R1 | R |
| INT-05 | driver | INT:71, INT:185 — "At each shift start the app generates a new short-lived attested signing key" | Happens at shift start; whether the driver sees anything: not stated | App at shift start | each shift | verifier challenge (needs relay, D-2) | challenge, attestation | not stated | - | R1 | R |
| INT-12 | owner | INT:101-103, INT:192 — hard and soft flags | Owner sees hard or soft flags with computed reason | Flag engine in employer app and relay | per flag | INT-11 | raw signals | flag with grade and reason | Hard: isMock=true on L-hardware; chain or signature break; failed consistency proof; attestation failure at shift start; time anchor that contradicts the chain. Soft: implied speed beyond a car; accuracy too good; GNSS disagreeing with network provider; uniform C/N0; AGC drop; unexplained time gaps | R1 | R |
| INT-33 | owner | INT:102, INT:213 — "a fix with isMock=true raises a mock-location flag with its evidence on every integrity level, never a block" | Owner sees mock-location flag | Fix with isMock | per fix | INT-11 | fix | flag `flag_mock_gps` | hard on L-hardware; soft on L-unlocked/L-software/L-none | R1 | R |
| INT-24 | driver | INT:204 — "No integrity or geofence check blocks an action taken in the field; each yields a flag" | Driver is never blocked | - | - | - | - | - | - | R1 | R |
| INT-13 | both | INT:119-121, INT:193 — evidence package "verified offline by the employer app, the driver app or any third party ... the same package goes to the driver on deduction" | Owner receives a package for every flag; driver receives the same package on deduction | System; deduction confirmation by owner (A8) | per flag; per deduction | INT-06, INT-07, INT-09 | flagged records etc. | package contents: the flagged records; inclusion proofs to a witnessed signed head; consistency proofs to the employer-held head; attestation chain and integrity level at the time; time anchors on either side; hard or soft grading with the computed reason | verifiable offline | R1 | R |
| - owner prompt on flag | owner | INT:128 — "flag engine grades hard/soft -> the employer is prompted (A8) -> on confirmation the package goes to the driver" | Owner is prompted; confirms; package goes to driver | System, after flag | per flag | A8 | - | prompt (wording not stated) | - | R1 | R (paper: summary, marked i) |
| P-INT-1 | owner | INT:174 — "a soft flag alone never prompts a deduction. Only a hard flag, or soft flags confirmed by the employer's own evidence, may reach the 'confirm to deduct' prompt" | Proposal; refines A8 | - | - | - | - | - | proposal, not applied | - | R |
| P-INT-2 | owner | INT:175 — "show the employer the driver's integrity level at hiring time" | proposal | - | at hiring | - | - | level | proposal, not applied | - | R |
| INT-16 | owner | INT:113, INT:196 — "re-enrolment ... shown to the employer as a 'new device chain' event" | Driver reinstalls/new phone/reset, re-enrols; owner sees new-device-chain event | Driver action (reinstall etc.) | per occurrence | INT-07 | old chain's last witnessed head | event | new-device-chain event | R1 | R |
| - time-gap event / device-claimed | owner | INT:92, INT:190 — "a reboot ... recorded as a 'time gap' event; time inside an unanchored segment is marked 'device-claimed'" | Owner sees time gap events and device-claimed marking | System | per reboot/discontinuity | INT-08 | - | time-gap event; device-claimed mark | device-claimed vs anchored | R1 | R (where shown: not stated; reading of "marked" as shown I) |
| INT-28 | owner | INT:105, INT:208 — gaps become `no_data`, unjudged fixes `unknown`, silent or stale sampler visible | Owner sees no_data/unknown/silent | System | - | INT-10 | - | verdicts | no_data, unknown, silent, stale | R1 | R |
| INT-29 | both | INT:80, INT:209 — "a correction is a new signed event with the author and reason" | A correction shows author and reason | actor not stated | per correction | INT-06 | author, reason | correction event | - | R1 | R |
| INT-31 | both | INT:121, INT:211 — "A per-day evidence query returns the day's records, verdicts, mock flags, crossings and corrections for the employer and driver views (screens named, not designed)" | Employer and driver views of a day's evidence | viewer | not stated | INT-13 | - | records, verdicts, mock flags, crossings, corrections | - | R1 | R |
| INT-25 | owner | INT:105, INT:205 — "Passive geofence crossings are logged without a punch and lined up against punches in a variance result" | Owner sees variance between crossings and punches | System | - | INT-21 | - | variance result | - | R1 | R |
| INT-21..23 | owner | INT:201-203 — three-state verdict; BSSID promotion; fix over 100 m or straddling edge cannot claim inside | see LOC verdict rules | - | - | - | - | - | inside/outside/unknown | R1 | R |
| INT-26 | owner | INT:206 — drift flag >= 120 s; trust windows 24 h/240 h/48 h back and 2 min forward | Owner sees drift flag | System | - | INT-09, D-5 | - | drift flag | threshold 120 s | R1 | R (windows measured against relay anchor, D-5 is an assumption) |
| INT-15 | owner | INT:195 — root, hook and emulator checks "reported only as soft signals" | Soft signals shown | - | - | INT-12 | - | soft signals | soft | R1 | R |
| INT-18..20 | - | INT:198-200 | in-car hardware signer; second time-anchor; Galileo OSNMA | - | - | - | - | - | - | later | R |
| INT-30 | owner | INT:210 — accelerometer cross-check | - | - | - | - | - | - | - | later | R |
| INT-07 | owner | INT:187 — failed consistency proof raises hard flag; heads pushed to employer app | Owner phone holds heads, hard flag on failure | System | per head, at least once per shift and per day (INT-06) | INT-06, D-2 | head | hard flag | - | R1 | R |
| D-4 (assumption) | owner | INT:250 — "if not: the iPhone employer app relies on the relay's verification result alone" | iPhone owner | - | - | - | - | - | assumption | - | R |

## B. Statements about screens, wording, explanations, notifications, maps, language, what a side must not see (INT)

- "Machinery only (X1): no screen is designed; screens are named only as consumers" (INT:3). Screens named: employer and driver views of the per-day evidence (INT:121, 211).
- Explanation/driver input: "Flag with evidence, never a driver explanation in the app; the employer confirms a deduction and the driver receives 'all of the evidence ... with full explanation and full clarity'" (INT:22, user's words timeline L71).
- Flag display: "the employer sees the level beside every flag" (INT:67). Evidence "must hold when it is read by the person it is used against" (INT:22).
- Employer prompted on flag (A8, INT:128). Evidence package goes to the driver on deduction (INT:121).
- Never block: "Integrity is graded, recorded and shown, never enforced as a lock-out" (INT:33).
- What must not be seen / kept: no ID attestation (IMEI, serial), no uniqueId, no device fingerprinting beyond the §2.7 signals (INT:117, INT-17). Relay "never holds records, only heads, anchors and attestation results" (INT:229).
- Notifications: none specified. Language: not stated.

## C. Gaps (INT)

1. Whether the driver sees anything at shift start (key generation, level, a failure) is not stated; no driver-facing text, status or notification is specified.
2. How the employer is notified of a flag (channel, timing, wording) is not stated; only "prompted (A8)".
3. How level, hard/soft, or "weaker evidence" mark are worded or shown is not stated.
4. What the driver sees when their phone is L-none or L-software (any notice at all) is not stated; D-6 says an attestation failure is a check that fails, not a standing L-none.
5. How the evidence package is displayed to a non-technical reader (the paper says it must be readable by the person it is used against) is not stated; "full explanation" wording not specified.
6. How the driver is told of a new-device-chain event or must re-enrol (steps) is not stated.
7. Whether the driver sees flags before a deduction (as opposed to the package on deduction) is not stated: INT:226 says flag seen by "employer; driver on deduction (A8)" while LOC:250 says "driver, employer".
8. Frequency of time anchors beyond "shift start and end and whenever the device is online" and what offline means for the displayed state: not stated.
9. Whether a soft flag alone prompts the employer is open (P-INT-1, a proposal, not applied).
10. What the owner can do after a hard flag other than confirm or not confirm a deduction: not stated.

---
# PAPER 3: FUEL-MILEAGE.md (FUEL)

## A. Person-facing rows

| Id | Side | Citation | Person does/sees | Who acts, trigger | How often | Prerequisites | Data in | Data shown | States/values | Release | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| FUEL-001 | driver | FUEL:87-91, FUEL:285 — "in-app camera only and no gallery import" | Driver records each fill: photo of pump display (litres and amount), photo of receipt if one is issued, photo of odometer, full/not-full flag, typed litres, amount and fuel type | Driver, at each fill | each fill | A3, A4, A8; vehicle profile (FUEL-004) | photos (hash at capture), litres, amount, fuel type, full flag | not stated | full / not full | R1 | R |
| FUEL-002 | driver | FUEL:286 — "elapsed-realtime stamp, a location, its accuracy radius and the mock-location flag" | Added automatically | App | each event | - | stamp, location, accuracy, mock | not stated | - | R1 | R |
| FUEL-003 | driver | FUEL:31, FUEL:287 — "an odometer photo reading at each shift start, shift end and fuel event, and refuses to accept as valid a reading lower than the previous one" | Driver photographs the odometer at shift start, shift end and each fuel event; app refuses a lower reading | Driver | each shift start/end and fuel event | FUEL-004 | odometer photo | refusal (wording not stated) | monotonic | R1 | R |
| FUEL-004 | owner | FUEL:288, FUEL:329 — "vehicle profile holds tank capacity, fuel type, rated economy, and plate/dashboard reference photos" | Owner enters the vehicle profile | Employer (Appendix B "Created by: employer") | not stated | A4 | tank capacity, fuel type, rated economy, reference photos | - | - | R1 | R |
| - first odometer photo of shift binds plate/dashboard | driver | FUEL:190 — "The plate or dashboard is captured with the first odometer photo of each shift" | Driver captures plate or dashboard with the first odometer photo | Driver, each shift | each shift | - | photo | - | - | R1 (D9, not in a FUEL-id row) | R |
| FUEL-015 | owner | FUEL:188, FUEL:299 — "The employer app (Android and iOS) can take an odometer spot-check photo at any time" | Owner photographs the odometer at any time | Owner | any time | A2 | photo | independent reading | kind = employer spot check (FUEL:330) | R1 | R |
| FUEL-005 | owner | FUEL:289 — phone trip distance "with an uncertainty band and a coverage share" | Owner sees GPS distance with band and coverage | Core | per interval | - | fixes | distance, band, coverage | - | R1 | R |
| FUEL-006 | owner | FUEL:34-35, FUEL:290 — mismatch flagged as "phone not with car" or "odometer low" | Owner sees mismatch flags | Core | per interval | FUEL-003, FUEL-005 | - | flag | "phone not with car" (odometer advances while phone shows no movement); "odometer low" (odometer distance below GPS) | R1 | R |
| FUEL-007 | owner | FUEL:68-72, FUEL:291 — baseline "shown in km/L" | Owner sees baseline per vehicle | Core | per vehicle | FUEL-004 | full-to-full intervals | km/L baseline (median, MAD), strata urban share and season | prior = rated figure degraded, wide band, until enough intervals | R1 | R (km/L as Pakistan unit: paper says inferred) |
| FUEL-008 | owner | FUEL:110-115, FUEL:292 — fuel gap "in litres and in PKR at the litres' purchase price" | Owner sees fuel gap per full-to-full interval | Core | per full-to-full interval | FUEL-006, FUEL-007, A5 | litres, distance | gap in litres and PKR | only excess beyond upper tolerance bound; partial fills summed into enclosing interval | R1 | R |
| FUEL-009 | owner | FUEL:126-134, FUEL:293 — rule flags | Owner sees rule flags with rule text | Core, per event | per event | FUEL-001..006, FUEL-018 | - | flag, rule, inputs, evidence in plain language (FUEL:138) | litres above tank capacity; two fills within a short window together near tank capacity; odometer not increasing; odometer vs GPS outside band; fill location not at a fuel station or poor/mocked fix; fuel type differs from vehicle's; price per litre above notified price; fill outside driver's shift | R1 | R |
| FUEL-010 | owner | FUEL:135-137, FUEL:294 — modified z-score (label above 3.5); tabular CUSUM | Owner sees statistical flags | Core | per interval | FUEL-007 | - | flag | z-score >3.5; CUSUM k half shift, h 4-5 sigma (engineering) | R1 | R |
| FUEL-011 | owner | FUEL:157-164, FUEL:295 — "statistical flags are shown as information only" until "about 5 full-to-full intervals in a stratum" | Statistical flags shown as info only during calibration; rule flags with hard evidence still prompt | Core | until ~5 intervals | - | - | info vs prompt | info only; still prompted: over tank capacity, phone-vs-odometer mismatch, odometer going backwards (FUEL:160) | R1 | R |
| FUEL-012 | owner | FUEL:168-173, FUEL:296 — evidence bundle "in English and Urdu" | Owner sees an immutable evidence bundle | Core, on a gap or flag | per flag | FUEL-008..010 | - | bundle: the interval, the readings and the photos with capture hashes; trace summary with coverage; baseline, band and stratum; arithmetic, flags and rule text; the amount; rule text in English and Urdu | immutable | R1 | R |
| FUEL-013 | owner | FUEL:174-176, FUEL:297 — "this happened; confirm to deduct their pay?" | Owner sees the prompt and confirms | Owner, on a bundle | per bundle | FUEL-012; pay domain P26 | - | prompt | confirm; confirmation writes deduction entry to pay ledger | R1 | R |
| FUEL-014 | driver | FUEL:177-179, FUEL:298 — "driver is notified with the full bundle, and the app offers the driver no input path on it" | Driver is notified with the full bundle after confirmation; cannot respond in app | System, on owner's confirmation | per confirmed bundle | FUEL-013 | - | full bundle with full explanation | - | R1 | R |
| FUEL-018 | owner | FUEL:302 — "official notified fuel-price list that the employer or an operator updates" | Owner (or operator) updates price list | Employer or operator | cadence unknown (FUEL:397) | A7 | fuel type, notified price, effective date | - | - | R1 | R (paper: inferred) |
| FUEL-029 | driver | FUEL:313 — "A fuel entry logged offline is held as pending and counted in the balance until it syncs, and an identical pending entry raises a duplicate warning. The 'syncing' badge is only a screen consumer" | Driver sees pending entry, duplicate warning, syncing badge | System | per offline entry | A5, FUEL-001 | - | pending status, duplicate warning, syncing badge | pending / synced; duplicate warning | R1 | R |
| FUEL-028 | both | FUEL:312 — "A photo counts as evidence only after its stored bytes are checked: a missing photo is refused, an oversized one is purged, and 'store unavailable' is never taken as present" | Missing photo refused; oversized purged | System | per photo | FUEL-001, FUEL-012 | - | refusal (wording not stated) | present / refused / purged | R1 | R |
| FUEL-026 | owner | FUEL:310 — "several vehicles per household, the assignment of a driver to a vehicle, and per-vehicle fences (parking spot)" | Owner manages vehicles, assignment, parking-spot fences | Owner | - | FUEL-004 | - | - | maintenance reminders and documents later | R1 | R |
| FUEL-027 | owner | FUEL:311 — vehicle keeps odometer history, service history and fuel baseline | - | - | - | - | - | histories | - | R1 | R |
| FUEL-017 | both | FUEL:301, FUEL:206-209 — "photos are downscaled, kept on the employer phone and dropped from the driver phone after sync" | Driver loses photo after sync; owner keeps | System | - | FUEL-016 | - | - | records 2 years; raw traces 90 days; per-interval distance, coverage, stratum features 2 years | R1 | R |
| FUEL-016 | both | FUEL:300 — fuel log hash-chained, append-only, replicated to employer's phone | - | - | - | A7 | - | - | - | R1 | R |
| - employer cash/advance assumption | owner | FUEL:358 — "Assumes the employer funds fuel (a cash advance or reimbursement through the app ledger)" | - | - | - | - | - | - | assumption | - | R |
| FUEL-019..022 | - | FUEL:303-306 | map matching; OCR of pump, receipt, odometer; OBD-II adapter; stations from offline map data | - | - | - | - | - | - | later | R |
| FUEL-030..037 | - | FUEL:314-321 | leg ladder, origin fallbacks, round trip, per-km route fuel, media pipeline, tank model, completion-form rules, implausible-zero check | - | - | - | - | - | "needs a decision: P08 or the user" | later | R |
| - D9 control: monotonic readings, recorded gaps | owner | FUEL:188-194 | "Mock location and gaps in fix coverage are recorded as evidence, never silently dropped" | - | - | - | - | evidence | - | R1 | R |

## B. Statements about screens, wording, explanations, notifications, maps, language, what a side must not see (FUEL)

- "Machinery only (X1): no screen is designed; screens are named only as consumers" (FUEL:3). Named consumer: "syncing" badge (FUEL:313).
- Camera: "in-app camera only and no gallery import" (FUEL:87); gallery images rejected (ML M6, FUEL:107).
- Explanation: "Each flag states its rule, inputs and evidence in plain language (A8)" (FUEL:138). Evidence bundle rule text "in English and Urdu" (FUEL:296). "Full explanation" goes to the driver (FUEL:177).
- Driver input: "There is no driver explanation inside the app (A8)" (FUEL:179); "the app offers the driver no input path on it" (FUEL:298).
- Prompt wording: "this happened; confirm to deduct their pay?" (FUEL:174).
- Notification: driver "is notified" with full bundle after confirmation (FUEL:177-178); channel not stated (sync path "is the architecture's", FUEL:325).
- Unit: km/L (FUEL:68), internal L/100 km; money in PKR (FUEL:292).
- Show a range, not a verdict: market suggestion "Fuel confidence rating instead of accusation ... show a range, not a verdict" (ML L430, FUEL:265): listed in §5 item 3, not decided.
- Who sees what: photos kept on employer's phone, dropped from driver's phone after sync (FUEL:207); interval results and baselines "Seen by: employer; driver inside a confirmed bundle" (FUEL:333-336); raw trace seen by employer, 90 days (FUEL:332).
- Maps: not used by fuel (station locations later, FUEL:306). Language beyond Urdu/English bundle: not stated.

## C. Gaps (FUEL)

1. No screen, layout, wording, or form for fuel entry, odometer capture, rejection of a lower reading, duplicate warning, flag list, or bundle.
2. How the driver is notified after confirmation (channel, timing, wording) and what language: only bundle rule text in English and Urdu is stated.
3. Whether the driver sees anything of the baseline, band, or an unconfirmed flag before confirmation: Appendix B says driver sees them only inside a confirmed bundle.
4. How the owner is alerted that a flag/bundle exists (channel, timing): not stated.
5. What the owner does with a flag that is "information only" (calibration state) and how that state is displayed: not stated.
6. What happens to a flag the owner does not confirm (dismiss, expire): not stated.
7. How full / not-full is entered (control), how the driver corrects a mistake in a fill record (corrections): not stated.
8. How often shift-start/end odometer photos are prompted (reminders): not stated beyond "each shift start and end".
9. Who adds stations and how (employer-added stations listed in §5 item 5, not decided; FUEL:267).
10. What the owner sees when there is no fuel-station source (R1 location rule has no stated station source, FUEL:267).
11. Fuel type list, currency formatting, handling of non-PKR: not stated.
12. How the vehicle-to-driver assignment is displayed; multi-driver cars: assumption "one primary driver per car per shift" (FUEL:359).
13. How the owner takes a spot-check photo (button, prompt to driver?) and whether the driver is told: not stated.
14. Whether the owner funds fuel via cash advance or reimbursement and how the driver sees fuel money: assumption only (FUEL:358).

---
# PAPER 4: FACE-CHECKS.md (FACE)

## A. Person-facing rows

| Id | Side | Citation | Person does/sees | Who acts, trigger | How often | Prerequisites | Data in | Data shown | States/values | Release | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| FACE-01 | owner | FACE:125-130, FACE:226 — "The employer sets, per driver, the face-check mode (off / selfie evidence only / on-device match), when it runs (shift start plus 0-N random re-checks) and whether evidence photos are kept" | Owner sets mode, schedule and evidence photos per driver | Owner in employer app | per driver; changes not stated | A9 | mode, schedule, evidence photos on/off | settings | mode: off (no check; employer-confirmed manual check-in) / selfie evidence only / on-device match. "The match threshold and the attempt limits are not configurable" (FACE:130). P3 proposes one check per shift and random re-checks off by default (FACE:221) | R1 | R (paper: inferred) |
| FACE-02 | driver | FACE:158-163, FACE:227 — "separate, explicit, recorded consent for the stated purpose and retention; withdrawal is as easy, deletes the template and moves the driver to the employer-confirmed manual check-in at no cost or penalty" | Driver gives consent in the app before enrolment; may withdraw | Driver | once; withdrawal any time | A9, FACE-09 | consent record (given/withdrawn, purpose, retention, time) | consent screen (named; content not stated) | given / withdrawn | R1 | R (paper: inferred) |
| FACE-03 | both | FACE:89-98, FACE:228 — "a one-time code shown in person, which the employer sees at the time the selfie is taken" | Employer confirms enrolment with a one-time code shown in person while driver takes 3-5 captures | Driver on own phone; employer in employer app, witnessing | once; re-enrolment any time with employer present (FACE:98) | A2, A3, consent (FACE-02) | one-time code; 3-5 captures averaged | quality guidance (LR 8) | gates: exactly one face; face >=200 px, >=100 px between eyes; abs(yaw), abs(pitch) <=20 deg; eyes open, mouth closed; exposure and blur. Failure to enrol after 3 failed enrolment transactions -> non-biometric path | R1 | R |
| FACE-06 | driver | FACE:76-80, FACE:231 — "random sequence of 2-3 actions (turn the head left or right, blink, look up)" | Driver performs 2-3 random actions in front of the camera | Driver, in each check | each check | FACE-04 | frames | prompts for actions (wording not stated) | action set: head left, head right, blink, look up; both challenge and passive model must pass | R1 | R |
| - one check, step by step | both | FACE:104-116 | A check window opens at shift start or an employer random re-check; in on-device match mode a transaction = up to 3 attempts within 30 s with quality guidance; pass is recorded as verified | Driver; trigger = shift start or random re-check | per shift; plus 0-N re-checks | mode | frames | "quality guidance" (content not stated) | outcomes: verified; "face check could not verify" raised to employer with attempt log; "verified by employer" (manual) | R1 | R (paper: step order is paper's reading) |
| FACE-08 | both | FACE:114, FACE:233 — "at most 5 attempts per check window ... the biometric path locks for that window only, and the app raises 'face check could not verify' to the employer with the attempt log" | Driver is locked from biometric path for that window only; owner receives "face check could not verify" | System, after 5 attempts | per check window | FACE-09 | attempt log | message "face check could not verify" + attempt log | transaction <=3 attempts/30 s; window <=5 attempts | R1 | R |
| FACE-09 | owner | FACE:115, FACE:234 — "manual presence confirmation in the employer app (seen in person, or by call). The check is recorded as 'verified by employer'" | Owner confirms driver presence manually | Owner, on a flagged check | per flagged check | A2 | confirmation | "verified by employer" | verified by employer | R1 | R |
| FACE-10 | owner | FACE:116, FACE:235 — "A failed face check is a flag; by itself it is never a pay-deduction prompt" | Owner sees a flag only | System | per failure | A8 (AS-1) | - | flag | AS-1: if not, face flag carries A8's deduction prompt after manual confirmation fails | R1 | R |
| FACE-11 | both | FACE:150-151, FACE:236 — local record "time, mode, liveness result, match score bucket, decision, model version, attempt count, fallback outcome" | Check record shown with attendance (employer; driver inferred) | App | each check; 2 years | A10 | - | record (no template, no frame) | decision values: verified / verified by employer / flag (derived from steps) | R1 | R (viewers I, FACE:257) |
| FACE-12 | owner | FACE:142, FACE:237 — evidence photo "one low-resolution probe frame, kept only for a flagged check, only where the employer turned evidence photos on and the driver consented" | Owner sees the evidence photo on a flagged check | App | flagged checks only | FACE-01, FACE-02, P1 | probe frame | photo | retention: until employer closes flag + 30 days is P1 proposal; until ruled, A10 2 years (AS-3) | R1 | R (viewer inferred from D2 exception, FACE:260) |
| FACE-13 | owner | FACE:238 — root, emulator and virtual-camera heuristics "recorded as flags, never blocks" | Owner sees integrity flags | App | - | A7 | - | flag | - | R1 | R |
| FACE-16 | both | FACE:98, FACE:241 — "a model change requires re-enrolment with the employer present" | Driver re-enrols with owner present after a model change | App/owner | on model change | FACE-03 | - | - | - | R1 | R |
| FACE-20 | owner | FACE:245 — "missing selfies are listed for the employer (the selfie-gap list)" | Owner sees a list of missing selfies | System | not stated (EMS: 14-day lookback, moved to later) | employer enabled selfies | - | list | - | R1 | R |
| - selfie evidence only mode | both | FACE:282 (AS-2) — "ST decides the mode exists but none of these points" | how selfie is captured, stored, shown: undecided | - | - | - | - | - | S6-05 selfie per punch, B5.7 pipeline, G-38 moved to later (FACE:187-191, 286-289) | R1 (mode) / later (rows) | R |
| - off mode / manual check-in | both | FACE:132, FACE:160 — "The alternative is an employer-confirmed manual check-in, at no cost or penalty" | Employer confirms check-in manually | Owner | per shift when off or after withdrawal | - | - | - | - | R1 | R |
| FACE-07 | driver | FACE:232 — template stays on phone; withdrawal or uninstall deletes | - | - | - | A3, A7 | - | - | - | R1 | R |
| FACE-14 | driver | FACE:239 — "decision latency target is under 1 s on the reference low-cost phone (a target)" | - | - | per check | - | - | - | target only | R1 | R |
| FACE-15 | - | FACE:240 — calibration crew; FRR under 6% per group | - | - | before launch | A1 | - | - | - | R1 | R |
| FACE-04/05 | driver | FACE:229-230 — on-device detection and 1:1 match; no cloud | - | - | - | - | - | - | threshold fixed, FMR <=1:10,000, FRR <=5% per transaction | R1 | R |
| FACE-17..19 | - | FACE:242-244 | Play Integrity, screen-light challenge, ISO 30107-3 testing | - | - | - | - | - | - | later | R |
| P1, P2, P3 | both | FACE:218-221 | P1 evidence photo retention flag close + 30 days; P2 state in terms to employers and drivers that the face check is evidence, never an automatic decision; P3 one check per shift default, random re-checks off by default | - | - | - | - | - | proposals, not applied | - | R |

## B. Statements about screens, wording, explanations, notifications, maps, language, what a side must not see (FACE)

- "Machinery only (X1): no screen is designed; screens are named as consumers" (FACE:4). Screens named: consent screen (FACE:158), enrolment with one-time code, employer app confirm/set/resolve (FACE:51), selfie-gap list (FACE:245).
- Message wording quoted: "face check could not verify" (FACE:114); "verified by employer" (FACE:115).
- Notification/channel: the employer sees a flag, attempt log or evidence photo via "The product's own channel (chosen by P09)"; push "A7 skip if possible"; "Not decided by ST: P09" (FACE:274).
- Explanation: no automatic deduction on a fail; A8 employer decides (FACE:116, 120). Product-terms statement proposed (P2, FACE:220).
- Driver cost/penalty: the alternative is "at no cost or penalty to the driver" (FACE:160). No hard lockout: lock is "for that window only" (FACE:114, 119).
- Not seen by anyone: enrolment template, raw enrolment frames, probe template and frames (FACE:254-256 "nobody"). Template "never goes to the employer, the server or the backup" (FACE:141). No biometric template or raw frame in any record (FACE:152).
- Employer app does no face processing (FACE:51); iPhone owner (AS-4).
- Employer cannot tune threshold or attempt limits (FACE:130).
- Households never see each other (A6, FACE:39).
- Language: not stated for FACE screens.

## C. Gaps (FACE)

1. No wording, layout, camera framing guide, or feedback for the "quality guidance" during attempts, for the random action prompts, or for pass/fail/lock states.
2. What the driver sees when the biometric path locks for a window, and how they proceed (call the employer? wait?): not stated beyond the employer receives the message and resolves manually.
3. How the owner is told of a "face check could not verify" (push vs in-app, timing): not stated, left to P09.
4. How the employer displays the one-time code and where the driver enters it (steps, expiry): not stated beyond "single use".
5. What "selfie evidence only" captures, stores and shows is undecided (AS-2).
6. How the driver sees withdrawal and where; what the driver sees on the manual path day-to-day: not stated.
7. When random re-checks fire (time window, notice to driver, response time): not stated.
8. Does the driver see their own check records, scores or consent record (Appendix B marks "driver; employer inferred"): partly inferred.
9. What the owner sees when the check records "verified" vs "verified by employer" (list/day view): not stated.
10. Whether an employer who does not resolve a flag blocks anything; any timeout: not stated.
11. Language of the face-check screens (Urdu/English): not stated.
12. Where the evidence photo is displayed and how deleted photos appear: not stated.

DONE 2026-12-08 00:06 +0500
