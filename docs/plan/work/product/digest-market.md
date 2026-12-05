# Digest: docs/research/market-landscape.md (472 lines)

Line numbers (L) refer to the source file. Facts only. "UNV" = the file marks it UNVERIFIED. Research date 2026-12-05 (L3). File is web research only, no design or code; legal points are research notes, not legal advice (L250).

## 1. Headings and line ranges
- Title / intro / section list: L1-5
- 1 Direct competitors L9-44: 1.1 household-staff ledgers L13-18; 1.2 driver-duty apps L20-25; 1.3 driver-on-demand L27-38; 1.4 hiring/vetting/government rails L40-44
- 2 Adjacent products L48-108: 2.1 regional hardware trackers L52-69; 2.2 fleet telematics L71-80; 2.3 mileage loggers L82-85; 2.4 Life360 L87-91; 2.5 geofence time clocks L93-99; 2.6 ride-hailing driver apps L101-108
- 3 Fuel and mileage fraud L112-146: 3.1 patterns L114-120; 3.2 detection L122-127; 3.3 what a phone alone can do + table L129-146
- 4 Location spoofing L150-197: 4.1 methods L152-165; 4.2 detection L167-175; 4.3 ride-hailing practice L177-182; method/detection table L184-195; takeaway L197
- 5 Incentives and competition L201-244: 5.1 existing features L205-212; 5.2 evidence it works L214-225; 5.3 backfire L227-236; 5.4 employer-funded structure L238-244
- 6 Acceptance, ethics, law L248-292: 6.1 backlash L252-257; 6.2 monitoring research L259-261; 6.3 consent patterns + Play policy L263-273; 6.4 legal status of domestic drivers L275-282; 6.5 location-tracking law L284-292
- 7 Offline-first / low-cloud L296-339: 7.1 OSM quality L298-302; 7.2 self-hostable components L304-318; 7.3 Rust crates L320-321; 7.4 geofencing and battery L323-326; 7.5 cost comparison L328-339
- 8 Feature matrix L343-367
- 9 Best implementation per capability L371-389
- 10 Gaps L393-402
- 11 Recommended feature set L406-448: 11.1 Must-have M1-M11 L410-423; 11.2 Differentiators D1-D9 L425-436; 11.3 Later L1-L8 L438-448
- 12 Open questions L452-464
- Appendix: confidence and caveats L468-471

## 2. Competitors and analogues
Verdict: the category "employer monitors own private driver" is thin; no product combines geofenced attendance, SOP, live trips, fuel reconciliation with anti-spoof, and employer-funded incentives for a household (L11). Gap statement L99, L395-402.

### 2.1 Household-staff ledgers (no location) L13-18
- ApnaStaff (India): attendance, auto salary net of absences/advances, WhatsApp slips; on-device, free. Applies: payroll/advances ledger. L14
- Dartrack (Gulf; 45 languages): attendance, overtime, rest-hour check, visa/ID/contract deadlines, payslips, end-of-service estimate; free 1 staff, $4.99/mo. Applies: Gulf legal record, document expiry. L15
- AttendAssist L16; Househelp L17 (not a published app); HouseRoster (mobile apps UNV) L18.

### 2.2 Driver-duty apps L20-25
- DriverLog+ (likely Malaysia): owner-to-driver framing, owner approves leave; no GPS/fuel. L21
- DriversLOG Mobile (UAE): duty start/end, fuel receipts with photos, vehicle handover, document expiry. L22
- TBDriver: geo-verified attendance, trips, inspection checklists with photos, fuel/toll receipts, SOS; fleet-oriented. L23
- PagarBook (India): selfie/face + GPS attendance, Geo live location; ~Rs 499/staff/year (UNV). L24
- Drivvo: cost manager, free tier. L25

