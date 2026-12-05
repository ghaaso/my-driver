# Domain map of market-landscape.md onto L01-L16

Notation: `ML:Lnn` = `docs\research\market-landscape.md:Lnn` (file read in full, 471 lines plus a blank). `PT:Lnn` = `docs\plan\product-timeline.md:Lnn` (L17 product statement; L75-93 answers A1-A12 and rules X1-X3). ML marks its own unverified items **UNVERIFIED**; they are kept marked here (UNV). ML's own dating: research 2026-12-05 (ML:L3). Facts are listed as the source states them; no ranking of importance.

User answers used only to say which ML fact they touch (not re-decided here): A1 Pakistan/English+Urdu (PT:L77); A2 driver Android, employer Android+iPhone (PT:L78); A3 driver's own phone (PT:L79); A4 no in-car device now (PT:L80); A5 app holds and pays money (PT:L81); A6 anonymous league (PT:L82); A7 data on phones, 10k-30k users, no third-party cloud APIs, push and Play Integrity skipped if possible (PT:L83); A8 no in-app explanation, flag then employer confirms deduction (PT:L84); A9 selfies/face in scope (PT:L85); A10 retention 90 d trails / 2 y records, data local (PT:L86); A11 core Rust (PT:L87); A12 Play, declared monitoring app (PT:L88); X1 machinery only (PT:L91); X2 efficiency (PT:L92); X3 proposals (PT:L93).

---

## L01 Android background location, geofencing, attendance/trip detection, battery

### (1) Use-case scope facts
- ML:L90 Life360 geofence ("place alerts"): "overlapping places cause wrong alerts"; ~15 m stated accuracy; free 2 places, Silver 5.
- ML:L91 Life360 background: "advanced algorithm" decides when to wake phone, combines cell/GPS/Wi-Fi, "~10% shorter battery life per 24 h"; Android users told to disable battery optimisation; mechanism (iOS significant-change / Android foreground service) UNV.
- ML:L88 Life360 drive detection ">=0.5 mile and >15 mph"; phone use inferred from orientation and lock/unlock.
- ML:L89 Life360 crash detection needs ">=25 mph in the 5 s before impact", ">10% battery", location "Always".
- ML:L83 MileIQ "background auto start/stop"; new trip after ~0.5 mile. ML:L127 Driversnote "starts on GPS speed + accelerometer, ends a trip after ~15 min without driving".
- ML:L85 Driversnote optional iBeacon "tells the app when to log"; "proves the phone is in that vehicle".
- ML:L96 QuickBooks Time geofence default 100 m up to 1,000 m; off-clock location points used only to detect entry. ML:L97 Homebase "location snapshot only at clock-in/out/breaks".
- ML:L324 Android: "100 geofences per app per device user; recommended minimum radius 100 m"; "100-150 m" in older docs UNV as current.
- ML:L324 Google advises "~5-minute responsiveness (10 if acceptable), BALANCED or LOW power in background, avoid HIGH_ACCURACY; Android 8+ throttles background location".
- ML:L325 iOS "up to 20 monitored regions per app"; workaround swap nearby regions.
- ML:L326 "a household app needs only a few geofences (home, office, school), so OS limits do not bind; alert latency of minutes makes attendance times approximate, so record the GPS fix time, not the alert time."
- ML:L174 Android 9+ Wi-Fi scans: foreground 4 per 2 min, background 1 per 30 min; iOS has no public Wi-Fi scan API.
- ML:L130 GPS distance per trip "~1-3% error vs known distance", over-reports; low sampling under-reports corners; dense South Asian cities UNV; "Gaps (tunnels, phone off) are themselves a flaggable signal".
- ML:L135 cannot see "a driver who leaves the phone behind".
- ML:L99 "Gap: none targets a single household employing one or two drivers". ML:L195 phone left behind: car BLE beacon, selfie, "Needs cheap beacon; selfies add friction".
- ML:L254 ELD personal conveyance records "reduced precision (~10-mile radius)" off duty. ML:L282 "no tracking on rest days (matches UAE 12-hour rest and Saudi 10-hour cap)".
- ML:L455 Q2 text: "iOS lacks Wi-Fi scanning, forces 20 regions and has weaker spoof flags; Android is dominant on budget phones".
- ML:L441-448 (L7) crash detection/SOS needs always-on location; (L8) trip share for school runs, ML:L447-448.

### (2) Problem lines for the decision file
M1 (ML:L413), M2 (ML:L414), M4 (ML:L416), M9 part (on-device geofencing, ML:L421). L7 (ML:L447), L8 (ML:L448). D4 beacon part (ML:L431). Q2 (ML:L455), Q3 (ML:L456) part.

### (3) Generic scope words
Mobile OS location APIs (fused/GNSS, passive vs active, update intervals, accuracy and power trade-offs); background execution limits, foreground services, doze and OEM battery killers; geofencing (region monitoring, dwell/enter/exit, hysteresis, radius); activity recognition and trip segmentation (speed/accelerometer state machines); battery and thermal measurement for continuous sensing.

---

## L02 Location spoofing / device integrity without Play Integrity / tamper-evident records

