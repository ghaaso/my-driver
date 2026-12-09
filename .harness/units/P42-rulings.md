# P42 rulings extract (learning only; facts with citations; no design, no verdict)

Tags: D = `docs\product\DEFINITION.md`; P = `docs\product\PRINCIPLES.md`; O = `docs\product\OPEN-RISKS.md`; OR = `docs\orchestration\ORCHESTRATION.md`. Marks: R = read in the text, I = inferred. "Sees/does" = touches what a person sees or does. Read: D 1-206, 671-716, 1116-1162; P all; O by grep context (lines 19-400 hits; two long lines read separately: 30, 42); OR all (read gate). Not read: D §3 (requirement rows), D §6, D 207-670, 717-1115 (outside brief).

## A. Rulings, one line each (sees/does: Y = touches what a person sees or does, N = process/architecture/data only)

### Answers and rules A1-A12, X1-X3 (D:37-53)
- A1 D:39 — "Launch in Pakistan. English and Urdu both available; English is the primary language." Y (R)
- A2 D:40 — "Driver app: Android. Employer app: Android and iPhone." Y (R)
- A3 D:41 — "The driver's own phone only." Y (R)
- A4 D:42 — "No device in the car now; room is left for hardware later." N (R)
- A5 D:43 — "The app holds and pays money; ... Rewards are funded by the employer and can be paid through the app. (Narrowed for R1 by UR-2.)" Y (R)
- A6 D:44 — "own-past progress plus an opt-in anonymous league; no public ranking. (League later, UR-6.)" Y (R)
- A7 D:45 — "Data lives on the phones; no big servers; ... 10,000 to 30,000 users. No third-party cloud APIs; Google push and Play Integrity skipped if possible." N (R); effect on notification delivery is I (see O:36).
- A8 D:46 — "No driver explanation in the app: flag with evidence, the employer confirms a pay deduction, the driver gets all the evidence and a full explanation. Disputes happen outside the app." Y (R)
- A9 D:47 — "Selfies and face recognition are in scope." Y (R)
- A10 D:48 — "Location trails 90 days; attendance, fuel, expense and reward records 2 years; ..." (changed by UR-8, UR-9, OA-9). N (R)
- A11 D:49 — "The architects choose the app technology; the core is Rust." N (R)
- A12 D:50 — "Google Play, declared as a monitoring app; direct download only as a fallback." N (R) (I: Play declaration may show on install)
- X1 D:51 — "Machinery only: screens are named, never designed." Y (R)
- X2 D:52 — "Optimise for efficiency, speed, smoothness and low operating cost." Y (I: smoothness is felt) 
- X3 D:53 — "Improvements go in as proposals for the user; none changes a requirement unless the user accepts it." N (R)

### User rulings UR-1 to UR-29 (D:61-89; UR-n is on line 60+n)
- UR-1 D:61 — phone's own location services allowed; "every Google Maps cloud API ... is not." N (R)
- UR-2 D:62 — "Without a licensed custodian, R1 only records payouts made through an outside rail." Y (R) (what the app does with money)
- UR-3 D:63 — "no legal deduction floor; the employer sets the floor." Y (R) (employer setting)
- UR-4 D:64 — "Face-check evidence photos are deleted 30 days after the flag closes." Y (R) (photos disappear)
- UR-5 D:65 — "A failed face check goes to the employer as a flag for investigation." Y (R)
- UR-6 D:66 — "The league is not in R1; architecture and design keep room for it." Y (R)
- UR-7 D:67 — "The driver may not pause location on duty in the employer's car." Y (R)
- UR-8 D:68 — "Location stays readable: long-term storage goes on a separate, own, cheap-storage server." Y (I: old data stays viewable)
- UR-9 D:69 — "No privacy limits: the product is fully transparent and everyone consents." Exception face-check photos 30 days. Y (R)
- UR-10 D:70 — "Every flag goes to the employer; pay is cut only when the employer confirms; nothing is deducted automatically." Y (R)
- UR-11 D:71 — P08 decides minor proposals itself. N (R)
- UR-12 D:72 — no review of the deliverable; commit nothing. N (R)
- UR-13 D:73 — all coding on Sonnet, medium/high effort. N (R)
- UR-14 D:74 — "No payments partner in R1; the app records payments made by bank or wallet." Y (R)
- UR-15 D:75 — "Our server may fetch Google's public revoked-keys list daily." N (R)
- UR-16 D:76 — maximum parallel building. N (R)
- UR-17 D:77 — save-point commit and `build`-branch commits allowed. N (R)
- UR-18 D:78 — "the employer sends the transfer receipt (photo or PDF) into the app; the app records the payment and notifies the driver; the driver confirms the money arrived (a handshake); the record shows both sides. Cash: the employer enters the salary paid; the driver acknowledges." Y (R)
- UR-19 D:79 — advances and loans ledger; instalments employer-configured; "Final pay = salary minus confirmed deductions (UR-10) minus instalments due minus advances, visible to both sides." Y (R)
- UR-20 D:80 — "Driver onboarding asks for photos, the national identity card (NIC), the driving licence and a selfie." Y (R)
- UR-21 D:81 — "Owner first: ... features are simple, specific, and a convenience the owner cannot get elsewhere." Y (R)
- UR-22 D:82 — "speed against the speed limit, speed variation, and harsh acceleration, braking and cornering ... as metrics and events." Y (R)
- UR-23 D:83 — "Owner notifications are essential and work like a watchdog ... ranked so the owner is not flooded." Y (R)
- UR-24 D:84 — "Traffic alerts: news of closures, jams and incidents relevant to the car's trips, for owner and driver." Y (R)
- UR-25 D:85 — "Find my driver: after a drop-off the owner is guided to where the driver and car wait (direction and distance, live...)." Y (R)
- UR-26 D:86 — "R1 has one-tap call and WhatsApp to the driver through the phone's own apps; no in-app calling or chat in R1." Y (R)
- UR-27 D:87 — driver profiles as a professional network: not in R1. Y (R) (removes a screen)
- UR-28 D:88 — owner signs up with a passkey; driver joins "by an in-person invite code or a QR code shown on the owner's phone; a new driver phone needs the owner's in-person approval"; R1 sends no SMS. Y (R)
- UR-29 D:89 — planning team builds nothing; implementer teammate builds from this repo. N (R)