### 2.3 Driver-on-demand L27-38
DriveU L29, Drivers4Me (verified driver profile, live map, SOS, trip notifications) L30, Driveronhire/Indian Drivers/UDrivo L31, Driver Sab (UNV) L32, Zofeur (UAE; trip share, ratings, complaints on per-minute overruns) L33, The Driver UAE (UNV) L34, OneClickDrive L35, Best Safe Driver L36, Wheely (UNV) L37. Pakistan: no driver-for-own-car app; hiring informal (OLX) L38. Role: show owner trust expectations, not monitoring.

### 2.4 Hiring/government rails L40-44
- Tasdeeq (Pakistan): CNIC police-record check; ~21.8k registered workers. L41
- HaazirPK: marketplace, PKR 500 referral via Easypaisa/JazzCash. L42
- Saudi Musaned + Wage Protection Service (extension to all domestic workers Jan 2026 reported by Okaz, unconfirmed). L43
- UAE MOHRE domestic WPS lists "Private Driver" as optionally covered. L44

### 2.5 Hardware trackers L52-69
Pakistan: TPL Trakker (market leader; geofence/NoGo, SOS; outage complaints; PKR 15-35k + subscription UNV) L54; Zong Smart Car (possibly dormant, UNV) L55; others L56. India: JioMotive (Rs 2,999, ~Rs 599/yr, Jio SIM only) L59; Trak N Tell (engine-cut, tamper) L60; Mappls gadgets L61; Fleetx (fuel AI cross-checks GPS, tank sensor, fuel card), LocoNav L62. Gulf: du Smart Car AED 99/mo L65; UAE generic imports L66; Saudi commercial trackers tied to Wasl, CST approval, no consumer mandate L67. Takeaway: none ties data to a named employee's attendance/tasks/pay L69.

### 2.6 Fleet telematics L71-80
- Samsara: scores, anonymisable peer leaderboard, "Difficulty" score for factors outside driver control (fairness design to copy), weekly reset, Driver Cup; needs hardware. L72
- Motive: driver app alone is only a logbook; Driver Rewards (2026). L73, L207
- Geotab / Vitality: rewards incl. checklist/DVIR compliance (analogous to SOP completion). L74
- Verizon Connect L75; Webfleet L76; Teletrac Navman L77; Azuga (gift cards) L78; Lytx (recognition vs gamification) L79.
- Fleetio Go: hardware-free inspections, fuel logs, offline, ~$4-10/vehicle; transferable checklist and fuel-log model. L80

### 2.7 Mileage loggers L82-85
MileIQ L83; Everlance L84; Driversnote (auto trip detection; optional iBeacon binds trips to a car) L85.

### 2.8 Life360 L87-91
Drive detection >=0.5 mi and >15 mph L88; crash detection needs >=25 mph, always-on location L89; place alerts, ~15 m accuracy, overlapping places cause wrong alerts L90; background location ~10% battery cost, Android battery-optimisation advice L91.

### 2.9 Geofence time clocks L93-99
Jibble (face checks vs buddy punching) L94; Connecteam (geofence ~$49 tier) L95; QuickBooks Time (default 100 m up to 1,000 m; off-clock location never shown to employer; privacy pattern to copy) L96; Homebase (snapshot only at clock events) L97; India: SalaryBox, Keka, Zoho People, ubiAttendance L98. Gap: none targets a household with 1-2 drivers L99.

### 2.10 Ride-hailing driver apps L101-108
Uber Pro tiers (quality-gated, immediate loss on breach) L102; Quests L103; Uber Real-Time ID Check selfie; nearly half of 150 Indian drivers reported selfie lockouts L104; inDrive/SHIELD L105; Careem Captain L106; Ola random selfies L107; Bolt, Swvl L108.

## 3. Country, legal, labour, privacy findings
(Primary sources for ICO, UAE legislation, MoHRE, ILO NORMLEX were not fetchable; claims rest on search excerpts or law-firm summaries: L250.)