### (1) Use-case scope facts
- ML:L154-159 Android spoof methods: mock-location app without root (Lockito, Lagos); root + LSPosed "Hide Mock Location" hooks `isMock()`, `isFromMockProvider()`... "supports Android 6-16"; system-wide Xposed (AnyDoor "covers clone apps"); VirtualXposed; emulators/device farms; rooted phones "to simulate driving"; Indonesian "tuyul" grey-market apps.
- ML:L162-165 iOS spoof methods: desktop tools without jailbreak (Developer Mode, USB); hardware dongles registered as external GPS accessory; jailbreak tweaks; 2024 case of "800+ rideshare drivers" (UNV details).
- ML:L168 `Location.isMock()` (API 31) replaces `isFromMockProvider()`; "Limit: trivially hooked on rooted devices."
- ML:L169 installed-app checks: `QUERY_ALL_PACKAGES` is Play-restricted; `<queries>` list of spoofers "easy to evade by renaming".
- ML:L170 Play Integrity: SafetyNet shut down Jan 2025; "rooted devices get at most MEETS_BASIC_INTEGRITY"; "default quota 10,000 requests/day per Cloud project; apps distributed outside Play cannot raise it"; bypass modules; "budget phones with old patches would fail STRONG, so MEETS_DEVICE_INTEGRITY is the realistic bar".
- ML:L171 iOS `CLLocation.sourceInformation` (`isSimulatedBySoftware`, `isProducedByAccessory`); "developers report instability"; accessory flag reportedly misses unplugged dongles.
- ML:L172 App Attest: hardware-backed iOS 14+; "~0.23% of legitimate devices report unsupported"; jailbroken devices can intercept (vendor claim).
- ML:L173 Uber patent US11777954: speed limits, ML plausibility ("teleporting and acceleration above ~5 g"), GPS vs IMU/barometer, per-road-segment speed profiles; "runs entirely on one's own server, no paid API".
- ML:L174 Wi-Fi/cell cross-checks: OpenCelliD "CC BY-SA, free key, uneven coverage"; compare GPS with IP location.
- ML:L175 Raw GNSS `GnssMeasurement` (Android 7+): Google "experimental"; targets RF spoofing "(rare for drivers)"; inference "a Location fix with no matching satellite-measurement stream suggests a software-generated fix" UNV, "worth testing".
- ML:L178-182 practice: Grab bans, periodic selfie, graph networks over shared devices/IPs; Gojek "warns first, then removes bonuses", "up to 98% detection" claim, bypasses reported; Uber "no account is ever deactivated automatically", "usually up to 2 warnings, in-app appeal"; Careem "Sherlock" 374 captains; Swiggy uses SHIELD.
- ML:L105 inDrive SHIELD device intelligence ("GPS spoofers, app cloners, tampering").
- ML:L184-195 table of method vs detection vs limit; ML:L197 "no client-side flag survives a rooted or jailbroken phone; Grab, Gojek and Uber all rely on server-side behaviour detection plus device intelligence."
- ML:L381 best-found: layered, "server-side behavioural checks run on one's own Rust server for no API fee".
- ML:L132 receipt photo "in-app camera only (no gallery), bound to fix and station geofence". ML:L139 "reject gallery images".
- ML:L444 L3 raw-GNSS signal "test first".
- ML:L460 Q7 "device-local / end-to-end-encrypted option ... weakens server-side spoof detection".
- ML:L455 Q2 "Android is dominant on budget phones where Play Integrity may fail".
- ML:L420 M8: "no automatic penalties; the driver can contest".

### (2) Problem lines
M7 (ML:L419), M8 flag part (ML:L420), M6 binding part (ML:L418). D4 selfie/beacon part (ML:L431). L3 (ML:L443). Q2, Q7 (ML:L455, L460), Q3 (ML:L456 "stronger anti-spoofing").

### (3) Generic scope words
Threat modelling for client-reported sensor data; attestation and platform integrity APIs (hardware-backed keys, certificate chains, root/hook detection); sensor-fusion plausibility (kinematic limits, IMU/GNSS consistency, map consistency); tamper-evident logging (hash chains, signed records, trusted timestamps); false-positive handling and appeal design.

---

## L03 Fuel and mileage reconciliation (odometer, receipts, route distance)

### (1) Use-case scope facts
- ML:L115 fake/inflated receipts: "~Rs 55 lakh with fake petrol bills over ~6 months" (Mumbai).
- ML:L116 card swiped/cash with no fuel delivered, collusion with pump staff: "~Rs 54 lakh" (Ahmedabad); "This pattern matters most for household drivers because the receipt is genuine."
- ML:L117 pump-side short-fuelling (confounder): "one UP case ~50 ml/litre"; Islamabad Nov 2026 "sealed six pumps and 40+ nozzles"; "litres-vs-km reconciliation can blame an honest driver for a crooked pump; treat moderate shortfalls as ambiguous."
- ML:L118 siphoning/jerrycans: "A fill larger than free tank space signals a data error or fuel going into a container."
- ML:L119 odometer tampering: CARS24 "~20%" (company data); "no documented cases of household drivers rolling back odometers"; "likelier risk is a fake or altered odometer photo".
- ML:L120 route padding/personal use: Lagos Lockito phantom distance; no South Asia household study.
- ML:L123 fleet matching: Comdata flags "transactional" and "capacity" fraud; Samsara "verified" if vehicle "within ~100 m and ~+/-10 min"; Motive mismatch "tank size estimated from past refuels, so a wrong estimate causes false flags"; "Pakistani and Indian household drivers mostly pay cash or use PSO/bank cards with no telematics API, so the app must rebuild the match itself".
- ML:L124 tank sensors: Omnicomm "99.5%", Teltonika "+/-0.5%", "need professional installation"; "only reliable siphoning detectors".
- ML:L125 OBD-II PIDs 0x2F, 0x10, 0x5E, 0x31, 0xA6; "Support varies by car" (2018 Passat returned nothing); MAF fuel "valid only in closed loop"; ELM327 India ~Rs 340-900, Pakistan ~Rs 1,600-3,000 (UNV); "A dongle the driver controls can be unplugged".
- ML:L126 Fleetio "Smart Uploads"; "meter validation rejects readings lower than the previous or statistically too high"; auto-void; km/L from consecutive fill-ups; odometer OCR "off-the-shelf OCR performs poorly"; ML Kit v2 "covers Latin and Devanagari but not Arabic/Urdu script".
- ML:L131 refuel-stop detection: dwell in geofence around OSM `amenity=fuel`; "OSM fuel coverage in Pakistani/Indian cities is uneven (UNV), so let the employer add stations".
- ML:L132-135 phone-only: receipt photo bound to location/time, ML Kit OCR; odometer photo monotonic check and odometer delta vs GPS km; reconciliation "litres bought vs GPS km / expected km/L, baseline learned from fill-to-fill history"; "consumption varies perhaps +/-15-25%" (UNV estimate); pump short-fuelling "(~5%) blurs the signal"; cannot see siphoning while parked or jerrycan at a real stop; "before/after fuel-gauge photo is a cheap partial mitigation" (UNV).
- ML:L137-146 table fraud pattern vs phone-only feasibility (High / Medium / Medium-low / Low per pattern).
- ML:L379 best-found: Fleetio pattern + Samsara location match rebuilt from phone GPS and OSM geofence; "known limits are collusion with the pump and +/-15-25% consumption noise".
- ML:L380 receipt OCR "no Arabic or Urdu script support, so numbers must be parsed from Latin digits and a manual-entry fallback kept".
- ML:L383 hardware for siphoning: sensors or OBD 0x2F.
- ML:L396 gap 2: "Nobody documents gauge-photo-before/after, in-app receipt capture bound to a station geofence, or tank-capacity checks as a combined phone-only workflow."
- ML:L401 gap 7: ML Kit lacks Urdu/Arabic receipt OCR.
- ML:L457 Q4 hardware options; ML:L461 Q8 languages drive OCR.