### Orchestrator rulings OA-1 to OA-12 (D:99-110; OA-n is on line 98+n)
- OA-1 D:99 — "One Android app: the user picks driver or owner at sign-up; the employer's iPhone app stays separate." Y (R)
- OA-2 D:100 — "The owner sees when each driver's phone last synced" (WATCH-008). Y (R)
- OA-3 D:101 — QR confirmation of a payment between two offline phones: later. Y (R)
- OA-4 D:102 — "Navigation is handed off to the phone's own maps app; no turn-by-turn in R1." Y (R)
- OA-5 D:103 — parked location saved automatically at last stop "with an optional photo of the level or pillar sign". Y (R)
- OA-6 D:104 — own fleet's slow-speed reports are one traffic-alert source. N (R)
- OA-7 D:105 — money movement MNY-01..09 R1; pay instructions with IBAN/Raast ID and reference code, one-tap period statement R1; receipt reading later. Y (R)
- OA-8 D:106 — offline maps; polygon places; find-my-driver live fix; geofence "three-state verdict". Y (R)
- OA-9 D:107 — server archive R1; photos upload to our storage; records stay 90 days on phone. N (R) (I: old items fetched from server)
- OA-10 D:108 — selfies, face-check photos and onboarding documents stored on our server and the employer can see them. Y (R)
- OA-11 D:109 — "GPS every 1 s while moving on duty ... weekly driving score 0 to 100 for the owner ... not a pay or reward input; speeding flags on inferred limits are daily by default". Y (R)
- OA-12 D:110 — "the driver's phone produces signed evidence ... never verdicts"; no Play Integrity. N (R)