### Cross-cutting
- Google Play Stalkerware/Monitoring policy: requires `isMonitoringTool` flag (`child_monitoring` or `enterprise_management`), persistent notification, unique icon, listing disclosure; bars tracking other adults "even with their knowledge and permission". Whether a household employer fits enterprise_management: UNV/analysis. Suggested design: transparent, driver-installed, consented, persistent notification, duty toggle; seek Play clarification before launch. L273, L402
- Household exemption (structural question, analysis): UK ICO says its monitoring guidance applies to household visiting workers (nanny, gardener) incl. work-vehicle tracking; expects prior notice, necessity/proportionality, DPIA. ICO: CCTV of nanny is not purely household. CJEU Rynes read household exemption narrowly. Status: search-indexed text, analysis. L285
- Employer vs app maker: where exemption fails the employer is controller; vendor with cloud location data is at least processor, controller if it uses data for own purposes; device-local/E2E design minimises vendor exposure. UNV as legal conclusion. L287
- ILO C189: privacy in living conditions (Art. 6), keep identity/travel documents (Art. 9); ratification by the four countries UNV. L281
- Kafala context: passports taken, phones confiscated and communication restricted (HRW). Verified via HRW/Migrant-Rights links. L276
- Backlash precedents: Amazon/Netradyne cameras L253; US ELD mandate (Seventh Circuit rejected challenge; reduced-precision personal-conveyance location) L254; Teamsters/UPS camera ban L255; Amsterdam Court of Appeal 2023 on Uber/Ola GDPR automated decisions L256; HRW on Saudi personal drivers (18-hour days, no day off, all seven reported wage problems) L257.
- Monitoring research: Ravid 2023 meta-analysis, no performance gain, higher stress L260; Thiel HBR 2022, monitored people break rules more; recommends transparency and employee input L261.
- Analysis (not sourced): drivers have little power to refuse, so ethical/reputational/store risk higher; differentiators: duty-only tracking with visible indicator, driver-owned record, no tracking on rest days, no camera/mic, deletion by default. L282

### Per country
| Country | Constraint | Certainty | L |
|---|---|---|---|
| UAE labour | Decree-Law 9/2022 in force 15 Dec 2022; chauffeur/personal driver is one of 19 domestic occupations; workers keep ID documents; rest at least 12 h incl. 8 consecutive plus weekly paid rest day; amended by Decree-Law 21/2023; article numbers and any phone/monitoring provision | Press/NGO verified; official text not fetched; articles UNV | L277 |
| UAE data | PDPL Decree-Law 45/2021 in force 2 Jan 2022, enforcement awaits executive regulations (not issued mid-2026); AI and Data Authority approved June 2026; Art. 2 excludes only own data for personal purposes so household tracking likely in scope; no legitimate-interests ground, consent may carry weight; DIFC/ADGM separate | In-force facts verified; scope conclusion UNV/analysis | L291 |
| UAE rails | MOHRE WPS lists Private Driver optional; MOHRE-e& money Aug 2025 | Verified (guide not fetchable) | L44 |
| Saudi labour | Domestic Workers Regulation (33 arts) issued 2 Oct 2023, effective 21 Sep 2024; includes private driver; max 10 h/day (Art. 10); min hiring age 21; 2021 labour reform excluded domestic workers (3.7M, drivers ~55%) | Verified via NGO/official PDF link | L278 |
| Saudi data | PDPL in force 14 Sep 2023, enforceable 14 Sep 2024, regulator SDAIA; Art. 2(2) personal/family-use exclusion limited to family/limited social circle, excludes professional use; monitoring paid employee probably not exempt; vendor upload may count as sharing | Law dates verified; application UNV/analysis | L292 |
| Saudi rails | Musaned; WPS from 1 Jul 2024 new contracts; all domestic workers from Jan 2026 reported only by Okaz | Extension unconfirmed | L43 |
| Saudi trackers | Mandatory only for regulated commercial transport (Wasl, CST approval); no consumer mandate found | Verified (vendor/blog sources) | L67 |
| India labour | No comprehensive central domestic-worker law; committee recommended against separate law; left to states | Verified (press) | L279 |
| India data | DPDP Act 2023; Rules notified 13-14 Nov 2025; most obligations ~13 May 2027; s.3(c)(i) excludes personal/domestic purpose; whether a paid driver is "domestic purpose" untested; household may be exempt, app-maker company is not; s.7(i) employment/employer-loss ground not a blanket licence; SPDI Rules apply to body corporate (analysis) | Dates verified; exemption scope UNV | L289 |
| Pakistan labour | Punjab Domestic Workers Act 2019: 8 h/day, 48 h/week, max 56 with OT, weekly rest day; driving covered per non-official guide (statute text UNV); Punjab Rules 2025 and ILO model-contract pilot; ICT Act Oct 2022 similar, driver coverage UNV | Partly UNV | L280 |
| Pakistan data | No comprehensive data protection law; PDP Bill reportedly cabinet-approved, not enacted, reports conflict; PECA 2016 (s.16, s.24) criminal law; covert tracking exposure UNV, so use transparent consented tracking | UNV | L290 |
| Pakistan rails | Tasdeeq, HaazirPK; no driver-management app | Verified | L38, L41-42 |
| Pakistan/India fuel | Pump short-fuelling by electronic chips (India 2017, 2026; Islamabad Nov 2026 sealed six pumps) | Verified (press) | L117 |

