Deliverable: docs\architecture\adr\ADR-008-driving-telematics.md

# ADR-008: Driving telematics (how the owner learns how the driver drives)

## 1. Status

Proposed. Decided by the successor of session P38 (kind analyse, Opus, effort high; started 2026-12-05 20:23:37 +05:00 by the clock), from P38's learning record `docs\learning\P38-learning-record.md` (cited `[n]` for its resource rows and `pt n` for its "What I now hold" points 1-42) and ADR-001 to ADR-007. Not reviewed (UR-12; ORCHESTRATION §1 decision 10). Requirement prefix `TEL-`. Nothing here was run or measured (ORCHESTRATION §1 decision 1): every device behaviour is an open risk until shown on drivers' phones (ORCHESTRATION §6, "Code yields candidates; device evidence yields conclusions").

Marks: **record** (a fact in P38's record, with its row or point), **ADR-00n** (decided there), **DEF** (`docs\product\DEFINITION.md`), **choice** (a number or rule chosen here, with its reason, to be tuned with the reference drive set and the field test), **inferred** (reasoned here, not read or run).

## 2. Context

The stakeholder's words (verbatim, `archive\docs\product\work\P37\amendment.md` §1, they outrank this ADR): "Like performance metrics about driving, speed limits, speed variations that can be captured with acceleration"; "Have to stay obsessed with what an owner wants from driver, gari uska asset hai" (the car is his asset); "features should be very simple specific and unavailable convenience".

What binds this decision:

- **UR-22** (DEF:82): speed against the limit, speed variation and harsh acceleration, braking and cornering from the phone's sensors, as metrics and events. **UR-21** owner first (PR-13). **UR-10**: every flag goes to the employer, pay is cut only on the employer's confirmation. **UR-23**: the watchdog. **UR-1**: no Google Maps cloud API (so no Roads speed-limit API, record [20]).
- **DRIVE-001 to DRIVE-005** (R1) and **DRIVE-006** (later) (DEF §3.11, L570-575). **D-30** defaults (DEF:142): speeding = more than 10 km/h over the limit for 10 s; no known limit: the employer's maximum, default 100 km/h; flag margin 20 km/h; detection recall and precision at least 80 % per type; battery target 5 percentage points per 8-hour duty day; "All are employer settings or targets that P38 may revise with device evidence". **D-36**: driving metrics are not a reward input in R1.
- **A2**: the driver app is Android only; the employer app is Android and iPhone. So all capture happens on the driver's Android phone; the iPhone only shows results and receives pushes.
- **Duty and trips** (DEF MOV rows): duty starts and stops only by the driver's tap (MOV-001); a location-type foreground service samples while on duty (MOV-005); HIGH priority at about 5 s while moving (MOV-006), BALANCED every 5 minutes while stopped or waiting (MOV-007); moving/stopped transitions by the Activity Recognition Transition API, a 5-minute stop timer and a ~200 m exit check (MOV-008); trip distance filters (MOV-012); one trip-state authority (MOV-014).
- **ADR-001 D1** (detection and scoring live in the one Rust core), **D3** (`ingest(batch)`, never one call per sample), **D6** (the driver app's one `location` foreground service carries location and motion samples; "method left to P38"), **OR-5** (whether P38's rate needs HIGH_SAMPLING_RATE_SENSORS or a `health` FGS type).
- **ADR-002 D2** (append-only, signed events), **D5** (sealed location chunks at about 5 s; "Raw high-rate IMU data stays only in a short on-phone ring buffer. Derived events ... are stored as D2 events. The detection method is P38's").
- **ADR-003 D5** (HMM map matching on the phone, batch at trip end and incremental during a trip, with a 0-1 match confidence), **D6** (speed limit per matched edge, `posted` or `inferred`; "A speed-over-limit event is raised only on matched edges with match confidence above a threshold"; MAP-09), **D7** (distance = matched edge lengths).
- **ADR-004 D7** (the server watchdog runs on ingest), **R-7** (sensor upload volume depends on P38). **ADR-005 D2** (the driver's duty WebSocket carries uploads), **D5** (a severe driving event is urgent; "a trip-end driving summary ... driving score trend, minor events" are daily; "Event detection stays on the driver's phone (P38 decides the method)"). **ADR-007 D3** (records signed by the actor's device key; P38 "only adds record types", ADR-007:239).

## 3. Options considered

### 3.1 Where detection runs

| Option | Evidence | Result |
|---|---|---|
| On the driver's phone, in the Rust core, from batched samples; only events and trip summaries leave the phone | ADR-001 D1, D3; ADR-002 D5; ADR-005 D5; phone SDKs detect on the phone [18, 19] | **chosen (D1)** |
| Upload raw IMU and detect on the server | ADR-002 D5 keeps raw IMU in a ring buffer only; 50 Hz x 3 axes is about 100x the location volume (inferred); server compute per user against ADR-002 D9 and X2 | rejected |
| A third-party telematics SDK (Sentiance, Damoov) | their own cloud processing and accounts [18, 19]; A7 no third-party cloud | rejected |

### 3.2 Phone-to-car alignment

| Option | Evidence | Result |
|---|---|---|
| Gravity for the vertical, then the forward axis from straight-line acceleration and braking, sign from the GNSS speed change | the same three steps in all industry sources read [15 US9581615B2, US9128116B2; 16] (pt 11, 12) | **chosen (D3)** |
| Magnetometer north rotated onto the GNSS course | [15 US11134360B2, S] (pt 13); a car cabin makes the magnetometer unreliable (pt 6) | rejected |
| No alignment: GNSS speed and course only | works for any phone position, but 1 Hz cannot resolve a 600 ms event and ignores the stakeholder's "captured with acceleration" | kept only as the fallback while unaligned (D4) |

### 3.3 Event detection and false positives

| Option | Evidence | Result |
|---|---|---|
| Aligned accelerometer thresholds with a minimum duration and speed gate, each event confirmed by the GNSS speed or course change | phone SDK gates [19] (pt 16); GNSS speed is the most reliable longitudinal reference (pt 8) | **chosen (D4)** |
| Machine-learned filter for phone movement (as Damoov, Sentiance) | [19, 18] (pt 16, 18); needs labelled population data we do not have; PR-8 deterministic rules | rejected for R1 |
| Accelerometer plus gyroscope fusion | gyroscope stabilises against sustained acceleration (Geotab GO9, pt 12); gyro and fused sensors cost far more power than the accelerometer (pt 36); low-cost phones may lack a gyroscope (pt 2) | rejected for R1 (room kept, D2) |

### 3.4 Location rate while moving

| Option | Evidence | Result |
|---|---|---|
| Keep MOV-006's ~5 s for detection | a 10 s speeding rule cannot be told from 8 s at 5 s cadence (inferred: a 12 s episode can fall between two fixes 5 s apart and measure 5 s); alignment and event confirmation need speed change at event scale | rejected |
| 1 s GNSS fixes while moving on duty; the stored trail keeps 5 s | phone SDKs run GPS at 1 Hz [19] (pt 16); patent alignment used 1 Hz GPS [15] (pt 12) | **chosen (D2)**; conflicts with MOV-006's acceptance text (§10, item 1) |
| Accelerometer-integrated speed between 5 s fixes (Kalman filter) | pt 9; depends on alignment and bias; no worked vehicle numbers in the record (Gaps) | rejected as more complex; it is the fallback if 1 Hz exceeds the battery target (D8) |

### 3.5 Driver score

| Option | Evidence | Result |
|---|---|---|
| Weekly 0-100 from two parts (speeding, harsh) per distance, with fixed published weights and bands | pipeline shape common to fleet and phone programmes (pt 29); Geotab weights and bands (pt 30) | **chosen (D6)** |
| Population-normalised score (Damoov, Sentiance) | coefficients set for a uniform population distribution [19, 18] (pt 29, 31); no population at launch | rejected for R1 |
| No score, only metrics | DRIVE-003 alone; ADR-005 D5 already names a "driving score trend" in the daily digest; an owner wants one number (UR-21) | rejected |

## 4. Decision

**D1. Everything is detected on the driver's phone; only signed events and trip summaries are uploaded.**
- The driver app's on-duty `location` foreground service (ADR-001 D6) collects location fixes and accelerometer samples and hands them to the Rust core in batches (`ingest(batch)`, ADR-001 D3). The core runs alignment (D3), event detection (D4, D5), map matching and limits (ADR-003 D5, D6) and the trip summary (D6).
- Raw accelerometer samples stay in an on-phone ring buffer of the last 60 s (choice: covers an event and its context; at 50 Hz x 3 axes x 4 bytes it is about 36 KB, inferred) and are never stored or uploaded (ADR-002 D5).
- Uploaded, as ADR-002 D2 events signed by the driver's device key (ADR-007 D3), over the duty WebSocket (ADR-005 D2):
  - `DrivingEvent` (one per event, D4, D5): trip id; type (harsh acceleration, harsh braking, harsh cornering, speeding); level (harsh or severe); start time and duration; place (E6 lat/lon at the peak); peak value (m/s² for harsh events; km/h over the limit for speeding); speed at start and end; for speeding the limit and its source (`posted`, `inferred` or `employer max`, ADR-003 D6); the detection mode (`aligned` or `gnss-only`, D4); and an evidence summary: the 1 Hz speed series from 10 s before to 10 s after, and for an aligned event the longitudinal and lateral acceleration at 10 Hz from 2 s before to 2 s after (choice: enough to see the event's shape; under 1 KB, inferred). These are DRIVE-001's five fields plus DRIVE-004's "sensor summary".
  - `TripDrivingSummary` (one per trip, at trip end): DRIVE-003's trip metrics (D6) and the trip's alignment coverage (share of moving time aligned).
- The location trail keeps MOV-006's ~5 s cadence in the sealed chunks of ADR-002 D5 (every fifth 1 s fix is stored); the 1 s fixes are kept only inside event evidence. So ADR-002 D5's storage estimate (about 36 KB per driver per day) holds.
- Upload volume (ADR-004 R-7): at an assumed 15 events and 10 trips a day, about 15 KB of events and 2 KB of summaries per driver per day, against 36 KB of location (inferred, not measured). R-7 is settled as small.
- The server never re-detects (it has no raw data). Weekly figures and the score are pure functions of the uploaded records, computed by the same core function on the employer's phones and the server, as ADR-002 D3 does for pay.
- **Evidence, not verdicts (ruled OR-1, 2026-12-05 20:30-20:32).** `DrivingEvent` and `TripDrivingSummary` are signed evidence made on the driver's phone; they carry no flag and no pay effect. Flags and pay effects are computed on the employer's phone and on our server (P22 INT-12; P36's X3). `md-sensing` owns the two record types (ruled OR-9); the weekly driving score is a pure function computed on the employer's phone and the server, and MODULE-MAP (written later) names its crate.

**D2. Sensors and rates (Android, driver app; settles ADR-001 OR-5 as far as a decision can).**
- **Accelerometer only** (`TYPE_ACCELEROMETER`, raw, gravity included), requested at 50 Hz (20 ms, `SENSOR_DELAY_GAME`) (record pt 4). Choice: between Apple's 50 Hz background recorder (pt 40), Damoov's 60 Hz (pt 16) and the 25 Hz of the patent method (pt 12); below the 200 Hz cap, so HIGH_SAMPLING_RATE_SENSORS is not needed (pt 4). The real rate is measured from sample timestamps (ns), never assumed (pt 4); a delivered rate below 20 Hz marks the batch unusable for aligned detection (choice) and the core falls back to GNSS-only (D4).
- No gyroscope, no magnetometer, no composite sensors (gravity, linear acceleration, rotation vectors) in R1. Reasons: the accelerometer costs about a tenth of other motion sensors (pt 36); composite sensors are absent or degraded without a gyroscope, common on low-cost phones (pt 2); the magnetometer is unreliable in a cabin (pt 6). Room kept: the sample batch type has optional gyroscope fields, unused.
- Hardware batching: the sensor is registered with a maximum report latency of 5 s (choice: matches the 5 s stored cadence) so the processor can sleep where the phone has a sensor FIFO (pt 36; AOSP batching [2]).
- **Location while moving on duty: GNSS fixes at 1 s** (HIGH priority, fused provider allowed by UR-1), with a maximum update delay of 30 s (choice: batching saves power, pt 36, while a severe event still reaches the relay within about a minute, inferred). While stopped or waiting, MOV-007 is unchanged (BALANCED, 5 minutes) and no motion sensor is read (DRIVE-005). Conflict with MOV-006's "about 5 s": §10, item 1.
- Fix filter for detection (all from the record or existing rows): drop mock fixes (`isMock`, pt 8), fixes over 50 m accuracy (MOV-012), and fixes whose reported speed accuracy is worse than 2 m/s (choice); speed is the fix's own (Doppler) speed, never position differences (pt 8); fixes are ordered by elapsed-realtime, not wall time (pt 8).
- The `location` FGS type is enough: sensors need the app in a foreground state, which the running FGS gives; no `health` type (inferred from pt 34 and [5]; a device claim, Open risk R-3).

**D3. Phone-to-car alignment: gravity, then the forward axis from acceleration and braking, re-detected when the phone moves.**
- Vehicle axes: X forward, Y lateral (left positive), Z up; braking is negative X (pt 10, [16]).
- **Vertical.** Gravity is a running low-pass mean of the raw accelerometer with a 5 s time constant (choice), frozen while the horizontal acceleration exceeds 1 m/s² or the GNSS speed or course is changing fast (choice; Geotab notes sustained acceleration can be mistaken for an orientation change, pt 12). Roll and pitch follow from it (pt 11). Gravity is removed and the rest projected onto the horizontal plane.
- **Forward axis.** Candidate samples (1 s means of the horizontal acceleration): speed at least 15 km/h (choice), course change under 5° per second (choice; "small heading change", pt 11, has no number in the record), horizontal magnitude at least 1 m/s² ([15], pt 12). The forward axis is the principal direction of the candidates (PCA, pt 11); its sign is the one whose projected acceleration correlates positively with the GNSS speed change per second (pt 11).
- **Accepted** when that correlation exceeds 0.6 over at least 200 s of candidate samples ([15]: 0.6 over 5,000 samples at 25 Hz, which is 200 s; pt 12). Until then the trip runs GNSS-only (D4).
- **Warm start.** If the gravity direction at the start of driving is within 5° of the last accepted alignment (choice; the record's ~1° stability figure, pt 12, is too tight for a phone put back in a holder), the last forward axis is reused at once and kept only if the correlation check passes within the first 200 s of candidates ([15, S] warm start, pt 14).
- **Phone moved.** If the gravity direction moves more than 10° and stays moved for 2 s, or the correlation over the last 60 s of candidates falls below 0.3, the alignment is dropped and the trip returns to GNSS-only until re-accepted (choices; the record has no numeric trigger, pt 14 and Gaps). Samples inside a phone-moved window never produce an aligned event.
- The same method serves a mounted and a loose phone (DRIVE-001's "mounted and loose"): a loose phone simply spends more time GNSS-only.

**D4. Harsh acceleration, braking and cornering.**

Signals: aligned longitudinal and lateral acceleration, smoothed by a 0.5 s moving average (choice: filters pothole and bump spikes; harsh car manoeuvres last over 0.6 s, pt 16).

Thresholds (m/s²; the employer picks a sensitivity, as ADR-005 D5's "three sensitivity levels per category"):

| Event | High sensitivity | Normal (default) | Severe (DRIVE-004) |
|---|---|---|---|
| Harsh braking | ≤ −2.7 | ≤ −3.0 | ≤ −6.0 |
| Harsh acceleration | ≥ 2.7 | ≥ 3.2 | ≥ 4.2 |
| Harsh cornering (either side) | ≥ 3.0 | ≥ 4.2 | ≥ 4.6 |

- Sources: High = Damoov's events page (2.7 / 2.7 / 3 m/s²); Normal = Damoov's overview page (3 / 3.2 / 4.2 m/s²); the two Damoov pages conflict (pt 16), so both are offered and the less sensitive is the default (choice: owner not flooded, UR-23, and a normal city turn at 25 km/h on a 12 m radius already gives about 4 m/s², inferred). Severe = Geotab's passenger-car harsh defaults for car-mounted devices, 0.61 / 0.43 / 0.47 g (pt 15), converted at 9.81 m/s² per g. **Low sensitivity** counts only severe events as harsh (choice: the third level, fewest events).
- **An event** is an interval in which the smoothed signal stays beyond the selected threshold for at least 600 ms, with speed at least 25 km/h at some point in it (Damoov, pt 16); events of one type closer than 3 s are merged (pt 16). Its peak is the smoothed extreme; it is **severe** when the peak reaches the severe threshold.
- **GNSS confirmation (the false-positive filter in place of an ML model):** an aligned longitudinal event is kept only if the 1 s speed change across the event (from the fix at or before its start to the fix at or after its end) has the same sign and a mean rate of at least half the threshold; an aligned cornering event only if the GNSS lateral acceleration (speed x course change per second) over the same fixes is on the same side and at least half the threshold (choices; GNSS speed and course are the reliable references, pt 8; phone handling and bumps produce acceleration without a matching speed or course change, pt 18). With no usable fix across the event, the event is not recorded (choice: no flag without confirmation; counted in Open risk R-6).
- **GNSS-only mode** (unaligned, or accelerometer unusable): longitudinal events from the change of fix speed over 1-2 s and cornering from speed x course change, against the same thresholds, with the 25 km/h gate; no 600 ms rule (1 Hz cannot see it); marked `gnss-only`. This under-reads peaks, so it is conservative (inferred).
- Harsh events are metrics (DRIVE-003). Severe events raise a flag to the employer with the trace and the evidence summary (DRIVE-004, UR-10), urgent by default (WATCH-002); the confirm option is WF-33's.

**D5. Speeding against the limit (DRIVE-002; limits from ADR-003 D6 through its map matching).**
- Each 1 s fix gets the applicable limit from the map-matched edge (ADR-003 D5, incremental during the trip): the edge's limit, `posted` or `inferred` (ADR-003 D6), when the match confidence is at least 0.7 (choice: ADR-003 D6 leaves "a threshold" open; to be tuned on the reference drive set); otherwise, and on roads with neither, the employer's maximum (default 100 km/h, D-30) with source `employer max`. An `inferred` limit counts as one the limit source holds (DRIVE-002's "where the product's limit source holds it"; §10, item 2).
- **Episode:** fix speed above limit + tolerance (default 10 km/h, D-30), lasting at least 10 s (D-30), measured on the 1 s fixes; episodes less than 5 s apart are merged (Damoov's merge gap, pt 17); an episode ends at a fix gap over 2 s (choice: twice the cadence, as MOV-013). The episode records its peak excess over the limit and the limit and source at the peak. The limit can change along an episode; each fix is judged against its own limit.
- An episode whose peak is more than the flag margin over the limit (default 20 km/h, D-30) raises a flag (DRIVE-004), labelled with its limit source; all other episodes are metrics. D-30's figures stand: they sit inside the range programmes use (Sentiance 5 km/h, State Farm 8 mph, Damoov 15-20 km/h, pt 17).
- No Google Roads or Mapbox limit service is used (UR-1; [20, 21] read for reference only).
- Detection runs on each batch; an episode or harsh event is emitted when it ends, so the urgent push follows within the batch delay (D2) plus WATCH-006's 2 minutes.

**D6. Trip metrics, speed variation and the owner's driver score.**
- **Trips** are the existing ones (D7). Per trip, the core computes DRIVE-003's metrics from the 1 s fixes and the trip's events: distance (ADR-003 D7); moving time (fixes at 5 km/h or more, choice); top speed (the highest 3 s rolling median of fix speed, choice: one bad fix cannot set it); share of moving time over the limit (seconds in speeding episodes / moving seconds); speeding episodes; harsh acceleration, braking and cornering counts per 100 km.
- **Speed variation** (DRIVE-003 leaves the definition to this ADR): the standard deviation of fix speed over the trip's moving fixes, in km/h (choice: DRIVE-003's "spread of speed while moving", and hand-computable from a fixture). The stakeholder's "speed variations that can be captured with acceleration" is served by the harsh-event rates and the score's harsh part beside it.
- **Weekly** figures (Monday-Sunday, choice) are distance-weighted from the week's trips and shown beside the driver's own average of the previous 4 weeks (DRIVE-003).
- **Driver score (owner-facing, weekly, 0-100):**
  - speeding part S = 100 − 4 x (percent of moving time over the limit) − 10 x (speeding flags per 100 km), not below 0;
  - harsh part H = 100 − 5 x (harsh events per 100 km, all three types) − 15 x (severe events per 100 km), not below 0;
  - score = 0.6 x S + 0.4 x H, rounded.
  - Weights: speeding 0.6 and harsh 0.4 is Geotab's 50 : 30 default ratio (pt 30) with its seatbelt share removed, rounded (choice). The coefficients 4, 10, 5, 15 are choices, to be tuned on 1-2 weeks of real driving before anyone acts on them, as programmes advise (pt 33).
  - Bands from Geotab: 90-100 low risk, 75-90 mild, 60-75 medium, 0-60 high (pt 30).
  - A trip under 2 km or 3 minutes gets metrics but does not count in the score (Sentiance's minimum, pt 26); a week with under 50 km of scored driving shows "not enough driving" instead of a score (choice; Samsara scores no-distance drivers 0, pt 30, which would mislead an owner).
  - The score is the owner's at-a-glance number in the daily digest's "driving score trend" (ADR-005 D5) with the trend against the 4-week average. It is not a pay, reward or deduction input in R1 (D-36); DRIVE-006 keeps room (metrics stored per trip and day).
- What the owner sees, owner first (UR-21; layout is UI work, parked): the week's score and band with its trend, the metrics against the driver's own average, each trip's map with its events marked (pt 33), and urgent pushes for flags. The driver sees the same figures for their own data (PRV-002, DRIVE-003).

**D7. Trip start and stop: the duty-time foreground service and MOV-008, no new trigger.**
- Capture is possible only on duty (MOV-001, MOV-002): the foreground service of ADR-001 D6 is already running, so no background start is needed and no Android background-start exemption is relied on (pt 34, 37).
- A trip starts when the core's trip-state authority (MOV-014) enters the moving state, through the Activity Recognition Transition API's IN_VEHICLE ENTER or the ~200 m exit check (MOV-008); at that moment the core turns on the 1 s fixes and the accelerometer (D2). A trip ends when the stopped state is entered (5-minute stop timer, or MOV-009's stop rule), at which point both are turned off and the trip summary is written (D1, D6). A transient stop at a light does not end the trip: the Transition API filters it and the stop timer is 5 minutes (pt 24, MOV-008).
- Duty stop by the driver's tap ends any open trip at once.
- Not added: Bluetooth beacons, Sentiance-style geofence-break rules or numeric start and stop thresholds (none is published, pt 26; MOV-008 already decides). Driver or passenger role detection is not needed: the phone is the employed driver's own (pt 27; A3).

**D8. Battery budget and background sensing.**
- **Android (the only capturing platform, A2).** Everything runs inside the one duty foreground service (ADR-001 D6, MOV-005); nothing telematic runs off duty or while stopped (DRIVE-005). The power levers are those the record names (pt 36, 42): accelerometer only, hardware FIFO batching (D2), GNSS batching with a 30 s maximum delay, sensors and 1 s fixes only in the moving state, stop at trip end.
- **Budget:** D-30's target stands: at most 5 percentage points of extra battery over an 8-hour duty day on the reference low-cost phone, capture on against capture off, measured as DRIVE-005 says. No source read gives a % per hour for this load (pt 42), so the figure is a target, not a prediction.
- **If the measurement is over target**, the core steps down in this order, each a setting, until it is under (choice): (1) accelerometer at 25 Hz (the patent method's rate, pt 12); (2) 1 s fixes only in the 60 s around an accelerometer trigger, 5 s otherwise, with speed between fixes from the accelerometer (the Kalman method of pt 9, rejected in 3.4 as more complex, adopted only here). The step taken is reported to the orchestrator with the measurement.
- **OEM killing** (Samsung, Xiaomi, Huawei, pt 38): the driver's onboarding carries the vendor-specific settings steps; a killed service shows as a silent sampler flag (MOV-033), which already reaches the owner. Code cannot set these vendor switches (pt 38, inferred).
- **iPhone.** The iPhone runs only the employer app (A2): it captures nothing, so telematics costs it no battery; it reads records and receives pushes (ADR-005 D4). Room kept, not built: if a driver iPhone app is ever added, the method maps to the `location` background mode with Always permission (pt 39), Core Motion's `automotive` activity for trip state (pt 25), and accelerometer samples at 50 Hz while location updates keep the app running, or CMSensorRecorder read after the trip (pt 40). That would need its own decision with device evidence.

## 5. Consequences

- One Rust detector, fed by a thin Kotlin sampler, gives the owner metrics, a score and flags without any server compute beyond storing records (ADR-002 D9 holds).
- Accelerometer-only plus GNSS confirmation works on phones without a gyroscope and needs no ML; the cost is that phone-handling (distraction) detection is out of R1 (it needs a gyroscope and screen state, pt 18) and sustained-acceleration errors in the gravity estimate are handled by freezing, not by fusion.
- 1 s fixes while moving raise GNSS wake-ups against MOV-006's 5 s; the battery measurement (DRIVE-005) decides whether D8's step-down is needed.
- A trip starts producing events only after the moving state is entered; the first part of a drive before Activity Recognition or the 200 m check fires is not analysed (R-2).
- Speeding quality is bounded by OSM `maxspeed` coverage in Pakistan and the inferred class table (ADR-003 D6); every speeding event shows its limit source so the owner can judge.
- Numbers marked choice are first settings, not findings; the reference drive set (DRIVE-001) and 1-2 weeks of real driving tune them (pt 33).

## 6. Requirements in this ADR (`TEL-`, R1)

| Id | Requirement | Decision |
|---|---|---|
| TEL-1 | Detection, alignment, matching, limits and scoring run in the Rust core on the driver's phone; only signed `DrivingEvent` and `TripDrivingSummary` records are uploaded; raw accelerometer data never leaves a 60 s ring buffer. | D1 |
| TEL-2 | While moving on duty: accelerometer at 50 Hz with 5 s FIFO batching, GNSS fixes at 1 s with at most 30 s batching; nothing in the stopped state or off duty; the stored trail stays at ~5 s. | D2, D7 |
| TEL-3 | Alignment by gravity and the acceleration/braking axis, accepted at correlation > 0.6 over 200 s, warm start within 5°, dropped on a 10° move or correlation < 0.3; GNSS-only until accepted. | D3 |
| TEL-4 | Harsh events by the threshold table, 600 ms, 25 km/h, 3 s merge, GNSS confirmation at half the threshold; severe at Geotab's passenger-car values. | D4 |
| TEL-5 | Speeding per 1 s fix against the matched limit (confidence ≥ 0.7) or the employer's maximum, D-30's tolerance, duration and margin, 5 s merge, labelled with the limit source. | D5 |
| TEL-6 | Trip and weekly metrics including speed variation as the standard deviation of moving speed; the weekly 0-100 score, its bands and its minimums. | D6 |
| TEL-7 | Battery: measured against D-30's target; the step-down order applied if over. | D8 |

## 7. Requirements served

| Decision | Ids served |
|---|---|
| D1 | DRIVE-001 (events with five fields), DRIVE-004 (evidence summary), DRIVE-006 (room: metrics stored per trip and day); ADR-002 D5 (P38 supplies small events); ADR-004 R-7 (volume small); ADR-007 D3 (adds two record types) |
| D2 | DRIVE-001, DRIVE-005; ADR-001 D6, CLI-2, OR-5 (no HIGH_SAMPLING_RATE_SENSORS; `location` type only, as a device claim) |
| D3 | DRIVE-001 ("mounted and loose") |
| D4 | DRIVE-001, DRIVE-004 (severe level set), WATCH-002 (driving flag), D-30 (recall and precision ≥ 80 % is the test target) |
| D5 | DRIVE-002, DRIVE-004, MAP-09 (ADR-003), UR-1 |
| D6 | DRIVE-003 (speed variation defined), D-36, ADR-005 D5 (driving score trend), PRV-002 |
| D7 | MOV-001, MOV-002, MOV-005, MOV-008, MOV-009, MOV-014; DRIVE-001 ("no event with duty off") |
| D8 | DRIVE-005, X2, MOV-033 |

## 8. Dependencies on other ADRs

- ADR-001: the duty foreground service and `ingest(batch)` (D6, D3). Its "accelerometer and gyroscope" line is narrowed to accelerometer only; P38's method was left open there.
- ADR-002: D2 events, D5 chunks (unchanged cadence), D7 retention (events are records: 2 years).
- ADR-003: D5 incremental matching with a confidence, D6 limits with `posted`/`inferred`, D7 distance. This ADR sets D6's open confidence threshold (0.7).
- ADR-004: D7 watchdog on ingest of `DrivingEvent` flags; R-7 settled small.
- ADR-005: D2 duty WebSocket for uploads; D5 tiers (severe events urgent, trip summary and score trend daily).
- ADR-007: D3 signing of the two new record types. ADR-006: none.

## 9. Open risks (device claims stay open until shown on drivers' phones)

- R-1 Battery: no source gives a figure for 1 s GNSS plus 50 Hz accelerometer (pt 42); the step-down (D8) exists because of it.
- R-2 Activity Recognition latency is unpublished (pt 24): the start of each trip may go unanalysed.
- R-3 Sensor delivery inside a `location` FGS without a `health` type, and actual delivered rates and FIFO presence on low-cost phones (pt 4, 34).
- R-4 Doppler speed accuracy and 1 s course quality on the reference phones are not in the record; GNSS confirmation and GNSS-only mode depend on them; urban canyons degrade GNSS (pt 7).
- R-5 Alignment convergence time on a loose phone, and the 5° / 10° / 0.3 choices (no source number, pt 14).
- R-6 Events dropped for lack of a confirming fix (tunnels, underpasses) lower recall.
- R-7 Whether the threshold table reaches recall and precision ≥ 80 % (D-30) on the labelled reference drive set; thresholds come from SDK and fleet pages, two of them in conflict (pt 16).
- R-8 Speeding on `inferred` limits may flag drivers on roads whose real limit is higher (Geotab nudges implicit limits up for this reason, pt 22); OSM `maxspeed` coverage in Pakistan is unmeasured here.
- R-9 OEM background killing (pt 38) removes capture until the driver fixes vendor settings.
- R-10 The score's coefficients are choices; they may cluster drivers in one band until tuned (pt 29, 33).

## 10. Conflicts found (for the orchestrator's ruling; the decisions above stand until ruled)

1. **MOV-006 cadence.** DEF:205 (MOV-006): "In the moving state the sampler requests HIGH priority at about 5 s". D2 requests 1 s fixes while moving on duty for detection, and stores every fifth fix so the trail stays at ~5 s. Proposed resolution: amend MOV-006 to "1 s in the moving state, stored at about 5 s (ADR-008 D2)".
2. **Inferred limits and DRIVE-002.** DEF:571 (DRIVE-002): "the road's posted limit where the product's limit source holds it, otherwise the employer's own maximum speed". ADR-003 D6 fills `inferred` limits from a class table. D5 reads an `inferred` limit as one the source holds, so speeding is judged against it and labelled. Proposed resolution: DRIVE-002 reads "posted or inferred limit (labelled), otherwise ...".
3. **(Ruled OR-5: no gyroscope or magnetometer; D2, the accelerometer at 50 Hz, wins; ADR-001 D6 amended.)** **Gyroscope.** ADR-001 D6 names "accelerometer and gyroscope"; D2 reads the accelerometer only. Not a contradiction of a rule (the method was left to P38); recorded so ADR-001's text is read with D2.

## 11. Proposals (X3, for the orchestrator)

- **P-1** A `DRIVE-007` row in DEFINITION §3.11 for the weekly driver score (D6), R1, with an acceptance criterion from a fixture week computed by hand. Today the score has no row of its own; ADR-005 D5 already names it.
- **P-2** Driving flags on `inferred` limits take the daily tier by default, flags on `posted` limits stay urgent (WATCH-002 extended), so an uncertain limit cannot wake the owner (R-8). The employer can move either.
- **P-3** (later, not R1) Phone handling while driving (State Farm's definition: vehicle moving, phone moving in the vehicle, screen on, pt 18) as a metric, which needs the gyroscope and screen state; room kept by D2's optional gyroscope fields and D3's phone-moved windows.

## 12. Journal (decisions / ruled out / corrections)

- 20:23:37 (clock) started; ORCHESTRATION.md read in full; P38's record and checkpoint read whole.
- Checkpoint fixes applied to `docs\learning\P38-learning-record.md`: the done line now carries a clock reading (20:23:37 +05:00) and says it is a correction of the unclocked 20:37:35; point 18's citation now reads "the Zendrive gyroscope point is a search snippet only".
- No helper started: the inputs were named sections (ADR-001 D1, D3, D6, OR-5; ADR-002 whole as the form; ADR-003 D5-D7; ADR-004 D3, D7, R-7; ADR-005 D2, D5; ADR-007 D3; DEF DRIVE, WATCH, MOV, D-30, D-36 rows), read by search and range in this session; a Sonnet reader carries about 56-60 K tokens before work (ORCHESTRATION §3), more than these reads. ADR-006 only searched (no telematics content).
- Ruled out: server-side detection, third-party SDKs, magnetometer alignment, ML filtering, gyroscope fusion, 5 s detection, population-normalised scoring (§3).
- Chosen against the record's conflict: Damoov's two threshold rows both used (High and Normal), the less sensitive as default.
- Not studied by P38 and not decided: crash detection (record Gaps), distraction (P-3), iPhone capture (D8, room only).
- 20:35 (clock): rulings OR-1, OR-5, OR-9 applied (D1 evidence line, conflict 3). Open for P09, not decided here: LiteRT as a second native library and its place in the install-size budget.

DONE 2026-12-05 20:29:07 +05:00