### Decisions D-01 to D-50 (D:118-167; D-n is on line 117+n); Y = touches a screen
- D-01 D:118 later: custodian wallet book. N. D-02 D:119 employer deduction floor setting "must be set before the first deduction posts". Y. D-03 D:120 chain anchor. N. D-04 D:121 daily-wage drivers paid through period run. N. D-05 D:122 job-leg estimates, tank model later. N. D-06 D:123 per-km auto fuel out. N. D-07 D:124 media pipeline (superseded by OA-9). N.
- D-08 D:125 "no selfie" flag and selfie-gap report R1. Y. D-09 D:126 selfie mode (superseded by OA-10). Y. D-10 D:127 non-biometric fallback = employer-confirmed manual presence check (FACE-09). Y. D-11 D:128 R1 goals per period; "the notification set is fixed". Y. D-12 D:129 AD-07 decided (streak-at-risk notices later). Y. D-13 D:130 retention; "the phones keep balances and open items ... as projections". N (I).
- D-14 D:131 / D-15 D:132 / D-16 D:133 privacy rows out. N. D-17 D:134 "no 'locate now'; the on-duty live view (MOV-035) is the only on-demand position" + find session. Y. D-18 D:135 place radius default 150 m, under 100 m refused. Y. D-19 D:136 attestation failure reading. N. D-20 D:137 league group size later. N. D-21 D:138 "present, not at place" = late until arrival. Y.
- D-22 D:139 pay run snapshots its rates. N. D-23 D:140 PRIVACY rows; "PRV-006 changed (withdrawal flags the employer ...)". Y. D-24 D:141 RWD-06 confirmed flag. N. D-25 D:142 conflicts settled in §7. N. D-26 D:143 ledger rows mapped. N.
- D-27 D:144 NIC/photos/licence/selfie added (PROF-001); "every image is taken with the app's own camera". Y. D-28 D:145 expired licence "not refused at setup; shown as expired and told to the employer 30 days before and on the day". Y. D-29 D:146 handshake: "the driver answers with two taps, 'received' or 'not received', no free text"; "'not received' is an urgent watchdog notice, not a flag". Y. D-30 D:147 driving defaults (speeding over limit by more than 10 km/h for 10 s; default max 100 km/h; flag margin 20 km/h; battery target 5 points per 8 h). Y (settings).
- D-31 D:148 loan interest none. Y. D-32 D:149 watchdog: "three tiers (urgent, daily, record), 30-minute grouping, a default urgent list the employer can change". Y. D-33 D:150 find sampling at most 15 minutes; "the driver's phone shows a notification for its whole length". Y. D-34 D:151 traffic relevance: 2 km, expiry 3 h, duplicates within 300 m / 30 min shown once; alert "names the owner's affected trip or pickup". Y. D-35 D:152 one-tap call/WhatsApp both directions. Y. D-36 D:153 driving metrics not a reward input. Y.
- D-37 D:154 new sections. N. D-38 D:155 "final payment" both per-period net pay and end-of-employment settlement. Y. D-39 D:156 cash payout, no receipt. Y. D-40 D:157 off-duty car use not added. N/Y (open, O:42). D-41 D:158 receipt hash reuse refused. Y. D-42 D:159 period statement "Confirmed"/"Not confirmed", no free text; "Not confirmed" is daily-tier. Y. D-43 D:160 jam rule (40 % of usual speed, 3 cars, 15 min). N. D-44 D:161 last-sync alert after 24 h with a scheduled duty day, daily tier. Y. D-45 D:162 offline pay projections. N. D-46 D:163 find session details; parked fix = best-accuracy fix of last stop's first 3 minutes. Y. D-47 D:164 polygon verdict three states. Y (I). D-48 D:165 invite code "single use, valid 10 minutes, at least 8 characters, refused after 5 wrong tries per invite"; owner recovery by synced passkey or second device plus recovery codes. Y. D-49 D:166 driver emergency: "one tap with a kind (accident, breakdown, other), no text, the latest fix, urgent to every owner, not a flag" (WATCH-009). Y. D-50 D:167 "car moving outside duty" not added. N/Y.
- Proposals decided (D:173-193), those that touch screens: X3-2 D:186 "Driver 'seen' receipt on deduction notices ... with no driver input" accepted; WF-P1 D:188 operational `note` step rejected ("a driver free-text field conflicts with A8"); P3 D:185 one face check per shift by default; P-INT-2 D:183 show employer driver's integrity level (INT-04); P2 D:184 terms state the face check is evidence; AD-07 D:192 streak-at-risk notices later, "loss framing the fixed notification set (RWD-09) leaves out"; X3-1 D:177 driver pause rejected; P08-1 D:193 employer marks fuel stations as named places (FUEL-038). All R.

## B. Main jobs in the documents' own words