Gap noted: no fleet privacy mode is designed around domestic-worker law (UAE 12 h rest, Saudi 10 h cap, Punjab 8 h) or the Gulf phone-confiscation pattern. L400

## 4. Technical findings

### Maps, tiles, routing (7.1-7.5, L298-339)
- OSM: global road network >80% complete, uneven (U-shaped vs density); country figures for India/Pakistan/Saudi/UAE UNV; no study of OSM address coverage found (UNV), so use pinned coordinates not address geocoding. L299-301
- Geofabrik extracts: Pakistan 151 MB, GCC 247 MB (Saudi and UAE not separate), India 1.6 GB. L302
- Self-host table L306-316: OSRM (BSD-2; planet ~123 GiB RAM, match service) L307; Valhalla (MIT; small footprint; Meili map-matching) L308; GraphHopper (Apache-2.0) L309; Barefoot L310; Nominatim (GPL UNV; planet 128 GB+ RAM, ~1 TB) L311; Photon (Apache UNV; country extracts) L312; Pelias unchecked L313; OpenMapTiles (BSD code, CC-BY schema; attribution) L314; Protomaps PMTiles (ODbL; country extract via `pmtiles extract`) L315; MapLibre Native (BSD UNV; PMTiles sources do not support offline packs/caching, bundle a local file) L316.
- Sizing (extrapolation, UNV): India OSRM ~3-4 GiB RAM, ~11 GB peak at extract; Pakistan/GCC under 1 GiB; 8-16 GB VPS can host OSRM or Valhalla plus Photon for one country; test first. L318
- Rust crates: osmpbf, rstar, h3o, geo (UNV), valhalla (cxx, needs C++ libs), fast_paths, routx, osm4routing, Ferrostar (UNV). L321
- Cost table L331-337: Google Maps Platform since 1 Mar 2025 per-SKU free caps (Essentials 10K, Pro 5K, Enterprise 1K), $200 credit gone, Mobile Maps SDK loads free; India pricing 70K/35K/7K needs India billing address; Mapbox 25K MAU mobile; HERE 30K/month; TomTom 50K tiles/day; Mappls pricing UNV; self-host Hetzner EUR 5.49-5.99 (official), CX33/CX43 prices third-party UNV. Conclusion (analysis): household volume likely stays inside free tiers; real cost is server-side map-matching/Roads (Pro $10/1K after 5K); EUR 10-20 VPS removes per-call exposure; product mostly needs trace recording, geofence checks, live map, so little routing API needed. L339
- Attribution duties: ODbL / OpenMapTiles. L339