### (2) Problem lines
M6 (ML:L418). D2 fuel part (ML:L429), D3 (ML:L430). L1 (ML:L441), L2 (ML:L442), L4 (ML:L444), L6 (ML:L446). Q4 (ML:L457), Q8 (ML:L461) part. Fraud-and-gap statements for the problem: ML:L396.

### (3) Generic scope words
Consumption modelling and anomaly detection on small noisy samples (fill-to-fill regression, confidence intervals); distance estimation from GNSS traces (smoothing, gap handling, map matching); document and meter capture (camera pipelines, on-device OCR, plausibility validation); OBD-II/CAN vehicle data; fraud typologies for expense claims.

---

## L04 On-device face verification, selfies, liveness, false-reject handling

### (1) Use-case scope facts
- ML:L94 Jibble "face-recognition and PIN checks marketed against 'buddy punching'". ML:L98 Keka "selfie matched at clock-in, only inside geofence"; Zoho People face match; SalaryBox selfie. ML:L24 PagarBook "selfie/face attendance".
- ML:L104 Uber Real-Time ID Check: random selfie before going online, "matched via Microsoft Face API"; "driver asked to pull over if moving"; "mismatch blocks temporarily pending review by 2+ humans"; failure: "nearly half of 150 surveyed Indian drivers reported lockouts from selfie problems".
- ML:L107 Ola: random selfie checks targeted at low-rated drivers; masked-selfie check with manual review (NZ 2020).
- ML:L178 Grab periodic selfie verification.
- ML:L376 best-found: "Randomised selfie at start of duty with human fallback ... Uber India shows false-reject lockouts, so the employer, not an algorithm, must be the fallback."
- ML:L195 "periodic selfie (Grab)": "selfies add friction".
- ML:L230 Amazon/Netradyne: "biometric consent forms required, some quit". ML:L253 "drivers asked to sign biometric-consent waivers".
- ML:L413 M1: "no camera or microphone tracking" (tracking, not a verification selfie).
- ML:L431 D4 "periodic selfie at duty start".
- ML:L236 "Selfie systems lock out honest drivers (2.6, Uber India)."
- ML:L282 analysis: "no camera or microphone".
- ML:L285 ICO: CCTV monitoring of a nanny "not purely household activity" (data-law side, see L08).
- ML:L292 Saudi PDPL / ML:L289 India s.7(i): processing-ground points (see L08). No ML line gives a face-matching accuracy figure or liveness method (not found in the file).

### (2) Problem lines
D4 selfie part (ML:L431). M1 "no camera" constraint (ML:L413). Identity row of ML:L376. Q9 (ML:L462) overlaps (what a flag may trigger). Gap: none of M1-M11 names selfies.

### (3) Generic scope words
Biometric verification (1:1 matching, embeddings, thresholds, FAR/FRR trade-off); presentation-attack detection and liveness; on-device inference runtimes and model size/latency; template storage and biometric data protection; error-handling design for false rejects (human fallback, retry limits).

---

## L05 Workflow / SOP / checklists / hours and overtime

### (1) Use-case scope facts
- ML:L22 DriversLOG Mobile: duty start/pause/end, trips and breaks, vehicle handover, document-expiry alerts. ML:L23 TBDriver "vehicle inspection checklists with photos", geo-verified attendance, trip itineraries.
- ML:L14 ApnaStaff attendance states "Present, Absent, Half Day, Holiday, Paid Leave". ML:L15 Dartrack "overtime, rest-hour check".
- ML:L21 DriverLog+: "owners approve leave and activate drivers".
- ML:L80 Fleetio Go "inspections (DVIR), fuel logs, repair requests, offline; customisable forms".
- ML:L95 Connecteam "GPS stamping and checklists".
- ML:L74 Geotab Vitality "rewards for HOS log review and DVIR status, i.e. rewarding compliance tasks, analogous to SOP completion".
- ML:L377 best-found: "Fleetio Go's customisable offline inspection forms plus Geotab's idea of rewarding checklist completion"; "Hardware-free, offline".
- ML:L277 UAE: "daily rest at least 12 hours including 8 consecutive, plus weekly paid rest day"; ML:L278 Saudi "max 10 working hours a day (Art. 10)"; ML:L280 Punjab Domestic Workers Act 2019 "8 h/day, 48 h/week, max 56 with overtime, weekly rest day"; coverage of driving UNV; ICT act coverage of drivers UNV.
- ML:L257 HRW Gulf drivers "days up to 18 hours with no day off".
- ML:L400 gap 6: no product built around "UAE 12-hour rest, Saudi 10-hour cap, Punjab 8-hour day".
- ML:L417 M5 "timestamps and photo steps, working offline".
- ML:L433 D6 reward tiers tied to completed SOP days; ML:L436 D9 coaching prompts.
- ML:L240 Motive guide: points for "clean inspections and logbook compliance".
- ML:L221 NIOSH: coaching beats warnings alone.
- ML:L282 "tracking only while on duty ... no tracking on rest days".

### (2) Problem lines
M5 (ML:L417), M3 hours/overtime part (ML:L415), D6 (ML:L433), D9 (ML:L436). Gap 6 (ML:L400). Q1 working-hour rules part (ML:L454).

### (3) Generic scope words
Workflow and checklist modelling (templates, steps, evidence capture, state machines, offline completion); time and attendance rules (shifts, breaks, overtime computation, rest periods, leave accrual); labour-hours law as configurable rule sets; audit trail of task completion.

---

## L06 Payroll, pay release, advances, deductions, money ledger