### Owner (employer)
- "The employer cannot see whether the driver came, where the car went, whether the daily routines were done, or whether fuel and mileage claims are true" — D:199 (R)
- Product statement: "the employer monitors the driver by geofencing (comes / does not come), map tracking, SOP and daily-workflow tracking, and fuel-spend calculation with anti-spoofing so fuel and mileage cannot be lied about" — D:33 (R)
- "Every flag goes to the employer, who alone may confirm a pay deduction" — D:201 (R)
- "The pay book is a double-entry ledger shared by both phones: hours become a pay run, advances and expenses are booked, and payouts made through the employer's own bank or wallet are recorded" — D:201 (R)
- Owner first: "every feature is built from what the owner wants from the driver" — D:203; PR-13 P:30 (R)
- "The driver joins a household with photos, the NIC, the driving licence and a selfie, which the owner sees and accepts (PROF)" — D:203 (R)
- "Every payout the employer makes by bank, wallet or cash is recorded with its receipt" — D:203 (R)
- "The owner sees how the car is driven: speeding against the limit, harsh acceleration, braking and cornering, and speed variation, per trip and per week (DRIVE)" — D:203 (R)
- "A watchdog watches on the owner's behalf and tells the owner at once only what matters, the rest in a daily digest (WATCH)" — D:203 (R)
- "Traffic news that affects the car's trips reaches the owner, phrased as its effect on the owner's pickup (TRAF)" — D:203 (R)
- "After a drop-off the owner is guided to where the driver waits (FIND), and can call or WhatsApp the driver with one tap (PROF-004)" — D:203 (R)
- Owner sets: employer's deduction floor (D:119), loan plans (D:79), default urgent list (D:149), speed maximum (D:147), places and radius (D:135), face-check mode per driver (D:680), shifts/duty rules/checklists (D:681) (R)
- Owner's own quoted words: "Have to stay obsessed with what an owner wants from driver, gari uska asset hai" (the car is his asset); "features should be very simple specific and unavailable convenience" — P:10 (R)

### Driver
- "The driver taps duty on; while on duty the phone records location ... presence at the employer's named places, trips and waiting, the daily checklists (SOPs) and errands, fuel fills and odometer photos, and optional face checks" — D:201 (R)
- Driver's problem: "the driver has no clear record of hours, pay, advances and deductions, and no reason to want the app" — D:199 (R)
- "Drivers see what they earned each day, progress against their own past weeks, accepted goals and streaks, and rewards the employer funds" — D:201 (R)
- "the driver then receives all the evidence and a plain explanation" — D:201 (R)
- Handshake: "the driver confirms with one tap that the money arrived" — D:203 (R)
- Emergency: "on duty, one tap with a kind (accident, breakdown, other)" — D:166 (R)
- "Nothing blocks the driver in the field; nothing is decided by the app." — D:201 (R)
- Product statement: "drivers get incentives funded by the employer ... and competition so they want to use it" — D:33 (R)

## C. Device and context facts that bind a UI
- Platforms: driver Android only (D:40); owner Android and iPhone (D:40); one Android app, role picked at sign-up; iPhone app separate (D:99). R
- Driver's own phone only (D:41); "Drivers' own phones"; reference "low-cost phones" (O:32 P37-3: "some low-cost phones lack a gyroscope"); budget phones (O:69 R-1); OEMs Xiaomi, Oppo, Vivo, Tecno, Samsung kill the foreground service (O:70 R-2); "Low-RAM (Go) phones kill processes" (O:74 R-6). R
- Languages: "English is the primary language"; Urdu available (D:39); "English first, Urdu available. Every driver-facing notice, explanation and evidence bundle exists in both." PR-12 P:29; RL-06 deduction explanation "in English and Urdu" P:41; "offline place index in English and Urdu" D:676; "evidence bundles in English and Urdu" D:679. R
- Script: Urdu named; right-to-left or script handling is not stated. (Not stated: see F.)
- Literacy: no statement. Indirect: driver answers are taps with no free text (D:146, D:159; RL-07 P:42: "no free-text or voice field on any step, errand, flag or deduction"); "no ... voice input" D:699. I (the free-text ban is for A8, not stated as a literacy reason).
- Connectivity/offline: "Data lives on the phones" (D:45); "phones keep balances and open items ... so pay is computed offline" (D:162); "Late sync: offline phones land data days late" (O:79); "offline phones are normal" (O:249); "a driver phone that is long offline fills up" (O:24); "a fetch fails while that phone is off or offline" (O:25); "evidence packages verifiable offline" (D:678); "offline place index", "offline maps" (D:676, D:106); geofence "missed alerts with Wi-Fi off or no data link" (O:71); window instances "7-day horizon of materialised instances is enough offline cover" assumption (O:207). R
- Notifications: persistent notification whenever capture runs (RL-03 P:38); find session shows driver notification whole length (D:150); owner urgent items "within 2 minutes" (D:688, WATCH-006); "an iPhone cannot be woken reliably without Apple's push service" and A7 prefers skipping Google push (O:36 P37-7); "local notification delivery when the app is killed" unmeasured (O:281); fixed notification set for the driver (D:128); no notification shames or names another driver (RL-22 P:57); owner tiers urgent/daily/record, 30-minute grouping (D:149); "Instances and windows must fire on time on drivers' Android phones without Google push when backgrounded (Doze, OEM killers)" (O:212). R
- Who the users are: ordinary households in Pakistan employing a private driver; "one driver per household in R1" assumed (O:202 D-A1); "one driver per phone" assumed (O:65 AS-3); "the employer's phone is the authority for templates, schedules and approvals" assumed (O:203). Pakistan time, no DST (O:206). Driver under 18 cannot be enrolled (RL-25 P:60). R
- Owner device facts: find-my-driver needs the employer phone's "location and compass on Android and iPhone": permission prompts, compass calibration, background limits (O:35 P37-6). R
- Trust owner and driver: "Disputes happen outside the app" (D:46); driver gets all evidence (PR-2 P:19); "fully transparent ... everyone consents" (UR-9 D:69); "Receipts are supplied by the employer and are not checked with the bank ... a forged or wrong receipt is caught only by the driver's 'not received' answer; drivers may not answer at all" (O:38 P37-9); "The employer may confirm a deduction on a flag caused by its own scheduling" (O:21 LR-4); "false positives leading to pay deductions harm drivers" (O:114 R-8); "punitive or impossible goals" by employers (O:283 OR-10); selfie/ID shown to employer (D:108); "Cultural: Pakistan-specific attitudes to ranking, rewards and employer-driver relations not studied" (O:286 OR-13). R
- Money: bank, wallet or cash; IBAN or Raast ID (D:105, D:685); no gateway (D:705). R
- Legal/store context: monitoring app declared on Google Play (D:50); legal risks open (O:19-21). R
- Battery/data are design constraints: "5 percentage points per 8-hour duty day" (D:147); X2 (D:52). R