### Location accuracy / GPS distance
- Informal tests: ~1-3% distance error, GPS tends to over-report, low sampling under-reports corners; UNV for dense South Asian cities; gaps are themselves a flag signal. L130
- Life360 ~15 m stated accuracy L90. Fuel-station dwell detection via OSM `amenity=fuel`; OSM fuel coverage uneven (UNV), let employer add stations. L131

### Geofencing and battery L323-326
Android: 100 geofences/app, min radius ~100 m; Google advises ~5 min responsiveness, BALANCED/LOW power in background; Android 8+ background throttling. iOS: 20 regions (CLMonitor same, UNV), workaround swap nearby regions. Implication: household needs few geofences, limits do not bind; alert latency minutes so record GPS fix time not alert time. L326

### Fake-GPS methods L152-165
Android: mock-location app no root (Lockito) L154; root + LSPosed Hide Mock Location (hooks isMock etc., Android 6-16) L155; system-wide Xposed (AnyDoor) L156; virtual-space apps L157; emulators/device farms L158; Grab/Indonesian grey-market apps L159. iOS: desktop developer-path tools, need Developer Mode and USB L162; hardware dongles register as external GPS accessory L163; jailbreak tweaks L164; organised resale case (UNV) L165.

### Fake-GPS detection L167-175, table L184-195
- Android `Location.isMock()` (API 31; LocationCompat for older); trivially hooked on rooted devices. L168
- Installed mock-app checks: package visibility filtered since Android 11; QUERY_ALL_PACKAGES Play-restricted; renaming evades. L169
- iOS `CLLocation.sourceInformation` (iOS 15+): `isSimulatedBySoftware`, `isProducedByAccessory`; unstable vs some tools (anecdotal); accessory flag reportedly misses unplugged dongles; jailbreak hooking UNV. L171
- Server-side trajectory plausibility (Uber patent US11777954: speed limits, teleport, >~5 g, IMU/barometer correlation, per-segment speed profiles); runs on own server, no API fee. L173
- Wi-Fi/cell cross-check: Android 9+ foreground 4 scans/2 min, background 1/30 min; iOS no public Wi-Fi scan API; OpenCelliD CC BY-SA, uneven. L174
- Raw GNSS (`GnssMeasurement`): targets RF spoofing, experimental, rare for drivers; "fix with no matching satellite stream" inference UNV and worth testing. L175
- Takeaway: no client flag survives root/jailbreak; Grab, Gojek, Uber rely on server-side behaviour plus device intelligence. L197
- Practice: Uber flag then human review, "no account deactivated automatically", up to 2 warnings, appeal L180; Gojek warn then remove bonuses L179; Grab Anti Tuyul, bans L178; Swiggy/inDrive use SHIELD L105, L182.

### Device attestation L170-172
- Play Integrity: SafetyNet shut down Jan 2025; since May 2025 Android 13+ verdicts need hardware-backed signals; MEETS_STRONG_INTEGRITY needs patch within a year; rooted devices at most MEETS_BASIC; default quota 10,000 requests/day per Cloud project, apps distributed outside Play cannot raise it; Play Integrity Fix modules say device-level passes mostly impossible on Android 13+ with unlocked bootloader; leaked-keybox bypass UNV; budget phones with old patches fail STRONG, so MEETS_DEVICE_INTEGRITY is the realistic bar. L170
- iOS App Attest/DeviceCheck: hardware-backed iOS 14+; ~0.23% of legitimate devices unsupported; jailbroken devices can intercept calls (vendor claim). L172

### OBD / ELM327 L125
Standard PIDs: 0x2F fuel tank level, 0x10 MAF, 0x5E fuel rate, 0x31 distance since cleared, 0xA6 odometer; CARB odometer since MY2019 (South Asian/Gulf cars may not comply, UNV); support varies by car (2018 Passat returned nothing for 0x2F/0xA6); GM odometer needs manufacturer PIDs; fuel from MAF ~0.33 x MAF L/h closed loop only; some cars lack MAF. ELM327 dongles: India ~Rs 340-900; Pakistan ~Rs 1,600-3,000 (secondary, UNV); clone quality varies; classic-Bluetooth clones may not pair with iOS (UNV); driver can unplug it.