### (1) Use-case scope facts
- ML:L14 ApnaStaff "automatic salary net of absences and advances ... salary slips shared over WhatsApp"; ML:L15 Dartrack "payslip PDFs, end-of-service estimates, advances ledger".
- ML:L24 PagarBook SME payroll.
- ML:L43 Saudi Wage Protection Service from 1 July 2024, extended to all domestic workers Jan 2026 (reported by Okaz, "not confirmed on an official page"); ML:L44 UAE MOHRE WPS lists "Private Driver" optionally; MOHRE and e& money agreement Aug 2025.
- ML:L389 best-found: advances ledger, WhatsApp payslips, document-expiry, end-of-service estimates; "matches Gulf domestic-worker rules".
- ML:L434 D7 wage and household-payroll tools.
- ML:L415 M3 driver sees "hours, trips, overtime, advances"; ML:L282 "a driver-owned view of their own record (hours, trips and overtime double as wage evidence)".
- ML:L257 HRW: "all seven reported wage problems".
- ML:L386 "Keeps the app maker out of holding or paying out money (analysis: avoids payment-licensing exposure)" (the opposite of A5, PT:L81).
- ML:L458 Q5 "does the app handle money at all (analysis: out-of-app fulfilment avoids licensing)?"
- ML:L462 Q9 "Will the product ever auto-deduct pay or only flag?" ML:L420 M8 "no automatic penalties".
- ML:L243 evidence: "penalties may sustain behaviour better than bonuses alone but carry resentment risk".
- ML:L256 Amsterdam Court of Appeal: automated decision-making; "trade secrets cannot justify withholding explanations".
- ML:L230 Amazon: "events fed scorecard tiers so drivers lost bonuses, appeals described as near-impossible".
- ML:L445 L5 government rails.
- PT:L84 A8 cites a labour-law check of deductions at ML:L280 (the Punjab Act line) as an open legal risk; ML:L280 itself contains hours rules and no deduction rule (not found in the file).

### (2) Problem lines
M3 advances part (ML:L415), M8 deduction part (ML:L420), M10 reward payout part (ML:L422), D7 (ML:L434), L5 (ML:L445). Q5 (ML:L458), Q9 (ML:L462).

### (3) Generic scope words
Double-entry and append-only ledger design; payroll computation (gross to net, advances, deductions, statutory rules, payslips); payment-release workflows and approvals; reconciliation and idempotency for money records; dispute and reversal handling; evidence for pay deductions.

---

## L07 Incentives, rewards, gamification, competition, anti-gaming

### (1) Use-case scope facts
- ML:L72 Samsara: admin-chosen scores; leaderboard limitable to peer group or anonymised; "Difficulty" score "a fairness design worth copying"; "weekly leaderboard reset"; "Driver Cup" same make/model/engine.
- ML:L73 Motive safety score; ML:L74 Geotab Vitality tiers; ML:L76 Webfleet 1-10 score; ML:L78 Azuga gift cards; ML:L79 Lytx "positioned against 'gamification'".
- ML:L102 Uber Pro: tiers, points over 3-month periods, quality gates, "benefits lost immediately if cancellations exceed 10% (one market)". ML:L103 Quests: "became earnings-based in 2024".
- ML:L207 Motive Driver Rewards: manager-defined challenges; "fulfilment is inconsistently documented" (outside Motive vs instant payout vs "Motive does not issue prepaid cards").
- ML:L215 PNAS 2024 (1,653 customers): leaderboard of up to 10 similar drivers cut handheld phone use 20.5%; with prizes 27.6%; "(~$15.63 each, plus $5/week to the lowest user)"; "Total phone use ... did not fall".
- ML:L216 Cohen & Shmueli: paying for own improvement (31%) beat paying by peers' improvement (15%).
- ML:L217-223 other studies: UBI hard-brake -21%; Swedish trials; parental feedback; NIOSH coaching (OR 0.61, ~3 months); eco-driving ~6.6% and "fades"; non-monetary tangible reward ~5% while "cash had little effect"; Dutch lease-car.
- ML:L224 income-targeting effects; no study of Uber Quests found (UNV).
- ML:L225 vendor-reported results (not independent).
- ML:L228 "removing rank feedback raised sales ~11%"; ML:L229 "Public ranks hurt, private ranks neutral".
- ML:L230-234 backfires: Amazon/Netradyne, ATRI camera rating 2.6/10, ELD "built-in snitch", algorithmic management, "electronic whip".
- ML:L235 vendors concede "engagement fades after novelty, punishment breeds resentment, wrong metrics reward the wrong thing"; ML:L236 "drivers shifted to hands-free rather than cutting total phone use" (gaming).
- ML:L239 funder: "The app maker is not the funder in any of these; the incentive is a fleet budget line."
- ML:L240 Motive mechanics: minimum score bands, spot rewards, most-improved, "rules a driver can explain in two sentences".
- ML:L243 implications: "small sums work (~$5-16/week in PNAS); reward individual improvement, not rank; keep rankings private or small-group; ... expect fading and renew rewards".
- ML:L244 "no product with employer-funded rewards for a single-household driver".
- ML:L397 gap 3: household has one driver, "competition needs a cross-household peer pool".
- ML:L384, L385, L386 best-found rows (Difficulty score; PNAS design; employer funding outside app).
- ML:L429 D2 difficulty-adjusted scores: "traffic, distance, heat, AC".
- ML:L459 Q6 "will drivers consent to anonymised cross-household cohorts".
- ML:L262 (6.2) Thiel: "monitored employees broke rules more" (gaming/cheating when monitored).

### (2) Problem lines
M10 (ML:L422), D1 (ML:L428), D2 (ML:L429), D6 (ML:L433), D9 (ML:L436). Gap 3 (ML:L397). Q5 (ML:L458), Q6 (ML:L459), Q9 (ML:L462) part.

### (3) Generic scope words
Behavioural incentive design (goals, feedback, reward size/schedule, loss vs gain framing, rank vs improvement); gamification mechanics and their decay; mechanism design and anti-gaming (Goodhart effects, collusion, sybil resistance); fair scoring with context adjustment; privacy-preserving cohorts and leaderboards; budgeted reward funding rules.

---