## D. UI rulings and constraints already made
### Principles (P:18-30)
- PR-1 P:18 "Evidence, not verdicts ... never decides guilt, never deducts pay, never changes a score or a status by itself."
- PR-2 P:19 "The driver is told everything ... a full, plain explanation in their language."
- PR-3 P:20 "The driver knows what is recorded and agrees before the first duty."
- PR-5 P:22 no third-party cloud APIs (no Google Maps tiles etc.).
- PR-6 P:23 "Never block the driver in the field. A failed check becomes a flag or a warning; the driver's action completes."
- PR-7 P:24 "Append-only records ... a correction is a new signed event with its author and reason."
- PR-10 P:27 "Efficient, fast, smooth, cheap to run."
- PR-11 P:28 "Machinery only in this phase. Screens are named as consumers of the machinery, never designed."
- PR-12 P:29 "English first, Urdu available. Every driver-facing notice, explanation and evidence bundle exists in both."
- PR-13 P:30 "Owner first ... simple, specific ... the owner is told what matters and not flooded."
All R.
### Red lines that govern what a screen shows, says or lets a person do (P:36-62)
- RL-01 P:36 no location fix outside duty except the find session; "no 'locate now' function".
- RL-02 P:37 "No pause control or API exists."
- RL-03 P:38 "a persistent notification shows it; the app has no hidden mode and never hides its icon."
- RL-04 P:39 / RL-05 P:40 no deduction without the employer's explicit confirmation of that one flag; every flag reaches the employer with evidence and the confirm-deduction option.
- RL-06 P:41 driver receives full evidence and generated plain explanation, in English and Urdu.
- RL-07 P:42 "No driver-side field of type free text or voice exists on those objects."
- RL-08 P:43 no field check blocks the driver; each yields a flag or warning.
- RL-09 P:44 root/hook/emulator heuristics are soft signals only.
- RL-10 P:45 "never edited or deleted ... a correction is a new signed event or a reversal with a reason; no writable balance."
- RL-11 P:46 forgotten duty end is never auto-closed; computed to planned end and flagged.
- RL-12 P:47 cited evidence cannot be deleted by either party.
- RL-13 P:48 "Nothing becomes unreadable with age"; 90 days on phone then archive.
- RL-14 P:49 no read crosses households.
- RL-17 P:52 face template stays on driver's phone; selfies/documents on our server.
- RL-18 P:53 "Face-check consent is separate and recorded; withdrawal is as easy as granting ... moves the driver to employer-confirmed manual check-in at no cost or penalty."
- RL-19 P:54 / RL-20 P:55 product holds no money; payout entry carries method and, for bank or wallet, reference and receipt.
- RL-21 P:56 a flag is never a debit of money already paid.
- RL-22 P:57 "No notification shames or names another driver."
- RL-23 P:58 live position only via relay, on duty or find session.
- RL-24 P:59 replayed "given" consent never re-grants.
- RL-25 P:60 under-18 driver cannot be enrolled.
- RL-26 P:61 "Pay, board and evidence package show identical flags for the same input."
- RL-27 P:62 only the other party's own signed tap answers a payment record; "Not received" and silence never post; employer's explicit post "shows the missing answer ('not received' or 'no answer after N days') on both phones."
- RL-15, RL-16, RL-09 (P:50-51, 44) are network/dependency rules, no screen content. All R.
- Removed (never reintroduce) P:68-81: no microphone/screen/messages/contacts access limits rule removed but "R1 requests none" P:70; "per-driver consent switch for face evidence photos" removed P:81; "FUEL statistical-flag 'no prompt before about 5 intervals'" replaced: flag "labelled 'baseline provisional'" P:80. R
### Non-goals that remove a UI (D:695-715)
- "No UI or UX design (X1); screens are named only. The 'three things per page' rule stays parked." D:695
- No driver explanation, reply, note or voice input (D:699). No automatic deduction/status change (D:700). No in-app calling or chat (D:706). No in-app turn-by-turn navigation (D:707). No SMS sign-in (D:708). No driver network (D:709). No learned or cloud-AI watchdog (D:710). No NADRA or licensing-authority check; "the employer sees the documents and decides" (D:711). No tracking of the car off duty (D:712). No league (D:698). No payment gateway; no QR confirmation between offline phones (D:705). No on-device OCR of pumps or receipts; app does not read receipts (D:704). No microphone, screen, messages, contacts access (D:703). No location pause on duty (D:702). R
### EMS "three things per page"
- OR:34 binding decision 8: "The EMS 'three things per page' UI rule is parked until UI work starts." CLAUDE.md "The user's rules" same. D:195/P:85: "It binds no design in this set." OR:85 design route "none until UI work starts"; OR:266 design skills "assigned by case in the brief ... Parked with UI work". R
### Conflicts settled in §7 that affect a person (D:1120-1148; row n is on line 1119+n)
- 1 (D:1120) confirm prompt on every flag: every flag reaches the employer with the confirm option.
- 5 (D:1124) selfies kept; face-check photos the one deletion.
- 6 (D:1125) fallback is FACE-09 manual presence check.
- 11 (D:1130) / 13 (D:1132) / 19 (D:1138) live view on duty only; find session the one off-duty position, driver notified throughout.
- 14 (D:1133) high-rate sampling only while a find is open, at most 15 minutes.
- 17 (D:1136) "not received" is a watchdog notice, not a flag.
- 18 (D:1137) cash payout has no receipt.
- 22 (D:1141) receipt from gallery or share sheet allowed for payments; camera-only stays for fuel and onboarding images.
- 23 (D:1142) payment pending until "Received"; employer may post past the window, missing answer stays visible.
- 24 (D:1143) acknowledgement window 72 hours, employer setting.
- 25 (D:1144) no SMS; owner passkey; driver invite code or QR.
- 29 (D:1148) 1 s sampling while moving; stored trail ~5 s.
- 21 (D:1140) watchdog default urgent list; driver emergency added; "a flag needing confirmation stays daily unless its kind is listed; the employer can move any kind to urgent."
All R.
### Questions still open in §8 and related
- D:1154-1159 "No question is open"; two questions answered (UR-14/UR-18; UR-15); remaining items "are risks in OPEN-RISKS §1 (P37-13, P37-16)". R
- UI-adjacent open risks: P37-5 (O:34) guidance may point wrong in covered parking; fallback "(low-accuracy notice, last place, one-tap call)"; P37-6 (O:35) compass/permission prompts; P37-7 (O:36) urgent push timing and iPhone wake; P37-8 (O:37) watchdog may "flood the owner or hide something that matters"; P37-9 (O:38) drivers may not answer handshake; P37-13 (O:42) owner cannot see car driven off duty, "open ... the user's word"; P37-15 (O:44) a driver not accepted cannot start duty, "a household that skips acceptance has no tracking"; P37-16 (O:45) stakeholder may expect "AI" watchdog; P37-18 (O:47) off-duty find may start late or not at all; P37-12 (O:41) wrong speed limit could lead to an unfair deduction; AD-08 (O:266) whether one acceptance tap per goal is "an extra tap to earn a reward"; D-A7 (O:208) whether A8 excludes free-text answers on checklist steps; P12-WF-L1 (O:386) every flag gets a confirm-deduction prompt including flags about the employer's own demands, "internally inconsistent"; CF-1 (O:28) "present, not at place". R
- Pay revisions on late data: "a pay run touched by late data must be flagged" (O:249 PAY-LATE). R