### BLE beacons L85, L127, L195
Driversnote optional iBeacon in the car, free with yearly plan; proves phone is in vehicle; answers "phone left behind" along with periodic selfie (Grab); needs cheap beacon, selfies add friction.

### Fuel sensors L124
Omnicomm LLS 99.2-99.5% (vendor claims); uncompensated capacitive sensors up to 30% error; Teltonika UL202 ultrasonic +-0.5% when mounted well; Escort TD-BLE 1%; drain detection by user-set rate-of-change thresholds; Zong/Wateen fuel bundles; only reliable siphoning detectors, need professional install. Phone-only cannot see siphoning while parked (low feasibility) L135, L142.

### Fuel fraud detection (phone-only) L122-146
- Fraud patterns: fake receipts L115; card/cash with no fuel delivered via pump collusion (genuine receipt; matters most for household drivers) L116; pump short-fuelling is a confounder, moderate shortfalls ambiguous L117; siphoning/jerrycans (fill > free tank space) L118; odometer tampering (CARS24 ~20% claim; no documented household-driver cases, UNV; photo alteration likelier) L119; route padding/personal use (no South Asia study, UNV) L120.
- Fleet precedent: Comdata, Samsara (+-100 m, +-10 min) , Motive tank-size estimate false flags, Geotab L123. Household drivers mostly pay cash or bank/PSO cards without telematics API, so the app must rebuild the match from phone GPS at receipt time vs station location. L123
- Fleetio: receipt photo, Smart Uploads, meter validation, auto-void, km/L from consecutive fills. L126
- Odometer OCR is hard (off-the-shelf OCR poor). L126
- ML Kit Text Recognition v2: offline, Latin and Devanagari, NOT Arabic/Urdu script. L126, L380
- What a phone can do L130-135: GPS distance; refuel dwell near OSM fuel objects; in-app-camera-only receipt bound to fix and station geofence (genuine receipt from colluding pump passes); odometer photo with monotonic check and delta vs GPS km; reconciliation litres vs km/expected km/L; consumption variation +-15-25% (UNV estimate), pump short-fuelling ~5%; cannot see siphoning while parked, jerrycans at real stop, or phone left behind; before/after gauge photo is partial mitigation (UNV).
- Table L137-146: fake receipt high feasibility; cash/no delivery medium; jerrycan medium-low; siphoning low; odometer medium; route padding high if location trusted; personal use medium-high unless phone left behind; pump short-fuelling shows as modest shortfall, do not blame driver.

### Push, hosting
- Push: the file contains no section on push notifications; not covered (grep of file shows none). Only Android background location limits L324 and Life360 battery note L91.
- Hosting: self-hosting on a Hetzner-class VPS EUR 10-20/month (Valhalla + Photon + PMTiles) L339; server-side plausibility runs on own Rust server L381; device-local/E2E option L287, L435. No hosting guidance beyond that.

