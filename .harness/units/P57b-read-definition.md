# P57b read: DEFINITION.md extract (facts only; all cites are docs\product\DEFINITION.md:line)

Not read line by line: §6 EMS trace (lines 717-1115). Scale search covered the whole file.

## 1. Workflows (input kind: T text, P photo, V voice, M money, L location, tap)

Driver
- Sign-up: picks driver or owner in one Android app (:589 PROF-007); joins by typing an invite code or scanning QR the owner shows in person (:591 PROF-009).
- Join request: photo of driver, NIC number (13 digits, T) with front/back photos, licence number, expiry date (T) with front/back photos, selfie; all in-app camera, no gallery (:583 PROF-001). Payout details IBAN/Raast ID/wallet number on profile (T, :466 PAY-043).
- Duty on/off: tap; stores fix, accuracy, isMock, BSSID, time (L) (:215 MOV-001). Duty runs in a foreground service with persistent notification (:218-219). No pause (:68 UR-7).
- Trip: trail sampled by phone (L, 1 s moving, stored ~5 s) (:220); trip record holds start, stop, waypoints, purpose, passengers, waiting (:224 MOV-010); departure/home prompts by local notification (:230 MOV-016). Navigation handed to phone's maps app (:263).
- Parked fix saved automatically at last stop; optional one-tap photo of level/pillar sign (:641 FIND-006).
- Checklist/SOP instance: steps of type check, choice, number, photo, place, time (:395 WF-16); photo steps camera only, min count (:405); finish always allowed, gaps flagged (:402). Pause points: duty start, before trip, on arrival, park and lock, duty end (:398).
- Errand: requested, accepted, en_route, at_place, waiting, done/abandoned/cancelled; wait/abandon reason from a fixed list (:407 WF-28).
- Fuel event: litres, amount (M), fuel type, full flag, odometer photo, pump-display photo, receipt photo if issued; in-app camera only, hashed; location (L) (:308 FUEL-001, :309). Offline entry held pending (:336).
- Odometer photo reading at shift start, end, each fuel event; lower reading refused (:310 FUEL-003).
- Face check: employer-set mode; separate consent; on-device enrolment 3-5 captures; liveness random landmark actions; 1:1 match; 3 attempts/30 s, 5/window (:351-358); selfie per day in selfie mode (:351).
- Leave: driver requests, employer approves (:394 WF-15).
- Payment handshake: driver taps "Received" or "Not received", no free text (:456 PAY-033); period statement "Confirmed"/"Not confirmed" (:467 PAY-044); accepts goals (:477 RWD-03).
- Emergency: one tap with kind accident/breakdown/other, no text, latest fix (:620 WATCH-009).
- One-tap call and WhatsApp to owner (:586 PROF-004).
- Driver reads: daily earnings gross/net (:494 RWD-20), progress/streak (:478), rules (:493), own export JSON/CSV (:520).
- No driver free text or voice on steps, errands, flags (:408 WF-29; :699).

Owner / employer
- Sign-up: passkey, no SMS (:590 PROF-008); shows invite code/QR; approves new driver phone in person (:592 PROF-010); accepts/declines driver profile (:584).
- Places: create/edit circular or polygon places on a map (radius default 150 m, min 100 m), mark fuel stations (:231-232, :261, :345); shifts with weekday mask, grace (:241).
- Checklist templates, schedules, waivers with reason (:395, :399, :417); corrections as new event with reason (:383); approves hours per pay period (:393).
- Fuel: vehicles, tank capacity, photos (:311); odometer spot-check photo (:322); per-driver face-check mode (:351); confirm-to-deduct on a flag (:320, :435).
- Pay: types amount and date (M) and attaches receipt photo/PDF for bank/Raast/wallet; cash needs none (:455 PAY-032); pay run, deduction floor (M), advances, loans with instalments (M), plan changes, float, expense approval (:431-437, :458-460); final settlement (:462); sends period statement (:467); reward budget, goals (:481, :477).
- Reads: today/month/day/trip views (:256), per-trip/week driving metrics and 0-100 score (:601, :605), daily needs-attention digest (:413), watchdog tiers (:612), traffic alerts (:628), last sync per driver phone (:619), exports (:521), evidence bundles (:319).
- Find my driver: opens session (max 15 min), live direction/distance (L) (:636-638).
- Contact: one-tap call/WhatsApp (:586).
- Not present as workflows: maintenance reminders and documents (later, :333 FUEL-026); free-text note step (rejected, :188 WF-P1); in-app chat (later, :587).