## E. Features named in §2 / §4 (individual requirement ids are in §3, outside the read range; the rows below are the feature as the text names it)
| Name | Side | Citation | What the person does or sees | Who acts, trigger | How often | Release | R/I |
|---|---|---|---|---|---|---|---|
| Duty on/off | driver | D:201, D:675 | taps duty on; capture runs; persistent notification | driver tap only | each duty; "no pause" | R1 | R |
| Daily checklists (SOPs) | driver sets done; owner sets | D:201, D:681 | checklists "bound to pause points or schedules" | driver; owner defines | per schedule, not stated | R1 | R |
| Errands | both | D:201, D:681 | errand recorded | driver; owner defines | not stated | R1 | R |
| Fuel fill event | driver | D:201, D:679 | in-app photo, odometer reading | driver at each fill | "at shift start, end and each fill" D:679 | R1 | R |
| Odometer photo | driver | D:201, D:679 | photo of odometer | driver | shift start, end, each fill | R1 | R |
| Face check | driver; owner sets mode | D:201, D:680, D:185 | selfie, liveness, on-device match; employer-set mode | driver; employer-set | "One check per shift by default, random re-checks off" D:185 | R1 | R |
| Selfie stored/shown | owner sees | D:680, D:108 | employer sees selfies on server | on capture | not stated | R1 | R |
| Evidence photos of flagged check | owner | D:680 | photos where enabled | on flagged check | deleted 30 days after flag closes | R1 | R |
| Flag with evidence + confirm option | owner | D:201, D:681 | sees flag, evidence, confirm-deduction option | system raises; owner acts | per event | R1 | R |
| Driver's evidence and plain explanation | driver | D:201, P:41 | receives evidence and explanation, in English and Urdu | after owner confirms | per confirmed deduction | R1 | R |
| Deduction notice "seen" receipt | driver | D:186 | notice; "seen" recorded, no driver input | on notice | per notice | R1 | R |
| Daily digest | owner | D:203, D:681 | lower-tier items in a digest | system | daily | R1 | R |
| Watchdog urgent/daily/record | owner | D:149, D:688 | notifications ranked in three tiers, 30-minute grouping | system rules | urgent "within 2 minutes" D:688 | R1 | R |
| Last-sync view/alert | owner | D:100, D:161 | sees each driver phone's last sync; alert after 24 h with scheduled duty day | system | daily-tier | R1 | R |
| Driver emergency | driver -> owner | D:166 | one tap with a kind, no text | driver, on duty | on demand | R1 | R |
| Traffic alerts | owner (and driver) | D:84, D:689, D:151 | alert phrased as effect on pickup | system | expiry 3 h; duplicates shown once | R1 | R |
| Find my driver | owner (driver notified) | D:690, D:150, D:163 | live direction and distance (a range); close mode with call and WhatsApp | owner starts | at most 15 minutes | R1 | R |
| Parked-location save | driver phone, owner sees | D:103, D:163 | saved at last stop; optional level/pillar photo | automatic at trip's last stop | each trip | R1 | R |
| One-tap call/WhatsApp | both | D:86, D:152 | taps to open phone's call or WhatsApp | either party | not stated | R1 | R |
| Live view of position | owner | D:677, D:134 | on-duty live position via relay | owner | on duty only | R1 | R |
| Trips and trail view | owner | D:677 | trips, trail, distance and coverage | system | per trip | R1 | R |
| Navigation hand-off | driver | D:102, D:677 | opens phone's own maps app | driver | not stated | R1 | R |
| Named places (circle/polygon) | owner defines | D:676, D:135 | places, default radius 150 m (under 100 m refused) | owner | setup | R1 | R |
| Attendance present/late/no-show | owner | D:676 | per-day status | system | per day | R1 | R |
| Shifts with grace | owner | D:676 | shift windows | owner sets | not stated | R1 | R |
| Employer-confirmed manual presence check | owner, driver | D:127, P:53 | fallback to face check | employer | not stated | R1 | R |
| Evidence-gap report | owner | D:681 | report | system | not stated | R1 | R |
| Hours / Punjab preset | owner, driver | D:681 | hours without rounding | system | not stated | R1 | R |
| Pay book, pay run | both | D:201, D:682 | hours become pay run; revisions | system; owner posts | period (employer's choice, O:204) | R1 | R |
| Daily earnings | driver | D:201, D:683 | sees what earned each day | system | daily | R1 | R |
| Payout record with receipt | owner | D:78, D:685 | enters payout; attaches receipt (photo or PDF, gallery or share sheet D:1141) | owner | per payout | R1 | R |
| Payment handshake | driver | D:146, D:78 | taps "Received"/"Not received"; no free text; 72 hours window | driver | per payout | R1 | R |
| Pay instructions with copy buttons | owner/driver | D:685, D:105 | IBAN or Raast ID and reference code | not stated | not stated | R1 | R |
| One-tap period statement | both | D:159, D:685 | driver answers "Confirmed"/"Not confirmed" | driver | per period | R1 | R |
| Advances and loans book | both | D:79, D:685 | loan plan with instalments; net pay and final settlement | owner configures | monthly | R1 | R |
| Goals, streaks, rewards | driver | D:201, D:683 | progress against own past weeks; accepted goals; pending rewards with a flag window | driver accepts goal (AD-08, O:266) | weekly score; goals per period | R1 | R |
| Rules readable by driver | driver | D:683 | rewards rules | driver | not stated | R1 | R |
| Driving performance | owner | D:687, D:109 | per-trip and per-week metrics; weekly 0-100 score; severe events as flags | system | weekly/per trip | R1 | R |
| Driver profile setup | driver; owner accepts | D:203, D:686 | photos, NIC, licence, selfie; owner accepts | driver; owner | onboarding | R1 | R |
| Licence-expiry alert | owner | D:145, D:686 | told 30 days before and on the day | system | twice | R1 | R |
| Owner sign-up | owner | D:88 | passkey | owner | once | R1 | R |
| Driver join | driver, owner | D:88, D:165 | invite code (10 min, 8+ chars, 5 tries) or QR; in-person approval for new phone | owner shows; driver enters | on join / new phone | R1 | R |
| Role pick | both | D:99 | choose driver or owner at sign-up | user | once | R1 | R |
| Consent log, notices, exports, breach notices | both | D:684 | up-front consent; notices; exports | not stated | not stated | R1 | R |
| Contract record | driver/owner | D:684 | contract driver signs (P2, D:184) | not stated | once | R1 | R |
| Household archive | both | D:684, D:130 | older data fetched from server | on request | not stated | R1 | R |
| Evidence package verifiable offline | owner | D:678 | evidence bundles | not stated | not stated | R1 | R |
| Several vehicles per household | owner | D:679 | multiple cars | not stated | not stated | R1 | R |
| Employer marks fuel stations | owner | D:193 | named station places | owner | not stated | R1 | R |
| League | driver | D:44, D:698 | opt-in anonymous league | driver opts in | not stated | later | R |
| In-app calling/chat; QR payment confirm; gateway; SMS sign-in; driver network; learned watchdog; turn-by-turn | various | D:705-710 | not offered in R1 | n/a | n/a | later | R |

## F. Gaps (not filled)
- Screen/flow content: no text names screens, their order, entry points or navigation (X1, D:51; PR-11 P:28).
- Urdu: script direction, fonts, numerals, who translates, how language is chosen or switched, whether owner and driver can differ, mixed English/Urdu (Roman Urdu) not stated.
- Literacy, age, phone skill, education of owner and of driver: not stated; only "no free text".
- Phone class: "low-cost", "budget" named (O:32, O:69) but no screen size, RAM, OS version floor or reference model named in the read text; "reference phone" used (O:24) without a model.
- Connectivity: no stated mobile-data availability, cost or typical bandwidth for drivers; no offline UI states (what a person sees when a sync is pending or failed) beyond "last sync" for owner.
- Notifications: wording, sounds, channels, quiet hours, driver-side notification list beyond "fixed set" (D:128) and RL-22; what the owner's urgent list contains beyond WATCH-002 (not read); lock-screen content.
- Digest: delivery time, format, content of "daily digest" (D:203) not stated.
- What the driver sees of the owner's flags and of their own score/rankings beyond "rules readable".
- Who may be a delegate and what they see: "three roles" (D:684) not enumerated in the read text.
- Multiple owners or multiple drivers per household: assumed one driver per household (O:202), one owner authority (O:203), not decided.
- Trust: no text on how a driver feels about being tracked beyond consent; no stated onboarding explanation wording; cultural attitudes unstudied (O:286).
- Error and refusal wording: what a person is told when a receipt is refused (D:158), invite code fails (D:165), place radius under 100 m is refused (D:135), under-18 enrolment refused (P:60).
- Frequency of most actions: not stated (see E).
- Accessibility (type size, colour, screen reader) and iPhone-specific UI behaviour: not stated.
- Whether owner and driver apps share navigation shell or look (one Android app with role pick, D:99; iPhone app separate): visual or structural consistency not stated.
- O:30 and O:42 were long lines read by separate grep; D §3 requirement rows (acceptance criteria) were outside the brief, so individual ids named in §4 lists are not checked here.

DONE 2026-12-08 00:03 +0500