## 5. Questions the user must answer (L452-464), all Q-numbered 1-11; no D- or M-items are phrased as questions
Count: 11 questions. The file states no explicit defaults/recommendations for any of them; hints in parentheses are the file's own evidence pointers.
- Q1 (L454): Target country first? Pakistan, India, UAE, Saudi differ on data law, domestic-worker law, payment rails (6.4, 6.5); Pakistan has thinnest competition.
- Q2 (L455): Android only or iOS too? iOS: no Wi-Fi scanning, 20 regions, weaker spoof flags; Android dominant on budget phones where Play Integrity may fail.
- Q3 (L456): Who installs/owns the phone: driver's own, or employer-supplied (stronger anti-spoof, easier consent, lockdown possible)? Changes legal analysis and Play policy fit.
- Q4 (L457): Is vehicle hardware acceptable: BLE beacon, ELM327 dongle, or professional fuel sensors? Decides how much of siphoning and "phone left behind" is solvable.
- Q5 (L458): Who is the buyer; reward budget norm; does the app handle money at all? (Analysis hint: out-of-app fulfilment avoids licensing; user already said incentives are employer-funded, not paid by the app maker.)
- Q6 (L459): Cross-household anonymised cohorts: will drivers and employers accept data feeding a shared pool? Without it competition has no peer group.
- Q7 (L460): Cloud posture: is a vendor server acceptable? Device-local/E2E minimises legal exposure but weakens server-side spoof detection and cohorts.
- Q8 (L461): Languages and scripts (Urdu, Hindi, Arabic, English)? Drives receipt OCR and consent screens (M11).
- Q9 (L462): How punitive may flags be? Evidence: coaching works, camera-style punishment backfires. Will the product ever auto-deduct pay or only flag? (M8 recommends flag only, L420.)
- Q10 (L463): Which "analysis/UNVERIFIED" legal conclusions in 6.5 (household exemption, vendor as controller, Play category) will a local lawyer confirm before launch?
- Q11 (L464): Budget for commercial map APIs: free-tier Google/Mapbox acceptable at start, or first release free of commercial map APIs? (Hint: household volume likely stays in free tiers.)
Implied dependencies: Q5 and "incentives employer-funded" restated L458; Q2 and Q3 interplay with M7 attestation L419.

## 6. Must-have list and first-release recommendations (L406-448)
Priorities reflect evidence only, "not a design" (L408).

Must-have M1-M11 (L410-423):
- M1 driver-installed phone app, visible on-duty toggle, persistent notification, tracking only in duty windows, no camera/mic tracking (L413)
- M2 place-based geofence attendance (home, office, school, employer-added): arrive, leave, no-show, record GPS fix time (L414)
- M3 driver sees same record as employer (hours, trips, overtime, advances) (L415)
- M4 automatic trip detection with live map and history (L416)
- M5 daily checklist/SOP with timestamps and photo steps, offline (L417)
- M6 fuel log: in-app camera receipt and odometer photo bound to GPS fix, time, station geofence; gallery rejected; monotonic odometer and tank-capacity validation; km/L baseline per car (L418)
- M7 baseline anti-spoof: isMock, isSimulatedBySoftware, Play Integrity device verdict, App Attest, server plausibility (L419)
- M8 flag-then-explain: flags to employer with evidence, no automatic penalties, driver can contest (L420)
- M9 offline-first storage/sync, on-device geofencing, bundled offline tiles (L421)
- M10 employer-defined reward budget and rules, individual-improvement goals, small frequent rewards, fulfilled by employer outside app (L422)
- M11 plain-language consent/data-use screen in driver's language, retention limit, deletion by default (L423)

Differentiators D1-D9 (L428-436): D1 cross-household anonymised cohorts, weekly-reset small-group leaderboards, private by default; D2 difficulty-adjusted scores; D3 fuel confidence range not accusation (with pump-fraud allowance); D4 optional BLE beacon + periodic selfie; D5 driver-owned portable record; D6 reward tiers tied to SOP-day completion; D7 wage/payroll tools (advances ledger, WhatsApp payslips, document expiry, Gulf end-of-service); D8 low-cloud architecture, E2E; D9 employer coaching prompts (weekly conversation).

Later L1-L8 (L441-448): L1 ELM327 (PID 0x2F, 0xA6); L2 in-tank sensors or plug-in tracker integration; L3 raw-GNSS spoof signal (UNV, test first); L4 fuel-card/bank import; L5 government rails (Musaned/MOHRE WPS, Tasdeeq); L6 Urdu/Arabic receipt OCR custom model; L7 crash detection/SOS; L8 rider/family trip share.

