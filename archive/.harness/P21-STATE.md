# P21-STATE: hand-over of P21 step 2 (location-presence)

Session: `analyse: P21 learn-location-presence` (Opus, high), kind analyse. Written past the window line (window-ceiling hook: context 264-280 K against a 245-248 K line), by the orchestrator's instruction of 2026-12-05. The step-2 deliverable was not written; a successor writes it from this file.

## Work in hand

- Step-2 brief: `C:\Users\User\OneDrive\Documents\My Driver\docs\plan\briefs\P21-step2.md` (L1-77). The orchestrator's message of the same day overrides its §7-§8: at most 22 tool calls; no helper (the author reads the map-cited source lines by range, about 30 K tokens at most); one drafting pass (at most 3 Write/Edit calls); every learning gap goes into appendix D as a named open risk; token limit 9.0 M.
- Deliverable to write: `C:\Users\User\OneDrive\Documents\My Driver\docs\product\design\LOCATION-PRESENCE.md`
- Learning record (step 1, DONE): `C:\Users\User\OneDrive\Documents\My Driver\docs\learning\P21-learning-record.md`. In this file, [n] is a resource row and P1-P24 are its "What I now hold" points. Its "Gaps" section lists the learning gaps that must become named open risks.
- Usage: learning step about 2.8 M (the orchestrator's figure); step 2 used 13 tool calls before the line.

## Inputs read in step 2 (all by the author's own Read; verified)

| Input | Lines read | Use |
|---|---|---|
| `docs\plan\briefs\P21-step2.md` | L1-77 | the task |
| `docs\plan\product-timeline.md` | L15-94 | §1.1 product statement L17; §1.3 L21-26; §2.1 ownership L30-43; §2.2 appendix contract L45-49; §2.4 L53; §2.7 reviews L59; §3.0 answers L67-93 (A1-A12 at L77-88, X1-X3 at L91-93) |
| `docs\plan\work\replan\domains-ei.md` | L8-87 (L01 section) | map only, never cited |
| `docs\plan\work\replan\domains-ml.md` | L9-35 (L01 section) | map only, never cited |
| `docs\plan\work\replan\timeline-partD.md` | grep for L01: L21 (P-4: vehicle hardware, S:L429), L46 (P-29: test-fleet phones, S:L472) | gating decisions |
| `docs\product\EMS-PORT-LEDGER.md` (DONE 2026-12-05 16:33:49, 661 lines) | grep "P21": rows MV-2 L63; S2-01..S2-05 L100-104; S2-09 L108; S2-11 L110; S2-12 L111; S2-13 L112; S2-16..S2-20 L115-119; S3-01 L129; S3-02 L130; S3-09 L137; S3-10 L138; S3-16..S3-18 L144-146; S3-29 L157; S3-30 L158; S3-32 L160; S4-01 L167; S4-04 L170; S4-06 L172; S4-07 L173; S4-20 L186; S4-22 L188; S4-23 L189; S4-24 L190; S5-11 L208; S10-04 L317; S10-05 L318; S10-11 L324; S11-04 L358; S11-06 L360; S12-02 L381; S12-04 L383; B6.1 L489; B6.2 L490; B6.4 L492; B7.8 L510; B7.9 L511 | the R1 port list owned by P21; appendix A traces to these |
| `docs\product\EMS-GAP-SCAN.md` (DONE 2026-12-05 15:04, 265 lines) | grep "P21": G-40 L80 (phone arrival gate, P21); G-05 L45 (late-sync audit, P26, "also P21"); G-02 L42 (evidence flags on pay, P26, flags come from P21) | |
| `docs\scout\ems-feature-inventory.md` | L138-292 | geofence §2 (L140-190), attendance §3 (L194-259), pings §4.1 (L265-270), travel §4.2 to path-sum (L272-292) |
| `docs\research\market-landscape.md` | L83-135, L410-456 | mileage apps L83-85; Life360 L88-91; attendance products L94-99; ride-hailing L102-108; phone-only limits L127-135; M1-M11 L413-423; D1-D9 L428-436; L1-L8 L441-448; Q1-Q3 L454-456 |

**Unchecked citations** (taken only from the domains-ml map; the successor reads each by range before citing it as verified, or marks it "map, unverified"):
- ML L174: Android 9+ Wi-Fi scans limited to 4 per 2 min in the foreground and 1 per 30 min in the background; iOS has no public Wi-Fi scan API.
- ML L254: ELD personal conveyance records at reduced precision (about a 10-mile radius) while off duty.
- ML L282: no tracking on rest days (matches the UAE 12-hour rest rule and the Saudi 10-hour cap).
- ML L324-326: Android allows 100 geofences per app and recommends a 100 m minimum radius; Google advises about 5-minute responsiveness and BALANCED or LOW power in the background; iOS allows 20 regions; "a household app needs only a few geofences... record the GPS fix time, not the alert time".
- EI lines cited only from the domains-ei map: L314-324, L392-393, L535-537, L594-607, L684, L717-721, L753-756, L772-775.

## The eight design decisions (with citations)

1. **Duty is explicit, never inferred.** Duty starts and ends only by the driver's action: an on-duty toggle with a persistent notification. Location is collected only on duty. A forgotten off-duty is never auto-punched, and EMS's 14 h failsafe becomes a configurable shift cap. Basis: ML L413 (M1), ML L96 (QuickBooks: off-clock points used only for entry, never shown), EI L236-242 (four privacy layers, "never auto-punched"), ledger S4-24 L190, A3; record P8 and P10. Verified.
   - Mechanism: a `location` foreground service for the whole duty, started from the driver's tap while an activity is visible. This avoids the Android 12 background-start ban and the while-in-use rule (record P10, [7]; Android 14 needs FOREGROUND_SERVICE_LOCATION). Inferred from the docs; behaviour on drivers' phones is an open risk.
   - ACCESS_BACKGROUND_LOCATION is not needed if geofences are registered only on duty (see 4). If the successor wants presence events off duty, it is needed and becomes a Play-policy risk (record P9).
2. **Two-state sampler inside duty (moving / stationary).** It replaces EMS's fixed 5-min Balanced ping and its 20 s / 50 m High travel sampler with a 4 h failsafe (EI L265-268, L283-286).
   - Moving: HIGH priority, about a 5 s interval. The basis is map-matching quality, 1-10 s, best about 5 s (record P20, [20]). Batching (`maxUpdateDelay`) is allowed when nobody watches live (record P6).
   - Stationary: BALANCED, a 5-min ping. The EMS cadence is kept as the basis of the interval algebra (EI L231-234; ledger S4-01 L167, S2-12 L111).
   - Transitions: the Activity Recognition Transition API (IN_VEHICLE / STILL / ON_FOOT), plus a stop timer (default 5 min) and a check that the device has left about 200 m of the stop. Basis: record P15, P17, P18, [13], [14]; ML L127 (Driversnote ends a trip after ~15 min without driving), ML L88 (Life360 ≥0.5 mile and >15 mph).
3. **Trips are first-class.**
   - A trip is movement between two stops. A stop is staying within ~100 m for ≥5 min (the staypoint rule; record P19, [15]), or activity STILL past the stop timer.
   - "Waiting" is a stop away from home while on duty, a new duty state (EI L259; ledger S3-32 L160).
   - A trip has start, stop, waypoints and purpose (EI L320 via map; ledger S4-23 L189, S11-04 L358).
   - Distance is a path-sum with the EMS trust filter: mock fixes dropped, accuracy ≤50 m, ≥5 samples, segments under 10 m and over 35 m/s skipped (EI L288-291). Gaps are flagged (ML L130).
   - One trip-state authority on the phone (fixes EI L315, ledger S4-20 L186); the arrival-anchor rule is stated explicitly (ledger S4-22 L188).
   - Trip-start and return prompts come from place exit and enter (EI L287; ledger S4-07 L173, S10-05 L318).
4. **Places and attendance by on-device geofencing.**
   - Android GeofencingClient with many named places per employer: home, parking spot, office, school and frequent destinations (EI L183-186; ledger S2-17 to S2-20, L116-119). Circles in R1; polygons later (S2-19).
   - Places are registered only while on duty and re-registered at duty start, since Android drops geofences on reboot (EI L141). The 100-per-app limit does not bind (record P16; ML L326 unchecked).
   - Each OS event is confirmed with a fresh HIGH fix and judged by the R1 three-state verdict (EI L147-154):
     - unknown if the accuracy is missing, ≤0, over 100 m, or the fix is a mock;
     - inside if d+a ≤ r;
     - outside if d−a > r;
     - otherwise unknown;
     - a Wi-Fi BSSID match promotes unknown to inside on crossings only.
   - EMS's other constants are kept (EI L143-146; ledger S2-02 to S2-05 L101-104):
     - departure needs the fix beyond max(1.5r, r+40 m);
     - a 3-min debounce of repeat events;
     - one 20 s re-check;
     - contradicted crossings are kept as evidence with confirmed=false.
   - The time recorded is the fix time, not the alert time, because alert latency is 2-6 min (record P16; ML L326 unchecked).
   - Default radius 150 m (ledger S2-01 L100; record P16 ≥100-150 m). The phone-side arrival gate warns and never blocks (ledger S5-11 L208, G-40 L80).
5. **"Comes / does not come" and rest days.**
   - Arrival at the first configured place (the employer's home by default; EI L186, ledger S2-20 L119) within the shift's grace counts as present. Arrival after start + grace counts as late. No duty start in the shift window counts as no-show.
   - The shift has start, end, a weekday mask and grace (default 10 min) (EI L218). Rest days come from the weekday mask, and nothing is tracked on a rest day unless the driver starts duty (ML L282 unchecked).
   - `classify_day` ports with overnight and split shifts made representable (EI L223-230, L247, L256). Corrections are new events with a reason (EI L199, L219).
6. **Coverage honesty ports as it is.**
   - `duty_intervals` (inside / outside / no_data for a gap over 2× cadence / unknown) and `sampler_state` (not_expected, expired, unknown_fence, pending, ok, stale, silent; never "ok" without evidence) port unchanged (EI L231-234; ledger S3-16 to S3-18 L144-146, MV-2 L63).
   - "Away" is reconciled against trips instead of flagged (EI L256-257; ledger S3-29 L157, S3-30 L158).
   - Gaps, a silent sampler and permission or location-setting changes become evidence flags shown to the employer, never driver explanations (A8; ML L130 "gaps... are themselves a flaggable signal"; EMS honest-unknown badge, ledger B6.4 L492).
7. **Live map and trail with no third-party cloud** (A7, A10).
   - Live position goes from the driver's phone to the employer's phone through the product's own relay, without Google push where avoidable (A7). It is live only while the driver is on duty.
   - The trail is kept for 90 days on the driver's phone in a compact form (A10) and fetched by the employer on demand.
   - Map tiles are self-hosted or bundled offline (ML L421 M9, L435 D8). Wire format and relay are inferred; they belong with P09 / architecture.
   - The real-time channel need is EI L721 (map only).
8. **Battery and vendor killers.**
   - Onboarding order: notifications → foreground location → (background location only if decision 1's off-duty option is taken) → battery-optimisation exemption last; it never blocks (ledger B6.2 L490; EI L163).
   - The exemption is re-offered while on duty (EI L163). Per-vendor guidance covers Xiaomi autostart and app lock, Samsung sleeping apps, Huawei, Oppo (record P13, [8]).
   - The exemption permission is a Play-policy risk (ledger B6.1 L489; record P11, [6]: safety apps are an accepted use case, other uses are not guaranteed).

## Ruled out

- Tracking off duty, or any "locate now" (M1 ML L413; EI L242).
- WorkManager or alarm-driven sampling for trips: pausable, deferred by Doze, about 10-min work limits (record P11-P12, [6], [7]).
- Cloud geofencing, snap-to-road or third-party location APIs (A7; EI L121-122 via map, L167).
- Driving-behaviour scoring in R1 (EI L684 via map).
- One fence per employer (EI L175; ledger S2-16 L115).
- Auto clock-out or auto punch (EI L242).

## Proposals (X3; written, never applied)

- **P-a.** A real time-in-zone dwell rule (Geofence DWELL with a loitering delay) for waiting at a school or office (ledger S2-09 L108; record P16).
- **P-b.** An optional cheap BLE beacon in the car later, to prove the phone is in the vehicle and to start trips. A4 allows hardware later. Basis: ML L85, L431 D4; P-4 hardware decision, timeline-partD L21.
- **P-c.** Optional trip share for a family member on school runs, later (ML L448 L8).

## Open risks for appendix D (every learning gap included)

Device evidence is needed for every risk below (DOC §6: "code yields candidates; device evidence yields conclusions"). The test-fleet phones are decision P-29 (timeline-partD L46).

1. Battery cost of a duty-long location foreground service with HIGH while moving, on budget phones. Learning gaps: no measured energy source, GNSS duty cycling unstudied. The record has only AOSP example currents (gps.on 50 mA) [17].
2. OEMs killing the foreground service: Xiaomi, Oppo, Vivo, Tecno, Samsung [8]. Learning gaps: HyperOS, current ColorOS, vivo, realme, Tecno not studied.
3. Geofence alert latency (2-6 min) and alerts missed with Wi-Fi off or no data connection on drivers' phones (record P16, [4]).
4. GNSS error in dense Pakistani streets (ML L130 UNVERIFIED). Learning gaps: no metre-level error budget; no A-GNSS or TTFF figures.
5. Activity Recognition latency on budget phones: no published figure [5].
6. Low-RAM (Go) phones killing processes (record P23). Learning gap: no location-specific low-cost data.
7. Play policy: background location, monitoring-app declaration, battery exemption (A12; ledger B6.1 L489).
8. Legal: tracking an employee on a personal phone in Pakistan; certainty unknown; P28 owns.
9. A phone left behind or carried in another car cannot be seen (ML L135). Mitigation is P-b.
10. Spoofing is out of this paper (P22 owns). P21 only consumes the `isMock` and accuracy gates (EI L148, L288).
11. Late sync: offline phones land data days late, and pay windows touched by it must be flagged (G-05 L45, P26).
12. Further learning gaps carried as named risks:
    - Transistor options outside GeoConfig were not read (the activity-interval defaults are unverified).
    - Android 12 approximate-location dialog details and Android 16 target-16 changes were not read.
    - Apple's capabilities page could not be read (iOS matters only for the employer app, A2).
    - No Battery Historian or Power Profiler method was read.
    - Kalman filter: only the overview was read.
    - The unchecked ML citations above.
13. Assumptions to write as "Assumes X; if not: Y":
    - Duty is always started by the driver. If not (the employer wants automatic duty), background location is needed and the Play/legal risk rises.
    - The first place of the day is the employer's home. If not, the employer picks the attendance place per shift.
    - One driver per household phone. If not, per-driver sessions are needed.
    - The live map is wanted only on duty. If not, decision 1 breaks.

## Planned outline of the deliverable (`docs\product\design\LOCATION-PRESENCE.md`)

0. Header: brief path, inputs, status.
1. Scope and the user's answers it rests on (A2, A3, A4, A7, A10, A12, X1-X3).
2. Duty model (decision 1) and its states: off, on duty / moving, on duty / stopped, waiting, plus a coverage state.
3. Sampling and the trip engine (decisions 2-3).
4. Places, geofence attendance, present / late / no-show, rest days (decisions 4-5).
5. Coverage honesty and evidence flags (decision 6).
6. Live map, trail storage and retention (decision 7).
7. Battery, permissions, vendors (decision 8).
8. "From the learning": one row per main choice with the record numbers it rests on (P6, P8-P20, P23).
9. Proposals (P-a, P-b, P-c).
10. Appendix A: Requirements, `MOV-` ids, release R1 / later, traced to the ledger rows above.
11. Appendix B: Data. Entities: duty session, ping, presence event, place, trip, stop, waypoint, day record, shift, flag.
12. Appendix C: Cloud and device dependencies (relay, tiles, reverse-geocoding without a third-party API, Activity Recognition and the fused provider being Google Play services).
13. Appendix D: Assumptions and open risks (the list above).
14. Journal (decisions / ruled out / corrections).
15. Done line.

Note for the successor: the fused provider, GeofencingClient and Activity Recognition are part of Google Play services, which runs on the device. Appendix C must say whether that counts as a "third-party cloud API" under A7. Recommended reading: on-device, so allowed; the alternative is AOSP LocationManager with no geofencing and no activity recognition, at a higher battery cost.

DONE 2026-12-05 16:37:43 PST