## L08 Privacy, consent, retention, data-protection law (Pakistan first), Play monitoring-app policy

### (1) Use-case scope facts
- ML:L273 Play Stalkerware/Monitoring policy: `isMonitoringTool` flag (`child_monitoring` or `enterprise_management`), "persistent notification and unique icon", disclosure in listing, "bars tracking other adults 'even with their knowledge and permission'"; whether a household employer fits "enterprise_management" "is unclear"; "seek Play policy clarification before launch".
- ML:L402 gap 8 "Distribution risk unaddressed"; ML:L463 Q10 legal counsel.
- ML:L290 Pakistan: "no comprehensive data protection law; the Personal Data Protection Bill reportedly cabinet-approved but not enacted, reports conflict (UNV)"; PECA 2016 s.16, s.24; covert tracking under PECA UNV, "so use transparent consented tracking".
- ML:L280 Pakistan domestic workers: Punjab Act 2019, Punjab Rules 2025, ICT Act Oct 2022 (driver coverage UNV).
- ML:L285 UK ICO monitoring guidance applies to "a visiting worker to your household"; "necessity and proportionality"; "told before monitoring starts"; DPIA; CJEU Rynes narrow household exemption.
- ML:L287 "Where the household exemption fails, the employer is the controller ... maker is at least a processor, and a controller if it uses the data for its own purposes. A device-local or end-to-end-encrypted design with no maker access minimises the maker's exposure." (analysis, UNV as legal conclusion).
- ML:L289 India DPDP: Rules notified Nov 2025, most obligations "about 13 May 2027"; s.3(c)(i) "personal or domestic purpose" untested; s.7(i) employment ground "not a blanket surveillance licence".
- ML:L291 UAE PDPL: in force 2 Jan 2022, enforcement awaits regulations; "household tracking its driver is likely in scope"; "no legitimate interests ground".
- ML:L292 Saudi PDPL: fully enforceable 14 Sep 2024; "personal or family use" exclusion; "assume the PDPL applies at least to the vendor".
- ML:L281 ILO C189 Art. 6 privacy, Art. 9 documents; ratification UNV.
- ML:L254 ELD privacy litigation (Fourth Amendment argument rejected, Seventh Circuit); personal conveyance reduced precision. ML:L255 Teamsters/UPS contract bans driver-facing cameras.
- ML:L256 Amsterdam Court of Appeal 2023: GDPR violations; automated decision-making; explanations.
- ML:L257 Gulf drivers abuse; ML:L276 kafala: employers "confiscated their phones and restricted their communication".
- ML:L282 analysis: "drivers here have little power to refuse monitoring"; differentiators: duty-only tracking with visible indicator, driver-owned record, no tracking on rest days, no camera/mic, "deletion by default after a short period".
- ML:L260-261 monitoring raises stress, no performance gain; "transparency and employee input" recommended.
- ML:L265-271 table of privacy mechanisms (Samsara Privacy Button not notified; Motive on-device geofence privacy; Verizon Private Mode "history shows only on/off points joined by a straight line"; Geotab Privacy Mode; Life360 Bubbles; QuickBooks/Homebase).
- ML:L387 best-found: "showing off-duty time as a duration rather than hiding it is what keeps the employer's trust".
- ML:L253 Amazon biometric-consent waivers, five US senators.
- ML:L413 M1; ML:L415 M3; ML:L423 M11 "Plain-language consent and data-use screen in the driver's language, plus retention limit with deletion by default".
- ML:L435 D8 low-cloud "to limit the maker's data-controller exposure".
- ML:L400 gap 6 consent-first monitoring.
- ML:L460 Q7 cloud posture; ML:L456 Q3 "Each changes the legal analysis (6.5) and Play policy fit (6.3)".
- ML:L471 caveat list: Play enterprise category for a household, "domestic purpose" exemption, ICT Act, ILO C189 are UNV.
- ML:L250 "Legal points below are research notes, not legal advice"; several primary sources refused fetching.

### (2) Problem lines
M1 (ML:L413), M3 (ML:L415), M11 (ML:L423), D8 privacy part (ML:L435). Gap 6, gap 8 (ML:L400, L402). Q1 data-law part (ML:L454), Q3 (ML:L456), Q7 (ML:L460), Q8 consent-language part (ML:L461), Q10 (ML:L463).

### (3) Generic scope words
Data-protection principles (lawful basis, consent, purpose limitation, minimisation, retention, subject rights, DPIA); controller/processor roles and exemptions; employment-monitoring law and proportionality; mobile app-store policy on tracking and sensitive permissions; privacy-by-design patterns (on-device processing, pseudonymisation, deletion schedules); Pakistan-specific statutes and bills (law domain, Pakistan named).

---

## L09 Client technology with a Rust core on Android and iPhone

### (1) Use-case scope facts
- ML:L455 Q2: "iOS lacks Wi-Fi scanning, forces 20 regions and has weaker spoof flags; Android is dominant on budget phones".
- ML:L324-325 platform geofence limits: Android 100, iOS 20.
- ML:L168 Android `isMock()` API 31; ML:L171 iOS `sourceInformation` iOS 15+; ML:L172 App Attest iOS 14+, Play Integrity on Android 13+ signals (ML:L170).
- ML:L174 Wi-Fi scan limits: Android yes, iOS no public API.
- ML:L175 `GnssMeasurement` Android 7+ (no iOS equivalent stated).
- ML:L316 MapLibre Native Android `OfflineManager`; PMTiles sources "do not support offline packs or caching, so bundle a local file".
- ML:L321 (7.3) Rust ecosystem: `osmpbf`, `rstar`, `h3o`, `geo` (UNV), `valhalla` crate "(cxx bindings, needs C++ libs)", `fast_paths`, `routx`, `osm4routing`, Ferrostar "(license and Rust core unconfirmed, UNV)".
- ML:L126 ML Kit Text Recognition v2 runs offline (Google component; no Rust/iOS statement in file).
- ML:L125 "classic-Bluetooth clones may not pair with iOS (UNV)".
- ML:L91 Android battery optimisation advice. ML:L162 iOS spoofing needs Developer Mode.
- ML:L401 gap 7 "no product is offline-first and low-cloud".
- No ML line states cross-platform framework facts, FFI, or Rust-on-mobile build facts (not found in the file).