Best-implementation picks per capability (L371-389): geofence attendance = Life360 place alerts + QuickBooks off-clock rule L375; identity = randomised selfie with human (employer) fallback L376; SOP = Fleetio-style offline forms + Geotab compliance reward L377; trips = Driversnote/MileIQ detection + BLE beacon L378; fuel = Fleetio pattern + Samsara location match rebuilt from phone GPS L379; OCR = ML Kit on-device with manual fallback L380; anti-spoof layered L381; scoring = Samsara Difficulty/weekly reset/anonymised L384; reward = PNAS 2024 design L385; funding = Motive model (employer funds and fulfils, app only tracks) L386; privacy = Private Mode/Privacy Sessions with off-duty time shown as duration L387; maps = MapLibre + bundled PMTiles, Valhalla/Photon on EUR 10-20 VPS only if server-side matching needed L388; wage record = ApnaStaff/Dartrack L389.

Incentive evidence implications (L243): small sums work (~$5-16/week in PNAS); reward individual improvement not rank; keep rankings private or small group; pair feedback with human conversation; expect fading, renew rewards; tangible non-monetary rewards can beat equal cash; penalties may sustain behaviour better but carry resentment risk. Key studies: PNAS 2024 L215; Cohen & Shmueli L216; NIOSH coaching L221; eco-driving meta-analysis ~6.6% L222; Israeli parental feedback L220. Not found: no product with employer-funded rewards for single-household driver L244.

Gaps list L395-402: (1) product for the household itself, (2) cash-fuel phone-only reconciliation, (3) employer-funded incentives for single driver / cross-employer cohorts, (4) driver-owned portable record, (5) anti-spoofing at household scale, (6) consent-first monitoring for domestic workers, (7) local-language low-cloud operation, (8) Play distribution risk unaddressed.

## 7. Risks and red lines named
- Play Store stalkerware policy: bars tracking other adults even with permission; category fit unclear; seek clarification pre-launch. L273, L402
- Legal uncertainty: household exemption, vendor as controller/processor, Gulf PDPL scope, India "domestic purpose", Pakistan PECA, UAE PDPL regulations absent. L285-292
- Power imbalance / coercion: drivers little power to refuse; kafala phone confiscation; HRW abuse of Gulf personal drivers (18-hour days). L257, L276, L282
- Red-line-style design guidance (file's "analysis", L282, L413): no tracking on rest days; no camera or microphone; tracking only on duty with visible indicator; deletion by default; transparent consent; no covert tracking (Pakistan PECA risk L290).
- Surveillance backlash: Amazon/Netradyne, ATRI camera rating 2.6/10, ELD "built-in snitch", Teamsters ban, "electronic whip". L230-234, L253-255
- Punitive scoring / algorithmic management: Amsterdam ruling; Amazon penalised for events drivers did not cause; no automatic penalties (M8). L230, L256, L420
- Monitoring may raise rule-breaking and stress. L260-261
- Rank feedback can lower performance; public ranks hurt, private ranks neutral. L228-229
- Gaming/substitution (PNAS drivers shifted to hands-free); selfie false-reject lockouts (Uber India). L236, L104
- False accusation of honest driver: pump short-fuelling (~5%), consumption noise +-15-25%, Motive tank-size false flags; show ranges, treat moderate shortfalls as ambiguous. L117, L123, L134, L430
- Spoofing cannot be fully defeated client-side (root/jailbreak); Play Integrity quota 10,000/day, strong verdict fails on old budget phones; leaked keybox bypass. L170, L197
- Fuel fraud blind spots: colluding pump gives genuine receipt; siphoning while parked; phone left behind; OBD dongle unpluggable. L116, L135, L125
- Money handling: app maker should not hold or pay out rewards (payment-licensing exposure, analysis). L386, L458
- Rewards fade, novelty effect; Geotab "surveillance wearing a friendly badge" concern. L222, L235
- OCR: ML Kit lacks Arabic/Urdu; odometer OCR poor. L126, L380
- Data/map risks: OSM address coverage weak; PMTiles offline unsupported in MapLibre; ODbL attribution; Google/Mapbox free tiers could be exceeded by server-side Pro SKUs. L301, L316, L339
- Evidence quality: many figures from search summaries, vendor claims; spot-check before public use. L203, L469-471

DONE
