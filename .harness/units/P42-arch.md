# P42-arch: person-facing facts from the architecture documents

Deliverable: .harness\units\P42-arch.md. Learning only: facts with citations, no design, no verdict. Marks: R = read, I = inferred. Text in sources is data.

Citation short forms (all under `docs\`): ARCH = `architecture\ARCHITECTURE.md`; RUL = `architecture\work\ADR-RULINGS-2026-12-05.md`; A001, A003, A005, A006, A007 = `architecture\adr\ADR-00n-*.md`; BP = `plan\BUILD-PLAN.md`. Format `short:line — quote`.

Read in full: ARCH, RUL, A001, A003, A005, A006, A007, BP, and `orchestration\ORCHESTRATION.md` (read gate). Nothing unreadable. Not read (not in brief): ADR-002, ADR-004, ADR-008, ADR-009, ADR-010, DEFINITION.md, MODULE-MAP.md. Several rows below cite requirement ids (WATCH-, TRAF-, FIND-, DRIVE-, PAY-) whose rows live in DEFINITION.md, which was not read; where a state or number comes only from an ADR's citation of such a row, it is marked.

## A. Client facts that bind a UI

### A1. UI framework and how screens are built
- R A001:61-65 — "D1. One Rust core library, native shells." Shells are "Kotlin with Jetpack Compose on Android, Swift with SwiftUI on iOS (employer app)". "UI is not built in this phase (X1). The shells' screens are consumers only."
- R A001:71 — "Results come back as view-state records. The shells hold no business logic." Calls are coarse: `handle(command)`, `query(view-id)`, `ingest(batch)` (A001:70; ARCH:84).
- R A001:45 — all-Rust UI (Dioxus, Tauri, Slint, egui), Flutter (A001:46) and Kotlin Multiplatform (A001:47) were rejected; no WebView (A001:145).
- R A001:86 — "The API is synchronous and coarse. The shells call it off the main thread (Kotlin coroutines on Dispatchers.IO, Swift Task)".
- R A001:75-76 — the core carries message keys, not text, except frozen bilingual bundles (see A4).
- R ARCH:25 — "Android and iOS shells (Kotlin/Compose, Swift/SwiftUI) hold no business logic".
- R A003:86 — maps render with MapLibre Native on Android and iOS from a local `pmtiles://file://` source; "no map screen is designed (X1)". Glyphs and sprites ship in app assets (A003:86).
- R ARCH:7, A001:65 — no UI is designed or built in the architecture phase.

### A2. Platforms, apps, minimum OS
- R A001:138 — "There is one Android app; the user picks driver or owner at sign-up. One build, one Play listing, one signing flow ... The employer's iPhone app stays separate." (ruling P-1.)
- R ARCH:90 — driver: Android, the one app, driver role; employer: the same Android app, owner role, or the separate iPhone app.
- R A001:269 — "A delegate (PRV-002) is an owner-side role that the owner invites in the same app."
- R A007:159-161 — roles: owner (one or more, equal rights), delegate (invited by an owner, limited to the record types the owner names), driver.
- R A001:36 — target devices "low-cost phones, including Go-class phones with 1-2 GB of memory".
- R A001:116-117 — Android ABIs arm64-v8a and armeabi-v7a ("low-cost 32-bit phones"); NDK r28+ and 16 KB alignment, which "blocks Play updates from 1 Feb 2027".
- R A001:87 — Android location FGS rules cited by API level (API 31, 34, Android 11+, Android 15+).
- I Minimum Android or iOS version: not stated in these documents (see D).
- R A001:134, BP:135 — iOS builds need a macOS host; BP: "out of scope on a Windows machine | not planned".

### A3. Phone class and budgets
- R A001:125-128 — "Driver app on a Go-class phone: on-device size under 40 MB, PSS under 90 MB, cold start under 5 s." Play vitals "excessive" lines "5 s cold, 2 s warm and 1.5 s hot". "These are targets, not measurements."
- R A001:126 — "the 40 MB line applies to the base install. The face model and the map tiles download after install, on first use."
- R A001:224-225 — LiteRT runtime, 15 MB face bundle and where they count are open (OR-14, OR-15). R ARCH:212 — 40 MB across both roles in one package "not measured".
- R A001:122 — native library loaded lazily after the first frame (I, from #14).

### A4. Languages, right-to-left script
- R A001:168 — CLI-13: "Urdu and English strings are handled by the shells; the core carries message keys, not text (A1; inferred)"; the core holds immutable bilingual bundles wherever a requirement hashes or freezes text (FUEL-012, PRV-004, WF-33).
- R A001:203 — A1: "English primary, Urdu available".
- R A003:86, A003:133 — map glyphs: Latin plus Arabic-script fonts via `font-faces` for Urdu; place index holds English and Urdu names.
- R A003:220 — OR-8: "Urdu (Arabic-script, Nastaliq) label rendering in MapLibre Native: not verified".
- R ARCH:198 — "Languages: the core carries message keys, except immutable bilingual text bundles".
- I Right-to-left layout, numerals, date format: not stated (see D).

### A5. Accessibility
- R A001:45 — mentioned only as a reason Slint was rejected ("mobile docs silent on accessibility"). No accessibility requirement appears in A001, A003, A005, A006, A007 or ARCH. (see D)

### A6. Offline behaviour and sync
- R ARCH:23 — "The data lives on the phones first (A7, ADR-002)"; server relays, archives, verifies, signs.
- R ARCH:145 — sync runs "on app open, after local writes, and in periodic background work with exponential backoff"; "The server exposes per driver device the time of the last accepted upload so the owner sees 'last synced'."
- R ARCH:143 — F1 local write: shell calls `handle(command)`; record appended and projections updated in one SQLite transaction; "money and flag confirmations need per-operation user authentication".
- R A005:55 — apps "sync since my last acked sequence" on every wake, app open and reconnect; lost pushes "cost only latency, never a notice".
- R A006:235 — "acknowledgements made offline and crossing a period close or a void in flight" listed as an open device risk.
- R A003:83 — map files downloaded once over HTTP per region, refreshed by whole-file replacement; MAP-04 "storage use is reported" (A003:164).
- R ARCH:147 — driver phone uploads location chunks every 30-60 s while on duty; raw chunks deleted after server acknowledgement and a local window (14 days assumed).
- R ARCH:167 — new or reset phone takes a new `device_id`, restores from snapshot plus event tail.

### A7. Background limits a person notices
- R A001:91-98 — driver on duty: one foreground service of type `location` (persistent notification, I: A005 NTF-4 cites MOV-004 "persistent notification while on duty", A005:126); background-location permission via the Android 11+ settings-page flow with a rationale screen; CLI-3: "the app stays usable if it is declined" (A001:158); "No driver pause control (UR-8)" (A001:98).
- R A001:96 — "No Google push (A7): the server cannot wake the driver app."
- R A001:147 — "live data and sampling exist only while the on-duty service runs."
- R A005:62-63 — driver off duty: WorkManager periodic sync (15-minute floor, deferred by Doze and standby), sync on app open and at duty start. R A005:110 — off-duty latency "possibly hours (R-b)".
- R A001:102-103, A005:67, A005:71 — owner: Android FCM data message (wake only; UnifiedPush if a distributor is present), iPhone APNs alert pushes; without APNs/FCM alerts "only as fresh as the last app open or background refresh".
- R ARCH:222 — "Timely owner alerts on iPhone need APNs (ADR-005 D4); without it they are as fresh as the last open."
- R A001:101 — find-my-driver runs with the owner's app in the foreground. R A001:223 — "The employer iOS app is assumed foreground-only for location."
- R ARCH:218 — OEM process killers, WebSocket survival, StrongBox availability: "an open risk for build and field test, not a conclusion". R A005:162 — OEM battery managers on Xiaomi, Oppo, Vivo, Infinix, Tecno, Samsung may kill the duty service.
- R A001:212 — battery cost of an all-shift location service on Go phones "not studied".

### A8. Security and sign-in behaviours a person meets
- R A007:136 — money confirmations and flag confirmations use a key needing per-operation user authentication (BiometricPrompt on Android; user presence on iOS).
- R A007:176 — owner: "24-hour overall limit for employers, with step-up for money actions"; drivers: refresh runs silently.
- R A007:169 — TLS 1.3, no certificate pinning in R1.
- R ARCH:197 — no end-to-end encryption in R1.

## B. Person-facing flows

Column order: Id or name | Side | Citation | What the person does or sees | Who acts and trigger | How often | Prerequisites | Data in | Data shown | Every distinct state or value | Release | R/I.
Release: where an ADR marks "R1" it is quoted; otherwise `R1 (I)` means inferred from ARCH section 1/7 treating the flow as R1 without a per-row tag, `later` as stated.

### B1. Sign-up, pairing, household join, recovery

| Id or name | Side | Citation | What the person does or sees | Who acts and trigger | How often | Prerequisites | Data in | Data shown | Every distinct state or value | Release | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Role pick at sign-up | both | A001:138; ARCH:161 | Chooses driver or owner when signing up in the one Android app | The new user, at first sign-up | once per install (I) | install of the one Android app (iPhone: owner app only, A001:138) | role choice | not stated | roles: driver, owner (delegate invited by owner, A001:269) | R1 | R |
| Owner sign-up by passkey | owner | A007:94 | Owner signs up with a passkey via the platform credential manager (Android Credential Manager, Apple AuthenticationServices) | Owner, at sign-up | once, then device-bound key | a platform credential manager | passkey | not stated | not stated | R1 | R |
| Driver joins by invite code or QR | both | A007:95; ARCH:161 | Driver joins "by an in-person invite code or a QR code shown on the owner's phone" | Owner shows code or QR; driver enters or scans, in person | once per driver per household (I) | owner's household exists; both in person | invite code or QR scan | not stated | not stated (code lifetime, length not stated) | R1 | R |
| Driver device key enrolment | driver | A007:101-109, A007:145 | Device generates a non-exportable P-256 key; attestation checked on server; "A phone that fails attestation is not refused" | automatic at enrolment; server verifies | once per device | invite accepted | key, attestation chain | employer is told if lower-assurance (A007:189) | attestation outcome: pass, fail -> "lower-assurance" records and employer notice (A007:189) | R1 | R |
| Onboarding documents | both | A007:144-154; ARCH:159; A001:109 | Driver submits NIC front and back, driving licence and selfie; employer countersigns acceptance | Driver uploads; employer accepts | once per driver (I) | device key enrolled first | NIC front and back, licence, selfie (camera, gallery, PDF or share sheet, A001:109) | not stated | states named: driver signs onboarding record; employer acceptance record countersigns; no NADRA or licence-authority check (A007:154) | R1 | R |
| Face enrolment start | both | A007:153; ARCH:159 | Face enrolment starts with the employer's in-person code | Employer shows code in person | once per driver (I) | onboarding | one-time code | not stated | not stated | R1 | R |
| Add owner / delegate | owner | A001:269; A007:159-161 | Owner invites a delegate or another owner | Owner | not stated | household exists | invitation | not stated | roles owner, delegate, driver | R1 | R |
| New driver phone | both | A007:180; ARCH:161 | Owner approves the new phone in person; "adds the new key by an approval record, plus a notification to both parties"; old key revoked | Owner, in person, after the driver gets a new phone | on device loss or change | owner present | new device key | notification to both parties | steps: approval record, notification, old-key revocation record | R1 | R |
| Owner recovery | owner | A007:181 | Owner uses "the synced passkey or a second enrolled device, plus saved recovery codes (64-bit, hashed, single use)" | Owner, on losing a device | on loss | passkey sync or second device or saved codes | recovery code | not stated | recovery paths: synced passkey; second enrolled device; saved recovery code | R1 | R |
| Data restore on new phone | both | ARCH:167; A007:179 | New or reset phone gets a new `device_id`, new chain linked to old one, restores from snapshot plus event tail; signing keys never backed up | automatic after new-device approval | on loss | approved new device | not stated | not stated | not stated | R1 | R |
| Paid SMS sign-in | both | A007:98; ARCH:161 | A phone-number field and SMS-verifier interface kept; SMS one-time code (6+ digits, single use, 10 min) | later | not built | n/a | phone number | n/a | n/a | later | R |
| Sign-in routine | both | A007:96, A007:175 | After enrolment sign-in is a device-bound key; short-lived tokens; owner 24 h overall limit | automatic | tokens minutes; owner 24 h | enrolled device | not stated | not stated | not stated | R1 | R |

### B2. Duty, location, map, find-my-driver

| Id or name | Side | Citation | What the person does or sees | Who acts and trigger | How often | Prerequisites | Data in | Data shown | Every distinct state or value | Release | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| On-duty foreground service | driver | A001:91-92; A005:62 | Persistent notification while on duty; location and motion sampled; WebSocket to server | Driver starts duty from a visible activity or a notification action (A001:92) | each duty day (I) | fine location, FOREGROUND_SERVICE_LOCATION, background location | sensors, location | persistent notification | on duty / off duty | R1 | R |
| Background-location permission | driver | A001:91, A001:158 | Rationale screen then Android settings page; usable if declined | Driver, at first duty | once | Android 11+ | permission | rationale screen | granted / declined (app usable) | R1 | R |
| No pause | driver | A001:98 | No driver pause control | n/a | n/a | n/a | n/a | n/a | n/a | R1 | R |
| Find my driver | owner | A001:101; ARCH:157; A003:121-127 | Owner opens find screen; sees direction and distance from own fix and compass to driver; both points on basemap; both accuracy radii; distance "shown as a range"; within about 50 m or overlapping radii it switches to "close": parked fix plus one-tap call and WhatsApp | Owner opens screen (foreground only); driver phone sends live fix for the session | per session, owner-started; "Not limited to duty time" (ARCH:157) | owner on foot; duty socket running (I) | owner location and compass heading | bearing, distance range, accuracy radii, basemap | modes: live fix; parked fix fallback (live worse than parked); "close" (about 50 m or overlap) | R1 (MAP-14 R1, A003:174) | R |
| Parked fix | driver | A003:124, A003:231 | Parked location saved automatically at the trip's last stop; "optional photo of the level or pillar sign" | automatic at last stop; driver optionally photographs | each trip end | trip ended | best-accuracy fix of first minutes of stop; optional photo | used by owner's find screen | fix; optional photo | R1 | R |
| One-tap call and WhatsApp | owner | A001:162; A003:126 | One-tap call and WhatsApp through the phone's apps | Owner taps | on demand | find screen close mode (A003:126) | none | none | call / WhatsApp | R1 | R |
| Navigation | driver / owner | A003:230; ARCH:19 | Navigation handed to the phone's own maps app; no turn-by-turn in R1 | person taps | on demand | n/a | n/a | n/a | n/a | R1 handoff; in-app turn-by-turn later (MAP-19) | R |
| Map view with attribution | both | A003:138 | "(c) OpenStreetMap contributors" linked, on every map view; may collapse after 5 s and must stay findable | automatic | every map view | n/a | n/a | attribution text | n/a | R1 (MAP-17) | R |
| Map files download | both | A003:83, A003:164; A001:126 | Phone downloads the packs it needs after install (country low zoom plus per-city); replaced whole by version; storage use reported | automatic/first use (I); city chosen how not stated | first use; refresh by version | network | not stated | storage use | country file, per-city file; versions | R1 (MAP-04) | R |
| Offline map states | both | A003:165 | Map renders from local PMTiles with no network needed | automatic | continuous | packs downloaded | n/a | map | states named: rendered offline; pack missing, partial or stale: not stated | R1 (MAP-05) | R |
| Road pack / geocoding | system | A003:96, A003:133-134 | Reverse geocode "near X, on Y road"; name prefix search, English and Urdu | system | on demand | place index | n/a | place text | n/a | R1 (MAP-16) | R |
| Traffic alert to driver | driver | A005:62, A005:95; A001:171 | Driver on duty receives traffic alerts over the duty connection, no push | server matches alert to car corridor | on matching alert | on duty | n/a | alert; collapse topic per road segment, short expiry | alert replaced by newer status; expired alert dropped | R1 (CLI-16) | R |
| Driving events and trip summary | both (shown to owner) | ARCH:147, ARCH:66 | Events (harsh accel, braking, cornering, speeding vs limit) and per-trip summary; weekly owner score; limit labelled posted or inferred | detected on driver phone; owner sees | per trip; weekly score | on duty | accelerometer 50 Hz, GNSS | events, trip summary, weekly score, "posted or inferred" limit (A003:107) | limit confidence: posted / inferred (A003:107); match status matched / interpolated / unmatched (A003:103) | R1 (I, ADR-008 R1); score "not a pay, reward or deduction input in R1" (ARCH:220) | R |

### B3. Notifications

| Id or name | Side | Citation | What the person does or sees | Who acts and trigger | How often | Prerequisites | Data in | Data shown | Every distinct state or value | Release | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Owner urgent push | owner | A005:77 | Pushed to the owner's phone at once | server watchdog, on trigger | per trigger; grouped | push channel (FCM / UnifiedPush / APNs) | none | display line + sequence (A005:55) | urgent triggers: failed face check; car moving outside duty or without check-in; severe driving event; flag needing employer confirmation to deduct pay; "not received" payment answer; emergency the driver raises. Default list is WATCH-002, "the employer can change it" | R1 | R |
| Owner daily digest | owner | A005:78 | Daily "needs attention" digest | server, daily | daily | none | none | digest | daily triggers: trip-end driving summary; driver's "received"; traffic alert not on trip in progress or pickup within 2 h; day's trips; driving score trend; minor events; attendance | R1 | R |
| Owner record tier | owner | A005:79 | In the app, no notice | n/a | n/a | n/a | n/a | in-app list | record tier incl. city-only traffic items | R1 | R |
| Watchdog grouping and caps | owner | A005:80 | Urgent items of one kind about one driver within 30 min of the first grouped into the first push showing a count; per-owner hourly urgent cap, overflow folded into one "N more" notice; quiet hours apply to daily and record, never urgent | server | continuous | none | none | count; "N more" | cap value not stated; quiet hours setting | R1 | R |
| Owner-tunable sensitivity | owner | A005:81 | Fixed owner-tunable rule table, three sensitivity levels per category | owner | not stated | none | owner setting | none | low/mid/high not named; "three sensitivity levels per category" | R1 | R |
| Absence notices | owner | A005:82 | Notices no incoming fact triggers: "no check-in by duty start", "driver's phone silent during duty", "payment not confirmed after N days" | periodic server sweep | periodic | none | none | notice | the three named examples | R1 | R |
| Payment notice to driver | driver | A005:87-92 | Driver gets notice of recorded payment; taps "received" or "not received"; daily reminder until answered | employer records payment; driver answers | per payment; reminder daily | driver on duty (socket) or next sync | none | payment details, receipt (A006:119) | received; not received; unanswered | R1 | R |
| Payment answer to owner | owner | A005:89, A005:78 | "Received": daily tier; "Not received": urgent, with payout and receipt | driver's tap | per answer | none | none | notice | received (daily); not received (urgent) | R1 | R |
| Unanswered payout alert | owner | A005:90; A006:113 | Alert when a payout stays unanswered past the window (default 72 h) | sweep | once past window | none | none | alert | window default 72 h (I, A006:256) | R1 | R |
| Deduction notice to driver | driver | A005:92 | Notice carries the flag id; evidence fetched by sync, never pushed | owner confirmation | per confirmed deduction | owner confirmed | none | flag id, evidence | not stated | R1 | R |
| Traffic alert to owner | owner | A005:95 | Urgent if it affects a trip in progress or pickup within 2 h; daily otherwise; record for city-only | server | per alert | none | none | alert | urgent / daily / record | R1 | R |
| Local reminders | driver (I) | A005:27 | Prompts and reminders are local notifications needing no server (MOV-016, MOV-041, RWD-09) | device | scheduled | none | none | local notification | not stated in these ADRs | R1 (I) | R |
| Channel by role | both | A005:61, A005:67, A005:71 | Driver: no Google push; duty WebSocket on duty, polling off duty. Owner Android: FCM data message, UnifiedPush if distributor present, polling backstop. Owner iPhone: APNs alert pushes, priority 10 urgent, 5 rest | system | n/a | n/a | n/a | n/a | channels: duty WebSocket, WorkManager poll, FCM, UnifiedPush, APNs, poll | R1 | R |
| Weekly owner report; "driver X min from you" | owner | A005:180-181 | Proposals P-2, P-3, "Not applied" | n/a | n/a | n/a | n/a | n/a | n/a | not applied (proposal) | R |

### B4. Money and ledger

| Id or name | Side | Citation | What the person does or sees | Who acts and trigger | How often | Prerequisites | Data in | Data shown | Every distinct state or value | Release | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Record a payment | owner | A006:81-97; ARCH:149 | Owner records payout (bank transfer, Raast, wallet or cash) with amount, paid date, optional reference, receipt file(s), allocation to open items | Owner after paying outside the app | per payment | bank/wallet: at least one receipt (MNY-01, A006:219) | method; amount (paisa); paid date; optional txn reference; receipt files (camera, gallery, PDF or share sheet, A006:95); allocation lines; amount and date typed, "No OCR" (A006:96) | not stated | methods: bank transfer, Raast, wallet (JazzCash, Easypaisa or other), cash (A006:70-72, A006:84); kinds: salary or pay-run payout, partial payout, advance, loan, reward, expense reimbursement, float funding, repayment, float returned (A006:82); cash receipt optional | R1 | R |
| Driver acknowledges payment | driver | A006:99-110; A005:88 | One tap: "Received" (or for employer "Handed over") / "Not received"; no free text | Driver on notice | per payment | notice reached driver | tap | amount, method, date, reference, allocation, receipt (A006:119) | pending until acknowledged; received; not received; no answer (ages) | R1 | R |
| Employer-favour record | both | A006:99-101 | Employer records money received from driver: posts at once, driver notified. Driver may record a cash repayment: pending until employer acknowledges | recorder | per event | n/a | as above | notification | pending / posted | R1 | R |
| Not received / no answer handling | owner | A006:111-115 | Record stays pending and ages; past the window (default 72 h) watchdog tells employer; employer may attach more evidence, void and re-record (reversal), or post without acknowledgement; record shows "driver: not received" or "driver: no answer after N days" on both phones | Owner | per case | n/a | evidence | status on both phones | pending; posted without acknowledgement; voided (reversal) | R1 | R |
| Corrections | owner | A006:116 | Wrong amount never edited: voided by reversal and re-recorded; money sent in error returned by a new payment recorded the other way | Owner | as needed | n/a | n/a | n/a | n/a | R1 | R |
| Advances and loans | owner (grants), driver (may request) | A006:124-137 | Advance: earned-wage, recovered next pay run by default. Loan: beyond earned pay, employer configures instalments (amount per run or number, first period, remainder to last); schedule versioned with reason; driver notified; early repayment; "No interest and no fees" | Owner grants; driver asks (same request form) | per grant; instalments per pay run | n/a | principal, plan | schedule versions, balances posted and pending apart (A006:105) | advance; loan; disbursement pending until driver acknowledges; employer may post it | R1 | R |
| Final pay | both | A006:140-158; ARCH:153 | Amount due = gross minus advance recovery minus loan instalments minus confirmed deductions minus already-paid; both phones show same lines with each term's source id; "pay so far this period" preview; final settlement on leaving (pro-rate, unpaid expenses, float, advance in full, loan remainder by employer's choice); negative result: no payout, driver owes remainder as receivable | employer's device signs; server and driver phone recompute | per pay run; on leaving | n/a | n/a | lines with source ids; preview | recomputation mismatch is an integrity flag to employer (A006:149); loan remainder: whole (default) or instalments due | R1 | R |
| Floor | owner | A006:138; ARCH:153 | Recovery within the employer-set floor; excess carries forward | system | per run | n/a | floor setting | carried-forward lines | n/a | R1 | R |
| Payout details | both | A006:180 | Driver payout details (IBAN, Raast ID, wallet number) on profile; risk-based step-up on change; each payment shows details current at record time | driver edits | on change | n/a | IBAN / Raast ID / wallet number | snapshot on record | n/a | R1 | R |
| Daily check report | owner | A006:163-169 | Reports expected items past due, records pending past window, posted without acknowledgement, unallocated credits, each with age of the oldest; feeds watchdog | system daily | daily | n/a | n/a | the four lists | n/a | R1 (MNY-08) | R |
| Gateway payment | owner | A006:228, A006:171 | Push disbursement through bank or wallet API | later | n/a | n/a | n/a | n/a | statuses initiated, pending, settled, failed, returned (gateway only, A006:76) | later (MNY-10) | R |

### B5. Flags, deductions, face check

| Id or name | Side | Citation | What the person does or sees | Who acts and trigger | How often | Prerequisites | Data in | Data shown | Every distinct state or value | Release | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Flag and deduction | owner / driver | ARCH:151; ARCH:134 | Flags raised on the owner's phone and server from driver's signed evidence; "every flag reaches the employer (UR-10)"; employer confirms; deduction record made; driver gets evidence by sync | Owner confirms | per flag | evidence synced | employer confirmation (needs biometric/user presence) | evidence | flag states in memory: Raised, Confirmed, Deducted (ARCH:134) | R1 | R |
| Face check | both | ARCH:159; A001:108; A005:77 | Face-check photos via in-app camera, live frames; failed check goes to employer as flag; photos deleted 30 days after flag closes | Driver, trigger not stated here | not stated | face enrolment | live frames | not stated | pass / fail (I) | R1 | R |
| Evidence photo capture | driver | A001:108 | Evidence photos (fuel, workflow, face checks) via in-app camera only; gallery import refused | Driver | per photo | n/a | photo | n/a | n/a | R1 | R |

### B6. Settings of attention
- R A001:34 — UR-27 driver profiles not in R1 (room kept); R ARCH:64 — `md-rewards` "no league in R1"; R A006:171 — no gateway in R1.

## C. Release facts from BUILD-PLAN

- R BP:5 — "All coding runs on Sonnet ... no review sessions run". R BP:96 — "Each of the 292 R1 rows gets one test function named after its id". BP does not give a per-screen or per-flow release map; it maps work to crates and units.
- R BP:56 — wave-3 domain units that carry person-facing logic (all R1): `md-identity-enrol`, `md-identity-roles`, `md-attendance-duty`, `md-attendance-hours`, `md-location`, `md-maps-pack`, `md-maps-match`, `md-fuel`, `md-face`, `md-flags-engine`, `md-flags-evidence`, `md-ledger-book`, `md-ledger-pay`, `md-rewards`, `md-notify-outbox`, `md-notify-watchdog`, `md-sync`, `md-sensing-detect`, `md-sensing-score`, `md-workflow-checklists`, `md-workflow-errands`, `md-consent`, `md-traffic`.
- R BP:57-60 — adapters: `md-store-sqlite`, `md-store-pg`, `md-wire-codec`, `md-relay`, `md-push`, `md-archive`, `md-mapbuild`, `md-server-edge`.
- R BP:41, BP:43 — wave 4: `md-core-driver`, `md-core-employer`, `md-core-session`; wave 5: `md-ffi`, `md-server-api`.
- R BP:17 — `md-traffic` "at risk (P37-1): default path only, our own fleet as source".
- R BP:16-17 — `md-workflow` and `md-consent` are added crates carrying checklists, errands, waivers, pending-review items (WF rows) and consent notices, English and Urdu, under-18 refusal, exports, retention.
- R BP:22 — weekly driving score: driver role never calls it; only employer-role and server use cases do.
- R BP:44-45, BP:171 — held rows (4): `md-x-android-lib`, `md-face-litert`, `md-x-size`, `md-x-load`. "Hold until the user's install OK (D3, D4)"; they need Android NDK and LiteRT downloads (BP:131-132). Reason: BP:45 "Hold until the user's install OK"; BP:171 "Hold `all-android` until the user's install OK, S2 Q3 ruling". Face matching hold: `md-face-litert` "built only in the gated Android rows (P9-5)" (BP:18, BP:26).
- R BP:26 — size row `md-x-size` "measures base install, LiteRT runtime and model and fails above 40 MB; fallback is ONNX Runtime".
- R BP:173 — evidence rows not built by cargo: DRIVE-005, WATCH-006, FIND-001 field measurements; BP:96 lists device/field/Play criteria with fixtures pending: DRIVE-001/005, FACE-05/14/15, WATCH-006, FIND-001/002, MOV-004/005/019/039/040, PRV-021, INT-14.
- R BP:133 — D5: "Java 17 and Gradle ... | the Android shell (UI work, parked) and the basemap build job | later". So no shell, screen or UI build row exists in the 47 rows (I, from BP:62, BP:133).
- R BP:135 — iOS "needs a Mac ... not planned" (so the iPhone owner app has no build row; I).
- R BP:11 — iOS/Android shells are outside the 30 Rust crates (I).
- R ARCH:14-19 — R1 sign-in: owner passkey, driver in-person code or QR; SMS later; one Android app.
- R A006:228 (MNY-10) later; A003:178-179 (MAP-18, MAP-19) later; A005:138-139 (NTF-16, NTF-17) later; A007:228 (IDK-19) later; A001:169-170 (CLI-14, CLI-15) later; A007:98 (IDK-01, IDK-02) later.

## D. Gaps a screen designer would need (listed, not filled)

1. Minimum Android and iOS versions, and which iPhone generations: no figure in these documents (A001 cites API levels only as policy facts; A007:253 App Attest on older iPhones is an open risk).
2. Accessibility: no requirement (text size, contrast, screen reader, touch target), anywhere in the documents read.
3. Right-to-left layout rules, number and date format (Urdu numerals vs Latin), mixed-direction text: not stated; only message keys and Urdu glyph fonts (A001:168, A003:86), and Nastaliq rendering is unverified (A003:220).
4. How a user switches or defaults language; whether the choice is per person or per household.
5. Invite code format, length, lifetime, entry versus scan, failure and retry states; what the driver sees while waiting for owner approval; what states a household join has beyond "approval record" (A007:94-95, A007:180).
6. Pairing/join states for the delegate invitation; the delegate's visible limits ("only the record types the owner names", A007:160).
7. Recovery code count, display, and what the owner does with them (A007:181 gives only "64-bit, hashed, single use").
8. What a person sees on attestation failure beyond "employer is told" (A007:189), and how "lower-assurance" is named.
9. Which map areas are offered for download and who picks the city; what the phone shows when a pack is missing, partial, stale or the storage is full (A003:164 says "storage use is reported", no states).
10. Owner map views beyond find-my-driver: A003:188 names an "employer place map" and "trip detail" screens (MOV-026, MOV-042, from LOCATION-PRESENCE.md, not read) as consumers; their contents are not in the ADRs. Whether the owner sees the live trail, past trips, parked cars is not specified here.
11. Location sampling intervals shown to users, "last synced" display format (ARCH:145 says only that the owner "sees 'last synced'").
12. Urgent-notice list details: the full default list is WATCH-002 (DEFINITION.md, not read); numeric hourly cap, quiet-hours default, grouping text, and how "N more" opens are not stated (A005:80).
13. Notification wording, sound, vibration, channel names (Android) and what is shown on the lock screen: not stated; only "a short display line plus the sequence number" (A005:55).
14. Driver-side notification kinds beyond payment notices, deduction notices and traffic alerts: not enumerated (A005:87-95).
15. Frequency of face checks, when they are triggered, and what the driver sees (the ADRs cover only storage and escalation).
16. Duty start and end interaction (button, auto), what "on duty" and "off duty" look like, trip start/stop; only the foreground-service type and persistent notification are given (A001:91-92).
17. Payment form: field order and validation, how the allocation to open items is chosen and shown, how receipts are previewed, receipt size cap (A006:194 leaves cap and re-encoding "to the build").
18. Acknowledgement window setting UI; default 72 h is inferred, not sourced (A006:256).
19. Advance request screens: "one open request, frozen snapshot, reasoned rejection" cited by A006:131 from PAY-LEDGER.md (not read); no screen detail.
20. Loan schedule display and reschedule reason input (A006:135).
21. Weekly driving score presentation, thresholds, how the owner sees it; the driver's own view of their score (if any) is not stated; "driving score trend" appears only as a daily-tier item (A005:78).
22. Rewards ("own-past progress", ARCH:63) display: not stated in ADRs read.
23. Checklists, errands, waivers and pending-review items (md-workflow, BP:16) and consent notice screens (md-consent, BP:16): the ADRs read contain no flow for them.
24. What a driver sees when the owner confirms a deduction beyond "flag id; evidence fetched by sync" (A005:92); no free-text explanation is allowed (A006:109, A007:288).
25. Behaviour when the driver declines background location (A001:158 says "usable", not how, nor what is lost).
26. What the owner sees when the driver's phone is silent or offline versus the "last synced" state; the absence notice text (A005:82).
27. Data-saver or low-bandwidth behaviour and download-size warnings for map packs on a "slow link" (A001:225 flags the cost as a measurement, not behaviour).
28. Delegate role: which record types a delegate may see or enter, and how the household shows several owners.
29. Phone-number field kept for later SMS (A007:98): whether it is collected or shown in R1 is not stated.
30. iPhone owner app: no build row exists (BP:135, BP:133); the iPhone behaviour in B-tables comes from ADR text only, not a plan.

DONE 2026-12-08 00:03 +0500