### (2) Problem lines
M9 (ML:L421) part. Q2 (ML:L455). No M/D/L id names client technology directly.

### (3) Generic scope words
Cross-platform mobile architecture (shared native core vs per-platform UI, FFI/bindings, build and packaging toolchains); platform capability differences (background execution, sensors, permissions, secure hardware); native library integration on mobile (maps, OCR, camera); binary size, startup and battery cost of runtimes; app-store distribution constraints.

---

## L10 Local-first storage and sync, compact on-device data

### (1) Use-case scope facts
- ML:L14 ApnaStaff "On-device data, no account"; ML:L15 Dartrack "On-device"; ML:L16 AttendAssist "offline web tracker".
- ML:L80 Fleetio Go "offline" forms.
- ML:L421 M9 "Offline-first storage and sync; on-device geofencing; bundled offline map tiles".
- ML:L417 M5 checklist "working offline".
- ML:L401 gap 7: "no product is offline-first and low-cloud (7.5)".
- ML:L435 D8 "device-local data; end-to-end encryption".
- ML:L287 device-local design minimises maker's exposure.
- ML:L282 driver "driver-owned view of their own record"; ML:L398 gap 4 "A driver-owned portable record ... no portable verified work history ... across employers"; ML:L432 D5.
- ML:L415 M3 driver sees the same record the employer sees (two devices must agree).
- ML:L460 Q7: device-local option "weakens server-side spoof detection and cross-household cohorts".
- ML:L130 GPS trace gaps; ML:L127 trip segmentation (data volume sources); no ML line gives record sizes, sampling rates or storage figures (not found in the file).
- ML:L302 Geofabrik extract sizes (map data, see L11): Pakistan 151 MB.
- ML:L282 "deletion by default after a short period"; ML:L423 M11 retention limit.

### (2) Problem lines
M9 (ML:L421), M3 (ML:L415) sync part, D5 (ML:L432), D8 (ML:L435), gap 4, gap 7 (ML:L398, L401). Q7 (ML:L460).

### (3) Generic scope words
Local-first software (CRDTs, operation logs, conflict resolution, eventual consistency); embedded databases and storage layouts; time-series compaction (delta encoding, downsampling, simplification of GPS tracks, columnar/segment formats); retention and tiering; encrypted backup and device migration; sync protocols and bandwidth.

---

## L11 Offline maps, tiles, routing / map matching

### (1) Use-case scope facts
- ML:L299 "Global OSM road network estimated more than 80% complete with large variation"; country figures for Pakistan UNV.
- ML:L300 Punjab (India) quality study; "under 20% building-footprint completeness in 9,163 cities".
- ML:L301 "expect weak house-number data, so use pinned coordinates (home, office, school) instead of address geocoding" (UNV on coverage).
- ML:L302 Geofabrik: "Pakistan 151 MB, GCC States 247 MB, India 1.6 GB".
- ML:L307 OSRM: `match` service; planet "~123 GiB runtime RAM". ML:L308 Valhalla (MIT; Meili map-matching "tiled graph, small footprint, offline use"). ML:L309 GraphHopper; ML:L310 Barefoot (Java HMM); ML:L311 Nominatim "min 2 GB RAM"; ML:L312 Photon; ML:L314 OpenMapTiles (CC-BY attribution); ML:L315 PMTiles (ODbL; "pmtiles extract cuts a country"); ML:L316 MapLibre Native (offline packs; PMTiles not offline).
- ML:L318 sizing estimate (UNV): "Pakistan or GCC under 1 GiB. An 8-16 GB VPS should host OSRM or Valhalla plus Photon for one country; test before committing."
- ML:L321 Rust crates: `osmpbf`, `rstar`, `h3o`, `fast_paths`, `routx`, `osm4routing`, `valhalla` (needs C++), Ferrostar.
- ML:L331-337 cost table: Google Maps Platform free caps; "Mobile Maps SDK loads unlimited and free"; Mapbox 25K MAU free; HERE 30K; TomTom 50K tiles/day; self-hosted Hetzner "from EUR 5.49-5.99/month".
- ML:L339 cost conclusion: "Real cost drivers are server-side map-matching/Roads calls (Pro SKUs, $10/1K after 5K)"; "the product mostly needs trace recording, geofence checks and a live map rather than turn-by-turn routing, much of it needs no routing API at all (analysis)".
- ML:L388 best-found: MapLibre Native with bundled country PMTiles/MBTiles; Valhalla and Photon on a EUR 10-20 VPS "only if server-side matching is needed".
- ML:L131 OSM `amenity=fuel` geofences; coverage uneven.
- ML:L120/L144 route padding "GPS trace vs shortest route" needs routing/matching.
- ML:L173 per-road-segment speed profiles (road data needed for plausibility, see L02).
- ML:L464 Q11 "free-tier Google/Mapbox setup acceptable at start, or must the first release be free of commercial map APIs?"

### (2) Problem lines
M4 map part (ML:L416), M9 tiles part (ML:L421), D8 Valhalla/Photon part (ML:L435). Q11 (ML:L464). Gap 7 OSM part (ML:L401).

### (3) Generic scope words
Geospatial data sources and licensing (OSM, ODbL attribution); vector tile formats and offline packaging; spatial indexing (R-tree, hex grids); map matching (HMM, Viterbi) and shortest-path routing (contraction hierarchies); geocoding vs pinned coordinates; map data quality and extraction sizes.

---

## L12 A small server for 10k-30k users: tenancy, hosting, backups, operations