## 2. Features already described as AI/OCR/face/voice/language/auto/reminders
- Face: on-device BlazeFace + Face Landmarker on LiteRT CPU, MobileFaceNet-class embedding <=5 MB, FMR<=1:10,000, FRR<=5%, model bundle <=15 MB, <1 s target; passive PAD model plus random action liveness; no ML Kit/GPU delegate (:354-356, :364). Calibration on launch crew (:365).
- OCR of pump/receipt/odometer: FUEL-020 later (:327); receipt reading PAY-045 later (:468); "no receipt reading in R1" (:455); §5 :704.
- Voice: none; "no driver ... voice input" (:408, :699); no microphone access (:512, :703).
- Translation/language: English primary, Urdu available (:39, :507); Urdu evidence bundles (:319); offline place index with English and Urdu names, prefix search (:262); generated plain explanation in English or Urdu (:412); notice text English with Urdu (:507). Romanized Urdu: no match in file.
- Learned/cloud AI: none in R1; watchdog deterministic rules plus driver baselines (:149 D-32, :616 WATCH-005); learned ranking later (:618 WATCH-007; :710).
- Statistics: modified z-score, CUSUM, median/MAD baselines (:314, :317).
- Map matching HMM/Viterbi on phone (:326); driving events from motion sensors (:599).
- Auto-detection: stops, trip state, geofence verdicts (:222-223, :234); mock-location detection (:302); duplicate receipt hash refusal (:158 D-41).
- Reminders/notifications: shift-start local notification (:255), licence expiry 30 days and on day (:585), pending-acknowledgement reminder daily (:457), expected-item daily check (:465), watchdog urgent/daily/record (:612), traffic alerts (:626-629).

## 3. Rulings (§1.2, :59-89; related OA :99-110)
- UR-1 phone location services allowed, no Google Maps cloud APIs.
- UR-2 R1 records outside-rail payouts only; no custody.
- UR-3 employer sets deduction floor.
- UR-4 face-check evidence photos deleted 30 days after flag closes.
- UR-5 failed face check goes to employer as flag.
- UR-6 league later, room kept.
- UR-7 no location pause on duty.
- UR-8 long-term records on own cheap-storage server.
- UR-9 no privacy limits, full transparency; only UR-4 deletion.
- UR-10 every flag to employer; no automatic deduction.
- UR-14/UR-18 no payment gateway; receipts, handshake, cash acknowledged.
- UR-15 server may fetch Google revoked-keys list daily.
- UR-19 advances/loans ledger, instalments, automatic final pay.
- UR-20 onboarding photos, NIC, licence, selfie.
- UR-21 owner first.
- UR-22 driving performance metrics.
- UR-23 owner watchdog notifications.
- UR-24 traffic alerts from public sources, no Google Maps.
- UR-25 find my driver.
- UR-26 one-tap call/WhatsApp only.
- UR-27 driver network later.
- UR-28 passkey/in-person invite, no SMS in R1.
- OA-1 one Android app, role picked at sign-up.
- OA-4 navigation handed to maps app.
- OA-9 90 days on phones, then server; photos upload to own storage; phones keep projections for offline pay (D-45 :162).
- OA-10 selfies/documents stored on server, employer sees them.
- OA-11 GPS 1 s moving; weekly driving score.
- OA-12 one key per device; no Play Integrity.
- Product-level: A1 Pakistan, English primary and Urdu (:39); A2 driver Android, employer Android and iPhone (:40); A3 driver's own phone only (:41); A4 no car device (:42); A7 data on phones, no big servers, low cost, no third-party cloud APIs (:45); A8 no driver explanation (:46); A9 selfies and face recognition in scope (:47); A11 core in Rust (:49); A12 Google Play (:50); X2 efficiency/low operating cost (:52).
- §5 non-goals: no third-party cloud API incl. cloud face (:701); no microphone/contacts (:703); no OCR (:704); no learned/cloud-AI watchdog (:710); no model on the small server (D-32, :149).

## 4. Scale figures
- 10,000 to 30,000 users (A7, :45). No other households, drivers-per-household or trips-per-day figure found (grep: households, per household, drivers per, trips per day).
- Related numbers: several vehicles per household (:333); several owners per household ("every owner", :620); location trail 1 s/5 s sampling (:220); 8-hour duty day battery target 5 points (:147, :603); shift cap default 14 h (:217); urgent push within 2 min (:617); jam rule 3 cars in 15 min (:160).

DONE
