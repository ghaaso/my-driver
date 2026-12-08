# Location and presence: design paper (P21)

## 0. Header

- Brief: `archive\docs\plan\briefs\P21-step2.md` (L1-77), with the orchestrator's override of its §7-§8 (at most 22 tool calls, no helper, one drafting pass; every learning gap becomes a named open risk in appendix D).
- Author: the successor write-up session. Every design decision below was made by session P21 (`analyse: P21 learn-location-presence`) and handed over in `archive\.harness\P21-STATE.md` (DONE 2026-12-05 16:37:43 PST). The successor writes them as made, not re-decided. Where the successor disagrees, the decision stands and the objection is a named open risk in appendix D (OBJ-1 to OBJ-9).
- Status: machinery only (X1). No screen is designed; screens are named as consumers.
- The user's words (`docs\plan\product-timeline.md` L15-94) outrank this paper.

**Citation keys** (every claim carries one, with its mark):

| Key | File | Mark used |
|---|---|---|
| PT | `docs\plan\product-timeline.md` | the user's answers A1-A12, X1-X3 (L77-93) |
| LR | `docs\learning\P21-learning-record.md` | `P<n>` = a "What I now hold" point, `[n]` = a resource row; mark **web** (fetched by P21's learning step) |
| LG | `docs\product\EMS-PORT-LEDGER.md` (DONE) | rows by id and line; **verified** (rows re-read by the successor) |
| GS | `docs\product\EMS-GAP-SCAN.md` (DONE) | **verified** by P21 (grep) |
| EI | `archive\docs\scout\ems-feature-inventory.md` | L138-292 **verified** by P21 (read by range); L314-324, L392-393, L535-537, L594-607, L684, L717-721, L753-756, L772-775 are **map, unverified** (from `archive\docs\plan\work\replan\domains-ei.md` only) |
| ML | `docs\research\market-landscape.md` | L83-135, L410-456 **verified** by P21; L174, L254, L282, L324-326 **verified** by the successor (see §0.1) |
| TD | `archive\docs\plan\work\replan\timeline-partD.md` | L21 (P-4), L46 (P-29), **verified** by P21 (grep) |
| DOC | `docs\orchestration\ORCHESTRATION.md` | rules |

Anything else is marked **inferred**.

### 0.1 Citations checked by the successor (unchecked in the hand-over)

| Line | Claim used here | Result |
|---|---|---|
| ML L174 | Android 9+ foreground apps get 4 Wi-Fi scans per 2 min, background 1 per 30 min; iOS has no public Wi-Fi scan API | **confirmed** |
| ML L254 | ELD "personal conveyance" (off-duty) status records location at reduced precision (~10-mile radius), "a privacy concession" | **confirmed** |
| ML L282 | "tracking only while on duty with a visible indicator ... no tracking on rest days (matches UAE 12-hour rest and Saudi 10-hour cap)" | **confirmed** |
| ML L324-326 | Android 100 geofences per app per device user, recommended minimum radius 100 m; ~5-minute responsiveness, BALANCED or LOW power in background; iOS 20 regions; "a household app needs only a few geofences ... record the GPS fix time, not the alert time" | **confirmed**, with one note: L324 also says "100-150 m" appears only in older docs (UNVERIFIED as current), while LR P16 [4] gives "≥100-150 m". No design effect (OBJ-8). |

## 1. Scope and the user's answers it rests on

This paper designs how the driver app knows the driver is on duty and shows it, how it sees arrival at and departure from the employer's places (comes / does not come), how rest days are kept, how trips are recorded, and how the live position reaches the employer's map. It replaces the presence part of P02 (brief L28).

| Answer | What it fixes here |
|---|---|
| A2 (PT L78) | Driver app is Android; the employer app is Android and iPhone, so all sensing is Android; iOS matters only as a viewer. |
| A3 (PT L79) | The driver's own phone: battery, consent and Play policy weigh more than on a company device. |
| A4 (PT L80) | No device in the car now; the phone is the only sensor; room is left for hardware (proposal P-b). |
| A7 (PT L83) | Data lives on the phones; no third-party cloud APIs; push skipped if possible. |
| A8 (PT L84) | No driver explanation in the app: gaps and anomalies become evidence flags to the employer. |
| A10 (PT L86) | Location trails 90 days; attendance records 2 years; stored compactly on the phones, fetched when needed. |
| A12 (PT L88) | Google Play, declared as a monitoring app. |
| X1-X3 (PT L91-93) | Machinery only; efficiency first; improvements as proposals (§9). |

Out of scope: spoofing and device integrity (P22 owns; this paper only consumes `isMock` and the accuracy gates, EI L148, L288, verified); fuel and mileage money (P23); pay deduction (P26); privacy law (P28); face checks at duty start (P24).

## 2. Duty model (decision 1)

**Decision 1: duty is explicit, never inferred.** Duty starts and ends only by the driver's action: an on-duty toggle with a persistent notification. Location is collected only on duty. A forgotten off-duty is never auto-punched; EMS's 14 h failsafe becomes a configurable shift cap.
- Basis: ML L413 (M1) verified; ML L96 (QuickBooks uses off-clock points only for entry, never shown) verified; EI L236-242 (four privacy layers, "never auto-punched") verified; LG S4-24 L190 verified; A3; LR P8, P10 web. The market reading supports it: ML L282 ("tracking only while on duty with a visible indicator") and ML L254 (even the US ELD records only ~10-mile precision off duty; this design records nothing), both verified.
- **Mechanism:** a `location`-type foreground service (FGS) for the whole duty, started from the driver's tap while an activity is visible. This avoids the Android 12 ban on starting an FGS from the background and satisfies the while-in-use rule; Android 14 needs `FOREGROUND_SERVICE_LOCATION` (LR P10 [7], web; LG B6.1 L489). Behaviour on drivers' phones is an open risk (D, R-1, R-2).
- `ACCESS_BACKGROUND_LOCATION` is not requested, because places are registered only on duty (decision 4). If presence events off duty were ever wanted, it would be needed and would become a Play-policy risk (LR P9, web). See OBJ-3 for the restart case.
- Duty start and stop are the ported EMS punch (LG S3-01 L129): each records a fix, its accuracy, `isMock`, the connected Wi-Fi BSSID and the time; the employer-configurable selfie slot is filled by the face-check design (P24, A9).
- A duty left running past the shift cap is not closed by the app; `sampler_state` becomes `expired` (LG S3-18 L146, "expired (14 h)") and a flag is raised (§5).

**Driver states** (consumed by the badge, the trip engine and the employer's views):

| State | Entered by | Sampling |
|---|---|---|
| off duty | driver's stop tap; app start with no open duty | none |
| on duty / moving | duty start while moving; activity IN_VEHICLE or ON_FOOT exit from a stop | HIGH, ~5 s |
| on duty / stopped | STILL past the stop timer, or inside ~100 m for ≥5 min | BALANCED, 5 min |
| on duty / waiting | a stop away from the employer's home while on duty (LG S3-32 L160) | BALANCED, 5 min |
| coverage (orthogonal) | `sampler_state` of LG S3-18 L146: not_expected, expired, unknown_fence, pending, ok, stale, silent | — |

The badge never claims a state without evidence: offline or loading shows neutral (LG B6.4 L492, verified).

## 3. Sampling and the trip engine (decisions 2-3)

**Decision 2: a two-state sampler inside duty (moving / stationary).** It replaces EMS's fixed 5-min Balanced ping and its 20 s / 50 m High travel sampler with a 4 h failsafe (EI L265-268, L283-286, verified; LG S4-06 L172).
- Fix source: the fused location provider. A7 basis: the user's ruling of 2026-12-05 (relayed by the orchestrator): "anything related to google maps counts as a third party cloud api, not the location services inside the phone though" (§4.1).
- Moving: HIGH priority, about a 5 s interval. Basis: map-matching quality wants 1-10 s, best about 5 s (LR P20 [20], web). Batching (`maxUpdateDelay` ≥2× interval) is allowed when nobody is watching live (LR P6, web). See OBJ-1.
- Stationary: BALANCED, a 5-min ping. The EMS cadence is kept because the interval algebra of §5 is defined on it (EI L231-234 verified; LG S4-01 L167, S2-12 L111).
- Transitions: the Activity Recognition Transition API (IN_VEHICLE / STILL / ON_FOOT), plus a stop timer (default 5 min) and a check that the device has left about 200 m of the stop. Basis: LR P15, P17, P18, [13], [14], web; ML L127 (Driversnote ends a trip after ~15 min without driving) and ML L88 (Life360 ≥0.5 mile and >15 mph), verified.
- Fixes are ordered by `elapsedRealtimeNanos`, never wall-clock time; batched deliveries may arrive out of order (LR P5, web). Each ping keeps `captured_at` and `received_at` (LG S3-10 L138).

**Decision 3: trips are first-class.**
- A trip is movement between two stops. A stop is staying within ~100 m for ≥5 min (the staypoint rule, LR P19 [15], web), or activity STILL past the stop timer.
- "Waiting" is a stop away from home while on duty: a new duty state (EI L259 verified; LG S3-32 L160).
- A trip has start, stop, waypoints and purpose (EI L320, map; LG S4-23 L189, S4-04 L170); the trip entity also carries passengers and waiting time (LG S11-04 L358). Purpose comes from the employer's errand where one is assigned (LG S4-07 L173); the errand model is the workflow paper's (P25).
- Distance is a path-sum with the EMS trust filter: mock fixes dropped, accuracy ≤50 m, ≥5 samples, segments under 10 m and over 35 m/s skipped (EI L288-291, verified). Gaps are flagged (ML L130 verified: gaps "are themselves a flaggable signal"); a trip with a gap has its distance marked partial. Stationary jitter inflates length (LR P21, web), which the 10 m segment floor addresses.
- One trip-state authority on the phone, so an offline trip start cannot be recorded twice (fixes EI L315, map; LG S4-20 L186).
- Arrival-anchor rule, stated (LG S4-22 L188 requires it to be explicit; the rule's wording is the successor's, **inferred**): a trip's arrival time is the fix time of the first confirmed `inside` verdict at its destination place, or, for an unnamed destination, the start of the stop that ends it; a later arrival event never moves it.
- Trip-start and return prompts come from place exit and enter, debounced 1 h and 10 min as in EMS (EI L287 verified; LG S4-07 L173, S10-05 L318). These are local notifications and need no server (LG S10-04 L317).

## 4. Places, geofence attendance, present / late / no-show, rest days (decisions 4-5)

**Decision 4: places and attendance by on-device geofencing.**
- Android `GeofencingClient` (the phone's own location services, allowed under A7 by the user's ruling of 2026-12-05, §4.1) with many named places per employer: home, parking spot, office, school and frequent destinations (EI L183-186 verified; LG S2-17 to S2-20 L116-119, S11-06 L360). A parking-spot place proves where the car was left without car hardware (LG S2-18 L117, A4). Circles in R1; polygons later (LG S2-19 L118).
- The employer defines places on a map in the employer app (LG S2-13 L112, B7.8 L510); the screen is named only (X1), and its map uses offline tiles (§6), never a Google Maps cloud API.
- Places are registered only while on duty and re-registered at duty start, because Android drops geofences on reboot (EI L141 verified); also on app-data clear and `GEOFENCE_NOT_AVAILABLE` (LR P16 [4], web). The 100-per-app limit does not bind (ML L324-326, verified).
- Each OS event is confirmed with a fresh HIGH fix and judged by the three-state verdict (EI L147-154 verified; LG S2-03 L102):
  - unknown if accuracy is missing, ≤0 or over 100 m, or the fix is a mock;
  - inside if d + a ≤ r;
  - outside if d − a > r;
  - otherwise unknown;
  - a Wi-Fi BSSID match (the place's optional BSSID list, LG S2-01 L100) promotes unknown to inside, on crossings only.
- EMS's other constants are kept (EI L143-146 verified; LG S2-02 to S2-05 L101-104, S12-02 L381):
  - departure needs the fix beyond max(1.5 r, r + 40 m);
  - a 3-min debounce of repeat events of the same kind;
  - one 20 s re-check before an event is called contradicted (see OBJ-9);
  - contradicted crossings are kept as evidence with `confirmed=false`, with no notification.
- The time recorded is the fix time, not the alert time, because alert latency is 2-6 min (LR P16 [4], web; ML L326, verified).
- Default radius 150 m (LG S2-01 L100; LR P16; ML L324 recommends at least 100 m). See OBJ-6 for EMS's 80 m editor default.
- The phone-side arrival gate warns and never blocks (LG S5-11 L208; GS G-40 L80).
- Presence events (arrive / depart, `confirmed`) are stored as EMS's `attendance_presence_event` (LG S3-09 L137).

### 4.1 A7 basis for the phone's location services

A7 (PT L83) forbids third-party cloud APIs. The user ruled on its scope on 2026-12-05 (relayed by the orchestrator; it outranks this paper): "anything related to google maps counts as a third party cloud api, not the location services inside the phone though."

- **Allowed (the phone's own location services):** the fused location provider (HIGH and BALANCED, MOV-006, MOV-007), `GeofencingClient` (MOV-019, MOV-020) and the Activity Recognition Transition API (MOV-008). This ruling is their A7 basis; no cost trade-off is needed for them.
- **Not allowed (Google Maps cloud APIs):** map tiles, geocoding and reverse geocoding, directions, Roads / snap-to-road, and Places. None is used anywhere in this paper (MOV-046): tiles are self-hosted or bundled offline (§6, MOV-038), place names come from the employer's named places, and no map matching is done in R1 (appendix C).
- Fallback, if the ruling is ever narrowed: the platform GPS provider with an on-phone distance check against the places on each on-duty fix. It costs more battery while stopped and gives weaker fixes indoors (LR P2, P4, P6, P22), but crossing detection while moving is faster than the OS's 2-6 min alerts (LR P16).

**Decision 5: "comes / does not come" and rest days.**
- Arrival at the first configured place (the employer's home by default; EI L186 verified, LG S2-20 L119) within the shift's grace counts as **present**. Arrival after start + grace counts as **late**. No duty start in the shift window counts as **no-show**.
- The shift has start, end, a weekday mask and grace (default 10 min) (EI L218 verified; LG B7.8 L510 "ShiftsCard"). Rest days come from the weekday mask; nothing is tracked on a rest day unless the driver starts duty (ML L282, verified).
- `classify_day` ports with overnight and split shifts made representable (EI L223-230, L247, L256, verified). Corrections are new events with a reason; nothing is overwritten (EI L199, L219, verified).
- How S10-04 ports under decision 1 (**inferred**, the successor's reading): EMS's geofence-triggered clock-in prompt (LG S10-04 L317) cannot fire off duty, because places are registered only on duty. The duty-start reminder is therefore a time-based local notification at shift start, which needs no location; arrival prompts fire on duty.

## 5. Coverage honesty and evidence flags (decision 6)

**Decision 6: coverage honesty ports as it is.**
- `duty_intervals` (inside / outside / no_data for a gap over 2× cadence / unknown; an unjudged sample inherits its verdict only while ≤2× cadence old) and `sampler_state` (not_expected, expired, unknown_fence, pending, ok, stale, silent; never "ok" without positive evidence) port unchanged in logic (EI L231-234 verified; LG S3-16 to S3-18 L144-146, MV-2 L63, S12-04 L383).
- "Away" is reconciled against trips instead of flagged: outside the home place on a trip is expected (EI L256-257 verified; LG S3-29 L157, S3-30 L158; the S3-17 away flag L145 is redefined).
- Gaps, a silent sampler, and permission or location-setting changes become evidence flags shown to the employer, never driver explanations (A8; ML L130 verified; LG B6.4 L492).
- These flags are the input that the pay paper uses (GS G-02 L42: evidence flags on pay come from P21). Data that syncs days late marks the pay windows it touches (GS G-05 L45; P26 owns the pay side).

| Flag | Raised when | Evidence attached |
|---|---|---|
| coverage gap | no fix for > 2× the state's cadence on duty | interval bounds, last and next fix |
| sampler silent / stale | `sampler_state` silent or stale | state history |
| permission or setting change | location permission, precise/approximate, location off, battery exemption revoked during duty | the OS state read, its time |
| contradicted crossing | OS event not confirmed by the fresh fix | both fixes, accuracies, the verdict |
| shift cap passed | duty still open at the cap | duty start, cap time |
| mock fix | `isMock` true | the fix (consumed from P22's design) |

## 6. Live map, trail storage and retention (decision 7)

**Decision 7: live map and trail with no third-party cloud** (A7, A10).
- Live position goes from the driver's phone to the employer's phone through the product's own relay, without Google push where avoidable (A7). It is live only while the driver is on duty. The real-time channel need is EI L721 (map, unverified).
- The trail is kept for 90 days on the driver's phone in a compact form (A10) and fetched by the employer on demand. Trip summaries, presence events, day records and flags are attendance-class records and are kept 2 years (A10). Compact encoding (for example delta-encoded integer coordinates) is the architecture's choice (**inferred**; P09).
- Map tiles are self-hosted or bundled offline (ML L421 M9, L435 D8, verified). Wire format and relay are inferred and belong with P09.
- Place names on the map come from the employer's named places; unnamed points show coordinates. Reverse geocoding without a third-party API is in appendix C (**inferred**).

## 7. Battery, permissions, vendors (decision 8)

**Decision 8: battery and vendor killers.**
- Onboarding order: notifications → foreground location → (background location only if decision 1's off-duty option is ever taken) → battery-optimisation exemption last; it never blocks (LG B6.2 L490; EI L163 verified). `ACTIVITY_RECOGNITION` is a runtime permission from Android 10 (LR P15, web) and is asked with foreground location (**inferred** placement).
- The exemption is re-offered while on duty (EI L163 verified; LG S2-11 L110). Per-vendor guidance covers Xiaomi autostart and app lock, Samsung sleeping apps, Huawei, Oppo (LR P13 [8], web). An FGS process is exempt from idleness under Doze (LR P11 [6]).
- The exemption permission is a Play-policy risk (LG B6.1 L489; LR P11 [6]: safety apps are an accepted use case, other uses are not guaranteed).
- The design must hold on Android 8, 10, 11, 12 and 14 rules together: about 20 % of devices are below Android 13 (LR P14 [19], web). Approximate-only grants (Android 12+) must be handled: the geofence verdict then returns unknown (accuracy over 100 m) and a permission flag is raised (§5) (**inferred** from LR P9 and EI L147-154).
- BSSID evidence reads the connected Wi-Fi network rather than scanning, so the scan limits of ML L174 (4 per 2 min foreground, 1 per 30 min background, verified) do not bind (**inferred**).

## 8. From the learning

| Choice | Record points it rests on |
|---|---|
| Duty explicit; location FGS started from a visible tap; no background permission | P8, P9, P10 [3, 7] |
| Two-state sampler; HIGH ~5 s moving, BALANCED 5 min stationary; batching when not watched | P6, P7, P17, P20, P22 [1, 2, 13, 14, 17, 18, 20] |
| Transitions by the Activity Recognition Transition API + stop timer + 200 m exit | P15, P17, P18 [5, 13, 14] |
| Stop = ~100 m for ≥5 min; trips between stops; gap handling | P19, P21 [15, 21] |
| Fix ordering by monotonic time; `isMock`; accuracy as a 68 % radius in the verdict | P5 [12] |
| Trust filter on distance (accuracy, implied speed) | P20, P21 [14, 20, 21] |
| Geofence confirmation with a fresh fix; fix time not alert time; re-registration; radius ≥100-150 m | P4, P16 [4] |
| Places only on duty; 100-geofence cap not binding | P16 [4, 14] |
| Doze, standby buckets, WorkManager ruled out | P11, P12 [6, 7] |
| Vendor guidance and battery exemption | P11, P13 [6, 8] |
| Version spread handled together | P14 [19] |
| State persisted and recovered on low-RAM phones | P23 [18] |
| Fused provider preferred over LocationManager (allowed under A7 by the user's ruling of 2026-12-05, §4.1) | P4 [1, 12] |
| GNSS accuracy limits (dense streets are a risk, not a conclusion) | P1, P2, P3 [9, 10, 11] |
| iOS only as the employer's viewer | P24 [16] |

## 9. Proposals (X3; written, never applied)

- **P-a. A real time-in-zone dwell rule** (Geofence DWELL with a loitering delay) for waiting at a school or office. EMS approximates dwell with the re-check, debounce and pings (LG S2-09 L108); the platform has DWELL (LR P16 [4]).
- **P-b. An optional cheap BLE beacon in the car, later**, to prove the phone is in the vehicle and to start trips. A4 allows hardware later. Basis: ML L85, L431 D4 (verified); the hardware decision P-4 (TD L21).
- **P-c. Optional trip share for a family member on school runs, later** (ML L448 L8, verified).

## Appendix A. Requirements

| Id | Requirement (one testable sentence) | Release (R1 / later) | Source (path:line) | Depends on (U-id or other Id) |
|---|---|---|---|---|
| MOV-001 | Duty starts and stops only by the driver's tap, and each start or stop records a fix, its accuracy, `isMock`, the connected BSSID and the time. | R1 | ML L413 (M1); LG L129 (S3-01); LG L190 (S4-24) | A3, A9 (selfie slot: P24) |
| MOV-002 | No location is collected while off duty, and no "locate now" function exists. | R1 | ML L413; EI L242; ML L282 | MOV-001 |
| MOV-003 | A duty still open at the employer's configurable shift cap is never auto-closed; its `sampler_state` becomes `expired` and a flag is raised. | R1 | LG L190 (S4-24); LG L146 (S3-18); EI L242 | MOV-030 |
| MOV-004 | While on duty a persistent notification shows the on-duty state. | R1 | ML L282; LR P10 | MOV-005 |
| MOV-005 | Duty sampling runs in a `location`-type foreground service started from the driver's tap while the app is visible. | R1 | LR P10 [7]; LG L489 (B6.1) | A12 |
| MOV-006 | In the moving state the sampler requests HIGH priority at about 5 s, with batching allowed when no employer is watching live. | R1 | LR P20, P6; LG L172 (S4-06); A7 ruling (the user, 2026-12-05) | MOV-005; OBJ-1 |
| MOV-007 | In the stopped and waiting states the sampler requests BALANCED priority every 5 minutes. | R1 | LG L111 (S2-12); LG L167 (S4-01); EI L231-234; A7 ruling (the user, 2026-12-05) | MOV-005 |
| MOV-008 | Moving/stopped transitions use the Activity Recognition Transition API, a 5-minute stop timer and a ~200 m exit check. | R1 | LR P15, P17, P18; ML L127, L88 | MOV-006, MOV-007 |
| MOV-009 | A stop is recorded when the driver stays within ~100 m for ≥5 minutes or STILL lasts past the stop timer. | R1 | LR P19 [15] | MOV-008 |
| MOV-010 | A trip record holds start, stop, waypoints, purpose, passengers and waiting time. | R1 | LG L189 (S4-23); LG L358 (S11-04); LG L170 (S4-04); EI L320 (map) | MOV-009; P25 (purpose) |
| MOV-011 | A stop away from the employer's home while on duty puts the driver in the "waiting" state. | R1 | LG L160 (S3-32); EI L259 | MOV-009, MOV-017 |
| MOV-012 | Trip distance is a path-sum that drops mock fixes, fixes over 50 m accuracy, segments under 10 m and segments over 35 m/s, and needs ≥5 samples. | R1 | EI L288-291 | MOV-010; P23 (mileage) |
| MOV-013 | A trip with a sampling gap over 2× cadence has its distance marked partial and the gap flagged. | R1 | ML L130; LG L144 (S3-16) | MOV-012, MOV-033 |
| MOV-014 | One trip-state authority on the phone ensures a trip cannot be started twice, online or offline. | R1 | LG L186 (S4-20); EI L315 (map) | MOV-010 |
| MOV-015 | A trip's arrival time is the fix time of the first confirmed inside verdict at its destination place, or the start of the ending stop for an unnamed destination, and is never moved by a later event. | R1 | LG L188 (S4-22); rule wording inferred | MOV-020 |
| MOV-016 | Leaving a place on duty prompts a trip start and entering home prompts a return, debounced 1 h and 10 min, by local notification. | R1 | LG L173 (S4-07); LG L318 (S10-05); EI L287 | MOV-019 |
| MOV-017 | An employer can define many named circular places (home, parking spot, office, school, frequent destinations). | R1 | LG L116-117 (S2-17, S2-18); LG L360 (S11-06); EI L183-186 | A4 |
| MOV-018 | Places can be polygons. | later | LG L118 (S2-19) | MOV-017 |
| MOV-019 | Places are registered with the OS (`GeofencingClient`) only while on duty, and re-registered at every duty start, after reboot, after data clear and on `GEOFENCE_NOT_AVAILABLE`. | R1 | EI L141; LR P16 [4]; A7 ruling (the user, 2026-12-05) | MOV-001; OBJ-4 |
| MOV-020 | Every OS geofence event is confirmed with a fresh HIGH fix and judged unknown / inside (d+a ≤ r) / outside (d−a > r), unknown when accuracy is missing, ≤0, >100 m or mock. | R1 | EI L147-154; LG L102 (S2-03); LG L381 (S12-02) | MOV-019 |
| MOV-021 | A BSSID match from the place's list promotes an unknown verdict to inside on crossings only. | R1 | EI L147-154; LG L100 (S2-01) | MOV-020 |
| MOV-022 | Departure needs the fix beyond max(1.5 r, r + 40 m); repeat events of one kind are debounced 3 min; one 20 s re-check precedes a contradiction; contradicted crossings are stored with `confirmed=false`. | R1 | LG L101-104 (S2-02 to S2-05); EI L143-146 | MOV-020; OBJ-9 |
| MOV-023 | A presence event's time is the confirming fix's time, not the OS alert's time. | R1 | ML L326; LR P16 | MOV-020 |
| MOV-024 | A place's radius defaults to 150 m. | R1 | LG L100 (S2-01); ML L324; LR P16 | MOV-017; OBJ-6 |
| MOV-025 | The phone-side arrival check warns and never blocks the driver. | R1 | LG L208 (S5-11); GS L80 (G-40) | A8 |
| MOV-026 | The employer app lets the employer place and edit places on a map (screen named only). | R1 | LG L112 (S2-13); LG L510 (B7.8) | A2, X1 |
| MOV-027 | A shift holds start, end, a weekday mask and a grace (default 10 min), and may be overnight or split. | R1 | EI L218; EI L223-230; LG L510 (B7.8) | — |
| MOV-028 | Each shift day is classified present (first place reached within grace), late (reached after grace) or no-show (no duty start in the shift window). | R1 | EI L186, L223-230, L247, L256; LG L119 (S2-20) | MOV-027, MOV-020; Assumption AS-5 |
| MOV-029 | Nothing is tracked on a rest day unless the driver starts duty. | R1 | ML L282 | MOV-027 |
| MOV-030 | Corrections to a day are new events with a reason and never overwrite. | R1 | EI L199, L219 | MOV-028 |
| MOV-031 | `duty_intervals` and `sampler_state` port with EMS's logic and tests. | R1 | LG L144-146 (S3-16 to S3-18); LG L63 (MV-2); LG L383 (S12-04); EI L231-234 | MOV-007 |
| MOV-032 | Time outside the home place is reconciled against trips and is not flagged as away. | R1 | LG L157-158 (S3-29, S3-30); LG L145 (S3-17); EI L256-257 | MOV-010, MOV-031 |
| MOV-033 | Coverage gaps, a silent or stale sampler, permission or location-setting changes, contradicted crossings, a passed shift cap and mock fixes are raised as evidence flags to the employer with no driver explanation field. | R1 | A8; ML L130; LG L492 (B6.4); GS L42 (G-02) | MOV-031; P26 |
| MOV-034 | The duty badge shows neutral, not a guessed state, when offline or loading. | R1 | LG L492 (B6.4) | MOV-031 |
| MOV-035 | The employer sees the driver's live position through the product's own relay only while the driver is on duty. | R1 | A7; EI L721 (map) | MOV-001; P09 |
| MOV-036 | The location trail is stored compactly on the driver's phone for 90 days and fetched by the employer on demand. | R1 | A10; LG L138 (S3-10) | P09; OBJ-5 |
| MOV-037 | Each ping stores `captured_at` and `received_at` and is ordered by monotonic elapsed time. | R1 | LG L138 (S3-10); LR P5 | — |
| MOV-038 | Map tiles come from a self-hosted or bundled offline source. | R1 | ML L421 (M9), L435 (D8) | A7; P09 |
| MOV-039 | Onboarding asks notifications, then foreground location (with activity recognition), then the battery exemption last, and never blocks. | R1 | LG L490 (B6.2); EI L163 | A12 |
| MOV-040 | The battery-exemption request is re-offered while on duty, with per-vendor guidance. | R1 | LG L110 (S2-11); EI L163; LR P13 [8] | MOV-039 |
| MOV-041 | A local notification at shift start reminds the driver to start duty; arrival prompts fire only on duty. | R1 | LG L317 (S10-04); reading inferred | MOV-027 |
| MOV-042 | The employer app offers today, a monthly grid, a day detail and a trip detail with provenance captions (screens named only). | R1 | LG L130 (S3-02); LG L324 (S10-11); LG L511 (B7.9) | X1 |
| MOV-043 | Presence events are stored as arrive/depart with `confirmed`. | R1 | LG L137 (S3-09) | MOV-022 |
| MOV-044 | A real time-in-zone dwell rule marks waiting at a place (proposal P-a). | later | LG L108 (S2-09) | MOV-011 |
| MOV-045 | Data that syncs late marks the pay windows it touches. | R1 | GS L45 (G-05) | P26 |
| MOV-046 | No Google Maps cloud API (map tiles, geocoding or reverse geocoding, directions, Roads / snap-to-road, Places) is called by the driver app or the employer app. | R1 | A7 (PT L83); A7 ruling (the user, 2026-12-05); §4.1 | MOV-038 |

## Appendix B. Data

| Entity | Fields | Created by | Seen by (driver / employer / product server / nobody) | Retention suggested |
|---|---|---|---|---|
| Duty session | id, driver, start/stop fix, accuracy, isMock, BSSID, start/stop times, selfie ref (P24), shift ref, end reason (driver / still open at cap) | driver's tap | driver, employer | 2 years (attendance, A10) |
| Ping | duty id, lat, lon, accuracy, speed, isMock, elapsed time, captured_at, received_at, sampler state | sampler FGS | driver, employer (on fetch) | 90 days (trail, A10) |
| Presence event | place id, kind (arrive/depart), verdict (inside/outside/unknown), confirmed, confirming fix, fix time, alert time | geofence handler | driver, employer | 2 years |
| Place | id, employer, name, kind (home/parking/office/school/frequent), centre, radius (default 150 m), BSSID list, polygon (later) | employer | driver (own phone), employer | while active; 2 years after last use (inferred) |
| Shift | driver, start, end, weekday mask, grace, overnight/split, cap | employer | driver, employer | 2 years after replaced (inferred) |
| Trip | id, duty id, start/stop times, start/stop place, purpose, passengers, waiting time, distance, partial flag, sample count | trip engine | driver, employer | summary 2 years; its waypoints follow the ping rule (90 days) |
| Stop | trip ids before/after, centre, start, end, place id or none, waiting flag | trip engine | driver, employer | 2 years with its trip |
| Waypoint | trip id, fix ref, kind (stop, errand point) | trip engine | driver, employer | 90 days |
| Day record | driver, date, verdict (present/late/no-show/rest), duty_intervals, coverage %, corrections | classify_day | driver, employer | 2 years |
| Flag | kind (§5 table), time range, evidence refs, raised at | coverage / geofence / sampler logic | driver, employer | 2 years (evidence for pay decisions, A8) |
| Live position | driver, fix, time | sampler, on duty | employer; product server relays only | not stored by the relay (inferred) |

Storage is on the driver's phone; the employer's phone holds fetched copies (A7, A10). The product server stores none of these in R1 (A7); the 2-3-year server goal of A10 is later and belongs to P09.

## Appendix C. Cloud and device dependencies

| Need | Option without a third-party cloud API | Option with one | Recommendation |
|---|---|---|---|
| Position fixes | AOSP `LocationManager` (GPS provider only): no Google service, higher stopped-state battery, slower first fix, weak indoors (§4.1) | Google Play services fused provider: on-device library, but its Wi-Fi/cell positioning is resolved with Google's location service (LR P4, P6: BALANCED is "Wi-Fi + cell") | Fused provider: the phone's own location services, allowed under A7 by the user's ruling of 2026-12-05 (§4.1); the GPS provider is the fallback |
| Geofencing | own on-device distance check against the places on each fix (works only while sampling, which is always true on duty) | Play services `GeofencingClient` (triggers mostly from network location, LR P16) | `GeofencingClient` per decision 4, allowed under A7 by the user's ruling of 2026-12-05 (§4.1); the own check is the fallback |
| Activity recognition | none equivalent in AOSP; speed thresholds from fixes as a fallback | Play services Activity Recognition Transition API (on-device) | Transition API per decision 2 |
| Live position relay | the product's own small relay (A7) | Firebase Cloud Messaging / a hosted realtime service | Own relay; push only if skipping costs more than it saves (A7); P09 decides |
| Map tiles | self-hosted or bundled offline tiles (ML L421, L435) | Google Maps / Mapbox | Self-hosted or offline |
| Reverse geocoding | the employer's named places; offline OSM-derived data later (inferred) | Google / Mapbox geocoding | Named places in R1; no third-party geocoder |
| Map matching | none in R1; on-device matching later (inferred) | Mapbox / Google snap-to-road (ruled out, A7) | None in R1 (OBJ-1) |
| Prompts and reminders | local notifications (LG S10-04 L317: need no server) | push | Local notifications |
| Time source | device monotonic and wall clock; P22 owns tamper checks | network time APIs | Device clocks; integrity in P22 |

## Appendix D. Assumptions and open risks

Every claim about behaviour on drivers' phones below is a candidate, not a conclusion: "Code yields candidates; device evidence yields conclusions" (DOC L157). The test-fleet phones are decision P-29 (TD L46). Certainty levels for legal points are stated.

### D.1 Assumptions

| Id | Assumption | If not |
|---|---|---|
| AS-1 | Assumes duty is always started by the driver. | If the employer wants automatic duty, background location is needed and the Play-policy and legal risks (R-7, R-8) rise; decision 1 changes. |
| AS-2 | Assumes the first place of the day is the employer's home. | The employer picks the attendance place per shift (a field on Shift). |
| AS-3 | Assumes one driver per phone. | Per-driver sessions on one phone are needed. |
| AS-4 | Assumes the live map is wanted only on duty. | Decision 1 breaks. |
| AS-5 | Assumes a duty that starts but never reaches the first place in the shift is "late" until arrival and, if never reached, "present, not at place" with a flag (the decisions do not define this case; successor's reading, inferred). | The classification gains a fourth verdict or the employer chooses per shift. |
| AS-6 | Assumes the shift cap defaults to EMS's 14 h (LG S3-18 L146). | Only the default changes; it is configurable. |

### D.2 Open risks from P21's hand-over

| Id | Risk | Basis | What would settle it |
|---|---|---|---|
| R-1 | Battery cost of a duty-long location FGS with HIGH while moving, on budget phones. Learning gaps: no measured energy source; GNSS duty cycling unstudied; only AOSP example currents (gps.on 50 mA). | LR P22 [17]; LR Gaps L63-64 | field measurement on P-29 phones (build/field-test phase) |
| R-2 | OEMs kill the FGS (Xiaomi, Oppo, Vivo, Tecno, Samsung). Learning gap: HyperOS, current ColorOS, vivo, realme, Tecno pages not studied. | LR P13 [8]; LR Gaps L65-66 | P-29 device test; vendor page study |
| R-3 | Geofence alert latency (2-6 min) and missed alerts with Wi-Fi off or no data link. | LR P16 [4] | device test |
| R-4 | GNSS error in dense Pakistani streets. Learning gaps: no metre-level error budget; no A-GNSS or TTFF figures. | ML L130 (UNVERIFIED in ML); LR P1-P3; LR Gaps L62 | field test |
| R-5 | Activity Recognition latency on budget phones: no published figure. | LR P15 [5] | device test |
| R-6 | Low-RAM (Go) phones kill processes. Learning gap: no location-specific low-cost data. | LR P23 [18]; LR Gaps L65 | device test |
| R-7 | Play policy: background location, monitoring-app declaration, battery exemption. | A12; LG B6.1 L489; LR P9, P11 | Play review at release |
| R-8 | Legal: tracking an employee on a personal phone in Pakistan. Certainty: unknown. Punjab's Domestic Workers Act sets a weekly rest day, but whether drivers are covered is UNVERIFIED in the source. | ML L280 (verified by the successor while reading L282); P28 owns | P28 |
| R-9 | A phone left behind or carried in another car cannot be seen. Mitigation is P-b. | ML L135 | P-4 hardware decision (TD L21) |
| R-10 | Spoofing is out of this paper (P22 owns); P21 only consumes `isMock` and accuracy gates. | EI L148, L288 | P22 |
| R-11 | Late sync: offline phones land data days late; touched pay windows must be flagged. | GS G-05 L45 | P26 |
| R-12 | Transistor options outside GeoConfig were not read; the activity-interval defaults are unverified. | LR Gaps L67 | read the pages |
| R-13 | Android 12 approximate-location dialog details and Android 16 target-16 changes were not read. | LR Gaps L68 | read the pages |
| R-14 | Apple's capabilities page could not be read; iOS numeric figures unsourced (iOS matters only for the employer app, A2). | LR Gaps L69 | read the page |
| R-15 | No Battery Historian or Power Profiler method was read. | LR Gaps L70 | read the docs before the field test |
| R-16 | Kalman filter: only the overview was read; no outlier method beyond [14]'s thresholds. | LR Gaps L71 | study before any smoothing is built |
| R-17 | Low-cost phones' GNSS chip quality not covered in depth. | LR Gaps L65; LR P23 | field test |
| R-18 | EI lines cited only from the planner's map are unverified: L314-324, L392-393, L535-537, L594-607, L684, L717-721, L753-756, L772-775 (in this paper: L315, L320, L684, L721). The ledger rows that cite the same lines were read. | `archive\.harness\P21-STATE.md` L31 | read by range |

### D.3 The successor's objections (decisions kept; objections carried as named risks)

| Id | Objection | Basis | What would settle it |
|---|---|---|---|
| OBJ-1 | **The 5 s HIGH interval rests on map matching, which R1 does not do.** Snap-to-road services are ruled out (A7) and no on-device matcher is designed, so the stated basis (LR P20) does not apply; an elastic distance filter (LR P18) may give the same path-sum distance at lower battery cost. | LR P18, P20; §Ruled out | device comparison of path-sum distance and battery at 5 s vs an elastic filter |
| OBJ-2 | Settled by the user's ruling of 2026-12-05: the phone's location services, including the fused provider and `GeofencingClient`, are not third-party cloud APIs under A7; Google Maps cloud APIs are (§4.1). | A7; §4.1 | — |
| OBJ-3 | **Restart after a kill needs background location.** A location FGS started from the background needs `ACCESS_BACKGROUND_LOCATION` (while-in-use rule); without it, after an OEM or low-memory kill the sampler cannot restart until the driver reopens the app. The result is a coverage gap (flagged, §5), not silent loss. | LR P10, P13, P23 | P-29 device test; if gaps are frequent, a proposal to request background location (Play risk R-7) |
| OBJ-4 | **Duty started inside a place.** An ENTER transition may not fire for a place the phone is already inside when the place is registered; presence at duty start must be judged from the duty-start fix (or the initial-trigger option). | LR P16 [4]; inferred | build test |
| OBJ-5 | **The only copy of the trail is on the monitored party's phone** (A10). Uninstalling or clearing data destroys 90 days of evidence before the employer fetches it. | A10; inferred | P09 (sync and copies), P22 (integrity) |
| OBJ-6 | **EMS's place editor defaulted to 80 m** (LG B7.8 L510), below the documented 100 m minimum (ML L324); the editor should default to 150 m and refuse less than 100 m. | LG L100, L510; ML L324 | P08/P09 adopt the floor |
| OBJ-7 | **The rest-day rule relies on the weekday mask alone**; holidays and swapped rest days have no representation. | EI L218; inferred | the workflow paper (P25) |
| OBJ-8 | Source discrepancy on the minimum radius: ML L324 gives 100 m (and calls 100-150 m UNVERIFIED as current), LR P16 [4] gives ≥100-150 m. No design effect at 150 m. | ML L324; LR P16 | none needed |
| OBJ-9 | **The 20 s re-check was tied to Android's ~30 s headless budget** (LG S2-04 L103); under a duty-long FGS that budget no longer binds and the constant needs re-validation. | LG L103 | device test |


## Journal (decisions / ruled out / corrections)

**Decisions** (P21's, written as made): 1 duty explicit; 2 two-state sampler; 3 trips first-class; 4 places by on-device geofencing; 5 present / late / no-show and rest days; 6 coverage honesty ported; 7 live map and trail without third-party cloud; 8 battery and vendors. The successor added, marked inferred, only what the ledger rows required to be stated: the arrival-anchor wording (MOV-015, LG S4-22), the shift-start reminder in place of off-duty geofence prompts (MOV-041, LG S10-04), connected-BSSID reading, and approximate-grant handling.

**Ruled out** (P21):
- Tracking off duty, or any "locate now" (ML L413 M1; EI L242).
- WorkManager or alarm-driven sampling for trips: pausable, deferred by Doze, about 10-min work limits (LR P11-P12 [6, 7]).
- Cloud geofencing, snap-to-road or third-party location APIs (A7; EI L121-122 map, unverified; EI L167).
- Driving-behaviour scoring in R1 (EI L684, map).
- One fence per employer (EI L175; LG S2-16 L115).
- Auto clock-out or auto punch (EI L242).

**Corrections:**
- All four unchecked ML citations were read by range and confirmed (§0.1); ML L324 carries the radius note (OBJ-8).
- The EI map-only lines stay unverified (R-18).
- The hand-over planned "Appendix A traced to the ledger rows": every P21-owned ledger row was re-read by grep and traced (S2-11, S2-13, S3-01, S3-02, S3-09, S3-10, S4-04, S4-06, S10-04, S10-11, S11-06, S12-02, S12-04, B7.8 and B7.9 were not in the hand-over's decisions and are now in appendix A).
- Repair of review finding B-LOC-1 (`archive\docs\product\reviews\P12-design-review-all.md` L28-32), one round. A first repair made the platform GPS provider the default; the orchestrator then relayed the user's ruling of 2026-12-05 ("anything related to google maps counts as a third party cloud api, not the location services inside the phone though"), which outranks it, and that first repair was reverted. Result: the fused provider and `GeofencingClient` stay the default, with the ruling as their A7 basis (§3, §4, §4.1, appendix C, OBJ-2); no Google Maps cloud API is used anywhere (new MOV-046). Nothing else changed; the review's non-breaking items stay listed there.

DONE 2026-12-05 16:58:50 +05:00