### (1) Use-case scope facts
- ML:L337 self-hosted one country: "Hetzner shared cloud from EUR 5.49-5.99/month (official)"; CX33 (8 GB) ~EUR 8.49, CX43 (16 GB) ~EUR 15.99 (UNV, June 2026 rise); "add a few euros a month for object storage/CDN".
- ML:L318 "An 8-16 GB VPS should host OSRM or Valhalla plus Photon for one country; test before committing."
- ML:L307 OSRM planet "~123 GiB runtime RAM"; ML:L311 Nominatim planet "128 GB+ RAM and ~1 TB NVMe"; ML:L312 Photon planet ~95 GB.
- ML:L170 Play Integrity quota "10,000 requests/day per Cloud project; apps distributed outside Play cannot raise it".
- ML:L173 server-side plausibility "runs entirely on one's own server, no paid API".
- ML:L381 "server-side behavioural checks run on one's own Rust server".
- ML:L397 gap 3, ML:L428 D1 cross-household cohorts "needs a peer pool" (needs shared server state).
- ML:L398 gap 4 portable record across employers.
- ML:L287 maker's cloud storing location makes maker "at least a processor".
- ML:L435 D8 "end-to-end encryption" and device-local data.
- ML:L460 Q7 "is a vendor server acceptable at all?"
- ML:L72/L75/L73 competitor per-vehicle price points (Samsara ~$27-33/vehicle/month; Fleetio ~$4-10/vehicle/month, ML:L80) as the market cost reference; ML:L99 "all are priced and designed for fleets".
- ML:L458 Q5 buyer = employer subscription.
- No ML line gives user counts, request rates, tenancy or backup facts (not found in the file); the 10k-30k figure is PT:L83 only.

### (2) Problem lines
D1 server part (ML:L428), D8 (ML:L435). Q5 buyer (ML:L458), Q7 (ML:L460). Gap 3 and gap 4 (ML:L397-398).

### (3) Generic scope words
Capacity planning for small multi-tenant services; hosting options and cost per user; database and object storage choices at small scale; backup, restore and disaster recovery; observability and on-call for one-person operations; rate limiting, abuse and tenant isolation; deployment and upgrade strategy.

---

## L13 Notifications without Google push

### (1) Use-case scope facts
- ML:L30 Drivers4Me "notifications at trip start/stop/end".
- ML:L72 etc.: no ML line describes push delivery mechanisms or alternatives (not found in the file).
- ML:L273 Play policy requires "a persistent notification" (on-device, for the monitored person); a local notification need.
- ML:L91 Life360 battery-optimisation advice (background delivery depends on OS permission).
- ML:L103 Uber "progress in an Opportunities tab; promo earnings itemised" (in-app display, not push).
- ML:L420 M8 flags go to employer; PT:L84 A8 requires the driver to be notified with evidence after deduction (the delivery need).
- ML:L14 salary slips "shared over WhatsApp"; ML:L389/L434 "WhatsApp payslips" (an out-of-app channel competitors use).
- ML:L36 Best Safe Driver: "WhatsApp booking".
- ML:L434 D7 document-expiry reminders (scheduled local reminders); ML:L15 Dartrack expiry deadlines; ML:L22 DriversLOG document-expiry alerts.
- ML:L89 Life360 crash/SOS alerts (urgent delivery to other persons).
- ML:L59-60 tracker alerts (geofence, tamper, anti-tow) go to the owner's phone.

### (2) Problem lines
M8 (ML:L420) notice part, M3 (ML:L415) part, D7 reminders (ML:L434), L7 (ML:L447). No Q id names notifications.

### (3) Generic scope words
Mobile notification delivery (platform push services, long-lived connections, polling, local scheduled alerts); delivery guarantees and latency vs battery; app-to-app and out-of-band channels (messaging, SMS, email); urgent vs routine alerts; notification permissions and OEM restrictions.

---

## L14 Money movement in Pakistan (wallets, bank rails, licensing)

### (1) Use-case scope facts
- ML:L42 HaazirPK referral "PKR 500 via Easypaisa/JazzCash" (wallet rails used in Pakistan by a household-staff app).
- ML:L123 "Pakistani and Indian household drivers mostly pay cash or use PSO/bank cards".
- ML:L444 L4 "Fuel-card or bank-statement import (PSO and similar)"; "availability UNVERIFIED".
- ML:L386 "Keeps the app maker out of holding or paying out money (analysis: avoids payment-licensing exposure)".
- ML:L458 Q5 "does the app handle money at all (analysis: out-of-app fulfilment avoids licensing)?"
- ML:L207 Motive reward payment: "instant payout to a Motive Card" vs "Motive does not issue prepaid cards".
- ML:L239 "Azuga fleets fund emailed gift or cash cards".
- ML:L43 Saudi WPS; ML:L44 UAE WPS (WPS rails, Gulf not Pakistan); ML:L445 L5.
- ML:L454 Q1 "Pakistan, India, UAE and Saudi differ on data law, domestic-worker law and payment rails (6.4, 6.5)".
- ML:L74 Geotab Vitality "160+ brand rewards" (voucher fulfilment).
- ML:L29/L33 DriveU/Zofeur "prepaid wallet" / driver wallet in on-demand services (ML:L30 Drivers4Me "prepaid wallet").
- No ML line describes State Bank of Pakistan rules, e-money licensing, Raast, or wallet APIs (not found in the file).

### (2) Problem lines
L4 (ML:L444), L5 (ML:L445), M10 payout part (ML:L422), D7 (ML:L434). Q1 payment-rails part (ML:L454), Q5 (ML:L458).

### (3) Generic scope words
Retail payment systems and e-money regulation; mobile wallets, bank transfer rails and instant-payment schemes; payment-service-provider integration and settlement; KYC/AML obligations and licensing triggers; custody vs instruction-only models; reconciliation and failed-payment handling; Pakistan named here as a law domain.

---

## L15 Identity, keys, encryption, authentication

### (1) Use-case scope facts
- ML:L14 ApnaStaff "no account"; ML:L15/L16 on-device, no login.
- ML:L41 Tasdeeq: employers check "a worker's CNIC against police records"; ML:L31 Indian Drivers: "checks previous employers, fingerprints, police records"; ML:L30 Drivers4Me "driver photo/name/licence shown".
- ML:L21 DriverLog+ "owners ... activate drivers" (employer-driver link).
- ML:L172 App Attest/DeviceCheck hardware-backed keys; ML:L170 Play Integrity.
- ML:L104 Uber ID check (identity at session start); ML:L376 "Stops handing the phone or job to someone else".
- ML:L195 "Phone left behind / handed over".
- ML:L282 "Gulf pattern of employers confiscating phones" (ML:L400) and "workers keep identity documents" (ML:L277) : device and document control.
- ML:L287 "device-local or end-to-end-encrypted design with no maker access"; ML:L435 D8 "end-to-end encryption".
- ML:L432 D5 "verified attendance, reward tier, employer references" portable record across employers (needs identity continuity and signed records).
- ML:L428 D1 anonymised cohorts (needs pseudonymous identity).
- ML:L421 M9; ML:L460 Q7.
- ML:L132 "bound to fix" signed binding of photo to location/time.
- ML:L173/ML:L158 device-sharing graph links (Grab graph networks) detect multi-account devices.
- No ML line states key-management, login or encryption-algorithm facts (not found in the file).

### (2) Problem lines
D1 identity part (ML:L428), D5 (ML:L432), D8 e2e part (ML:L435), M7 attestation part (ML:L419), M6 binding part (ML:L418). Q3 (ML:L456), Q7 (ML:L460).

### (3) Generic scope words
Authentication and account recovery without passwords; public-key cryptography, key storage in hardware-backed keystores; end-to-end encryption and key exchange between two parties; digital signatures and verifiable records; pseudonymous identity and unlinkability; device binding and session management.

---

## L16 Overall Rust module/crate architecture

### (1) Use-case scope facts
- ML:L321 Rust ecosystem crates (`osmpbf`, `rstar`, `h3o`, `geo` UNV, `valhalla` needing C++, `fast_paths`, `routx`, `osm4routing`, Ferrostar UNV).
- ML:L381 server-side checks "on one's own Rust server" (a Rust server component exists in ML's best-found design).
- ML:L435 D8 low-cloud architecture; ML:L421 M9 offline-first; ML:L401 gap 7.
- ML:L389/L377/L388/L386/L376 best-found rows list the capability set the modules would cover: geofence, identity, SOP, trip tracking, fuel, OCR, anti-spoof, anti-phone-left-behind, scoring, rewards, funding, privacy, offline maps, wage record (ML:L373-389).
- ML:L367 "no single row is filled across attendance, SOP, fuel reconciliation, anti-spoofing and rewards".
- ML:L406 "Priorities reflect the evidence only; this is not a design."
- ML:L317-318, L339 self-hosting sizing (see L12).
- ML:L438-448 Later list (hardware, GNSS, bank import, rails, OCR, SOS, trip share) as future extension points: L1-L8.
- ML:L431 D4, ML:L441-442 L1/L2: hardware may attach later (PT:L80 A4 same).

### (2) Problem lines
All M1-M11, D1-D9 and L1-L8 as the capability set (ML:L410-448); no single id. Q7 (ML:L460) for server-or-not.

### (3) Generic scope words
Software architecture for large Rust systems (workspaces, crate boundaries, layering, dependency direction); domain-driven module decomposition; ports/adapters and plug-in extension points; shared core with platform adapters; testing and versioning of internal interfaces; error and data-contract conventions.

---

## Domains the source implies that are not in the list

1. Vehicle-hardware integration (BLE beacon, OBD dongle, tank sensors, plug-in trackers): ML:L85, L124-125, L431, L441-442, L457 (Q4). Partly in L02/L03; a separate hardware interface domain has no L-number.
2. Driver vetting / background checks and government rails: ML:L41 Tasdeeq, ML:L43-44 Musaned/MOHRE, ML:L445 (L5), ML:L31.
3. Driver-owned portable work record / reputation across employers: ML:L398 gap 4, ML:L432 D5.
4. Employer acquisition, pricing, buyer model, billing of the subscription: ML:L458 Q5, ML:L72-80 competitor prices, ML:L99.
5. Localisation and language/script handling (Urdu, English, Arabic; receipt OCR, consent text): ML:L461 Q8, ML:L126, L380, L401, L446.
6. Safe-driving scoring / driving behaviour (harsh braking, speed, phone use): ML:L72-78, L88, L215-219, L429; no M/D id, only D2 difficulty-adjustment.
7. Coaching and employer conversation prompts: ML:L221, L436 D9.
8. Distribution, store policy and release channel: ML:L273, L402 (partly L08).
9. Safety and SOS / crash detection: ML:L89, L447 L7.
10. Trip sharing for passengers / school runs: ML:L30, L33, L448 L8.
11. Document management (visa, ID, licence, contract expiry; end-of-service): ML:L15, L22, L25, L434.
12. Domestic-worker labour-law rules engine (hours, rest, leave) distinct from payroll and SOP: ML:L277-281, L400.
13. Fairness/appeal/dispute and automated-decision rights: ML:L256, L420 M8, L462 Q9, L376.
14. Testing and field evidence on devices (all UNV items flagged "test first"): ML:L175, L443, L471.

## Overlaps (fact belongs to two or more domains)

- Selfie at duty start: L04 and L02 (anti-handover) and L08 (biometric consent): ML:L104, L376, L431, L253.
- Receipt/odometer photo "in-app camera only, bound to fix": L03, L02, L15: ML:L132, L139.
- Play Integrity / App Attest: L02, L09, L12 (quota) and L15: ML:L170-172.
- Off-duty tracking limits and rest days: L01, L05, L08: ML:L96-97, L254, L282.
- Flag-then-explain / no automatic penalties / deductions: L02, L06, L07, L08: ML:L420, L462, L180, L256.
- Device-local, e2e design: L08, L10, L12, L15: ML:L287, L435, L460.
- Offline maps and OSM fuel stations: L11 and L03: ML:L131, L316.
- Trajectory plausibility with road speed profiles: L02 and L11: ML:L173, L308.
- Hours/overtime rule data (UAE, Saudi, Punjab): L05 and L08 (law): ML:L277-280.
- Wage evidence in the driver's view of the record: L05, L06, L10: ML:L282, L415, L398.
- Reward payout funded by employer: L06, L07, L14: ML:L239, L386, L422, L458.
- Cross-household cohorts: L07, L12, L15, L08 (consent): ML:L397, L428, L459, L460.
- Geofence OS limits and iOS/Android differences: L01 and L09: ML:L324-325, L455.
- Phone-left-behind / BLE beacon: L01, L02: ML:L85, L195, L431.
- Document-expiry reminders: L05/L13 (delivery) and "document management" (implied): ML:L15, L22, L434.
- Play monitoring policy: L08 and L09/distribution: ML:L273, L402.
- Notification to driver after deduction (PT:L84): L06 and L13.

DONE
