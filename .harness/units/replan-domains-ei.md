# EI map onto candidate domains L01-L16

Source: `docs/scout/ems-feature-inventory.md` (817 lines as read). `EI:Lnn` below means `ems-feature-inventory.md:Lnn`. Quotes are short, from that line. No recommendations; facts and lines only. Digest not used. Whole of ORCHESTRATION.md and EI read.

Section line ranges in EI: Completeness L5-53; ranked list L55-70; Summary L72-85; §1 L89-124; §2 L128-190; §3 L194-259; §4 L263-324; §5 L328-377; §6 L381-410; §7 L414-476; §8 L480-505; §9 L509-522; §10 L526-583; §11 L587-610; §12 L614-642; Part B L646-816 (B1 L663-685, B2 L687-699, B3 L701-722, B4 L724-734, B5 L736-747, B6 L749-761, B7 L763-778, B8 L780-802, B9 L804-816).

---
## L01 background location, geofencing, attendance/trip detection, battery

Ranked / most valuable
- EI:L69 — rank 11 "Device and service principals with webhook ingest (B3.16)... hardware GPS tracker, an OBD-II dongle" (also L02, L15)
- EI:L79 — "1. The three-state geofence verdict rule (`backend/app/shared/verdict.py`)"
- EI:L80 — "2. The on-duty ping -> inside/outside/no_data/unknown interval algebra and sampler-liveness states"
- EI:L81 — "3. Route distance -> fuel, with breadcrumb path-sum, teleport filtering and a circuity fallback" (also L03)

§1
- EI:L96 — mobile: expo-location + expo-task-manager (background geofence), expo-battery, expo-intent-launcher (battery exemption)
- EI:L122 — "OS-level geofencing on the phone instead of a cloud geofence service"
- EI:L121 — haversine only, no snap-to-road API (also L11)

§2 Geofencing (L128-190)
- EI:L141 — fence definition, cached offline, `startGeofencingAsync`, re-register on foreground "because Android drops geofences on reboot"
- EI:L142-146 — enter/exit task: 3 min debounce, fix <= 100 m, departure beyond max(radius x 1.5, radius + 40 m), 20 s dwell re-check, contradicted crossings kept as evidence
- EI:L147-154 — server verdict R1 (inside d+a<=r, outside d-a>r, else unknown; BSSID promotion; "normative exactly as written"; JSON vector file)
- EI:L155 — "There is no time-in-zone dwell timer as such"
- EI:L156-160 — accuracy handling: 100 m ceiling, accuracy 0 = unknown, BSSID normalisation
- EI:L161-165 — battery: OS geofencing near-free; battery-optimisation exemption for Xiaomi/Oppo/Vivo; pings Balanced every 5 min
- EI:L167 — dependencies: ACCESS_BACKGROUND_LOCATION, no cloud geofencing API
- EI:L169-172 — tests (geofence.test.ts 295 lines; 272 backend attendance tests); "live in production... since mid-2026"
- EI:L174-178 — known limits: one fence per shop; flag-only never blocks; phone `evaluateFix` still raw point-in-radius; iOS unsupported
- EI:L180-190 — port verdict "PORTS WITH CHANGES. Effort M"; many fences, parking spot fence, polygons, constants to keep

§3 Attendance (L194-259)
- EI:L196-201 — punch with selfie, GPS, mock flag, BSSID, offline; board, grid, variance report; corrections as new events
- EI:L209-220 — data model: `attendance_event` insert-only, `attendance_presence_event`, `attendance_ping`, `attendance_shift`, `attendance_adjustment`
- EI:L223-230 — day rollup `classify_day` (holiday/absent/field/half/present, late flag, order_violation)
- EI:L231-233 — `duty_intervals`: inside/outside/no_data (gap > 2x cadence)/unknown; away flag at >= 30 outside minutes on a non-field day
- EI:L234 — `sampler_state`: not_expected, expired (14 h), unknown_fence, pending, ok, stale, silent
- EI:L235 — variance report: crossings and pings vs manual punches
- EI:L236-242 — privacy bounds on tracking, four layers incl. 14 h failsafe; "A forgotten clock-out is *never* auto-punched"
- EI:L244 — tests; "Mature and in production"
- EI:L246-251 — known limits: overnight shifts unrepresentable, payroll CSV frozen, leave workflow manager-only, ping backdate ceiling 240 h
- EI:L253-259 — verdict "PORTS WITH CHANGES. Effort M-L"; split/overnight shifts, away reconciled against trips, new duty state "waiting"

§4 Location and tracking (L263-324)
- EI:L265-270 — on-duty pings: cadence 5 min, Balanced, 1,000 queued (~9 days), captured_at window 240 h back / 2 min forward
- EI:L272-287 — job-travel breadcrumbs: punch kinds, sampler 20 s / 50 m High, 1,000-point ring, 4 h `MAX_TRAVEL_MS`, re-arm after app kill
- EI:L288-291 — trust filter (mock, accuracy > 50 m); path-sum needs >= 5 samples, skips < 10 m and > 35 m/s
- EI:L312 — tests for travel tracker, sync, state, queue, prompts
- EI:L314-317 — known bugs: offline depart punched twice corrupts route; `sendPunch` treats landed and queued the same; arrival anchor takes first `arrive_customer`
- EI:L319-324 — verdict M; "Generalise 'job travel legs' into trips"; sampler must run whole shift not 4 h

§6, §10, §11, §12
- EI:L392 — presence vs punch variance (passive crossings)
- EI:L393 — coverage honesty: no_data / unknown / silent, "never `inside`"
- EI:L535-537 — local geofence-triggered prompts, travel/return prompts debounced 1 h and 10 min, deep links (also L13)
- EI:L594 — need: trips first-class, "stop detection (dwell clustering) and an idle/waiting classification"
- EI:L596 — need: multiple geofences/named places, polygon option
- EI:L602 — need: driving-behaviour scoring; "Only a teleport filter at 35 m/s" (also L07)
- EI:L606 — need: iOS; "BSSID and mock flags do not exist on iOS" (also L09)
- EI:L607 — need: overnight/split shifts, on-call; unrepresentable in `classify_day` (also L05)
- EI:L618-623 — §12 rows: R1+BSSID; OS geofence monitoring; attendance/day rollup; pings->intervals; privacy bounds; travel breadcrumbs
- EI:L627 — (no; see L10)

Part B
- EI:L684 — B1.16 "No driving-behaviour scoring in v1": needs continuous accelerometer, "conflicts with the time-bounded tracking caps" (also L07, L08)
- EI:L717 — B3.13 outbox events for off-route/late alerts (also L13)
- EI:L718 — B3.14 versioned duty rules (shift edited in place rewrites past lateness) (also L05)
- EI:L719 — B3.15 corrections must be able to shorten a day (also L05, L06)
- EI:L721 — B3.17 no real-time channel; "live vehicle map for the employer wants SSE or WebSocket" (also L12)
- EI:L753 — B6.1 Android permission and foreground-service recipe; "Play Store restricts the battery-exemption permission"
- EI:L754 — B6.2 onboarding permission order (notifications, foreground, background, battery exemption last)
- EI:L755 — B6.3 headless task registration and cold-start deep links
- EI:L756 — B6.4 honest-unknown duty badge
- EI:L773-774 — B7.7/B7.8 per-day evidence detail; fence editor (map click, radius default 80 m, BSSID allow-list)
- EI:L772 — B7.6 month dot grid (attendance cells)

EMS anti-patterns / do-not-port touching L01
- EI:L177 — phone `evaluateFix` uses raw point-in-radius, not R1 (inconsistency)
- EI:L175 — "One fence per shop"
- EI:L249 — payroll CSV for a window frozen, cannot be regenerated (attendance output)
- EI:L247 — overnight shifts cannot be represented
- EI:L315 — offline depart can be punched twice
- EI:L322 — 4-hour sampler failsafe unfit for 12 h driving day
- EI:L718-719 — duty rules read live; correction cannot shorten a day (B3.14, B3.15)
- EI:L258 — selfie-by-default rule to drop/make optional

---
## L02 location spoofing / device integrity / tamper-evident records

Ranked / most valuable
- EI:L59 — rank 1 "Append-only staff ledger + hash chain + advances + PaymentRail... tamper-evident rail"
- EI:L69 — rank 11 device/service principals for "hardware GPS tracker, an OBD-II dongle or a fuel-card feed. Those are the strongest future anti-spoofing sources for fuel."
- EI:L82 — "4. The anti-spoof evidence model: mock-GPS flag, Wi-Fi BSSID, device-vs-server clock drift, trust windows, selfie, and 'flag, never block'"
- EI:L83 — "5. The hash-chained money ledger (`backend/app/features/attendance/chain.py`)"

§6 Anti-spoofing (L381-410), every row
- EI:L383 — principle "flag, never block; data with context, never an auto-accusation"
- EI:L387 — mock-location flag (`pos.mocked`) makes verdict unknown, excluded from fuel path-sum
- EI:L388 — Wi-Fi BSSID corroboration, promotes unknown to inside, never demotes
- EI:L389 — clock tampering: drift flagged >= 120 s; effective_time windows (24 h / 240 h / 48 h)
- EI:L390 — confidence-circle geofence
- EI:L391 — selfie as best-effort corroboration (also L04)
- EI:L392 — presence vs punch variance
- EI:L393 — coverage honesty
- EI:L394 — GPS teleport / jitter filter (35 m/s, 10 m)
- EI:L395 — origin sanity: depart punch far from fence replaced by fence centre
- EI:L396 — insert-only evidence, corrections as new events
- EI:L397 — hash-chained money log `staff_ledger_chain`, sha256, genesis 64 zeros, advisory lock, daily verify, head hash emailed as anchor, "tail truncation is detectable only against the anchor or backup"
- EI:L398 — idempotency against replay/double-pay
- EI:L399 — auth hardening (also L15)
- EI:L401-406 — "Not present": no Play Integrity/SafetyNet, root detection, device binding; no accelerometer/activity-recognition; no receipt OCR, pump photo or odometer photo; "No tamper detection on the phone's local queue: AsyncStorage is plain JSON"; "No signing of client payloads"
- EI:L408-410 — verdict "PORTS AS-IS (concepts) / WITH CHANGES (fuel). Effort M"; `chain.py` stdlib-only maps to `sha2` + `serde_json`

Other sections
- EI:L148 — verdict unknown when fix is a mock (§2 R1)
- EI:L152 — BSSID promotion "never applies to mock fixes"
- EI:L288 — trust filter drops mock fixes and accuracy > 50 m (§4)
- EI:L304 — clock trust: device time only within 48 h back / 2 min forward
- EI:L242 — never auto-punch a forgotten clock-out, "that would fabricate attendance evidence"
- EI:L563 — everything money covered by the hash chain (§10)
- EI:L603 — need: "Device-integrity anti-spoofing (Play Integrity, root/emulator detection, signed payloads, sensor-fusion plausibility)... a driver has strong motive to spoof location for fuel claims"
- EI:L592 — need: GPS-distance vs odometer-delta reconciliation (also L03)
- EI:L593 — need: anomaly flags vs km/L baseline, "core of fuel anti-fraud" (also L03)
- EI:L624-625 — §12 rows: anti-spoof flags, clock trust; hash-chained ledger + external anchor "Ports as-is"

Part B
- EI:L681 — B1.13 lock write paths before a metric drives pay (`void_payment` open to any technician)
- EI:L691 — B2.1 bill revisions with single writer, chain entry
- EI:L694 — B2.4 idempotent payment, void stamps `voided_by`/`voided_at` from DB clock, chain entry
- EI:L708 — B3.4 hash covers creation-immutable fields only (a void mutates a flag)
- EI:L709 — B3.5 consent event log (provability) (also L08)
- EI:L720 — B3.16 machine principals, device registry, tracker integration, `source` discriminator on evidence (also L15)
- EI:L740 — B5.1 verify evidence by bytes not client claims (also L04)
- EI:L742 — B5.3 canary-guarded sweep (also L12)
- EI:L786 — B8.3 two-session race tests and lock techniques
- EI:L812 — B9 WhatsApp: HMAC webhook verification kept for tracker webhooks

EMS anti-patterns / do-not-port touching L02
- EI:L402-406 — absence list above (no attestation, no payload signing, plain-JSON queue)
- EI:L397 — tail truncation only detectable against anchor
- EI:L681 — `void_payment` was open to any technician
- EI:L719 — manual correction rows trip no flag; correction can leave 14.8 h paid
- EI:L709 — out-of-order replay of old `given` re-grants consent (B3.5)
- EI:L741 — bytes replaceable within 600 s upload URL window (B5.2)
- EI:L740 — `head_size()` returned None for both "missing" and "R2 down" (B5.1 lesson)

---
## L03 fuel and mileage reconciliation

Ranked / most valuable
- EI:L81 — "3. Route distance -> fuel, with breadcrumb path-sum, teleport filtering and a circuity fallback"
- EI:L63 — rank 5 "Each fuel claim, cash hand-over or bonus has one writer, can be replayed safely, and is frozen once approved"
- EI:L65 — rank 7 "odometer photos, fuel receipts and the pre-trip checklist" (also L04, L05)
- EI:L69 — rank 11 fuel-card feed, OBD-II dongle (also L02)
- EI:L59 — rank 1 "fuel or salary advances" (also L06)

§4 (L272-324)
- EI:L288-295 — trusted samples, path-sum, leg ladder (path-sum if >= straight line else x 1.35 circuity), basis labelled `breadcrumbs`/`estimate`
- EI:L297-302 — origin fallbacks, window clip, round trip rule, rounding once
- EI:L303 — `route_fuel_paisa = round(distance_km x rate_paisa_per_km)`; rate per shop (seed Rs 20/km), snapshotted onto each bill revision
- EI:L323 — "Add an odometer cross-check and fuel-efficiency (km/L) logic. The EMS logic is a running-cost per km estimate, not fuel accounting."
- EI:L319 — "single most reusable money-relevant algorithm for My Driver"

§6, §10, §11, §12
- EI:L394-395 — teleport/jitter filter; origin sanity "so a 'both ends punched at the customer' trick cannot zero the fuel line"
- EI:L404 — not present: "No receipt OCR, fuel-pump photo checks or odometer photos"
- EI:L556 — `tech_metrics` includes "fuel stats by basis"
- EI:L562 — fuel advance via PaymentRail
- EI:L570 — "a fuel advance is an `advance`"
- EI:L581 — media pipeline useful for "fuel-receipt, odometer and vehicle-condition photos"
- EI:L591 — need: fuel accounting (litres, price per litre, receipts, tank level; pump/station geofence check; "amount vs. expected consumption")
- EI:L592 — need: odometer verification, OCR optional local, GPS-distance vs odometer-delta tolerance flag
- EI:L593 — need: fuel-efficiency model per vehicle, rolling km/L baseline, anomaly flags
- EI:L595 — need: vehicle entity, per-vehicle fences (also L16)
- EI:L604 — need: route vs expected-route / detour detection
- EI:L609 — need: expense claims beyond fuel (tolls, parking, car wash)
- EI:L623 — §12 row: travel breadcrumbs -> path-sum -> fuel estimate

Part B
- EI:L693 — B2.3 flag discount, cap, escalate -> "driver-claimed amounts above an expected value (litres vs km/L)"
- EI:L691-692 — B2.1 single writer + revisions; B2.2 freeze after send, manager override with reason
- EI:L694 — B2.4 idempotent payments "For fuel top-ups, cash given to the driver"
- EI:L697 — B2.7 pending overlay for offline fuel entries
- EI:L699 — B2.9 settings registry: fuel price, km/L baseline, tolerances
- EI:L706 — B3.2 snapshot fuel price, per-km rate, km/L baseline on each trip or fill
- EI:L714 — B3.10 asset entity -> Vehicle (odometer history, fuel baseline)
- EI:L677 — B1.9 "Fuel 'manual' is not suspicious on its own"
- EI:L720 — B3.16 tracker/OBD/fuel-card inputs tagged by source
- EI:L740 — B5.1 byte-verified odometer and receipt photos
- EI:L743 — B5.4 odometer photo at start and end of day
- EI:L815 — B9 stock-on-hand idea for fuel-tank model "derive inventory from movements, flag negatives, show a stale-count badge"

EMS anti-patterns / do-not-port touching L03
- EI:L323 — EMS fuel is a per-km estimate, not accounting
- EI:L315 — offline depart double-punch corrupts route
- EI:L317 — arrival anchor takes first `arrive_customer` punch
- EI:L681-682 — none specific; see L02
- EI:L697 — B2.7 note: each tap mints a new `client_id`, idempotency cannot stop a doubting second tap

---
## L04 face verification, selfies, liveness

- EI:L82 — rank-list item 4 includes "selfie" (anti-spoof evidence model)
- EI:L197 — each punch captures "a front-camera selfie, GPS, the mock flag and the Wi-Fi BSSID/SSID"
- EI:L198 — manager "selfie-gap list"
- EI:L207 — endpoint `selfie-gaps`
- EI:L214 — `selfie_path`, `selfie_status` (pending -> uploaded only mutation)
- EI:L258 — "Drop the selfie-by-default rule, or keep it as an employer-configurable option."
- EI:L391 — selfie best-effort corroboration, "never a gate", `flag_no_selfie`, 14-day lookback
- EI:L96 — `expo-image-picker` (selfie and video)
- EI:L107 — R2 "Used for media and selfies"
- EI:L746 — B5.7 selfie pipeline: path, 5 MiB cap, verified on complete, 24 h grace; "Face recognition was dropped because of biometric consent and storage law." Verdict "Keep as an optional employer setting; no biometrics."
- EI:L773 — B7.7 selfie thumbnail in per-day detail
- EI:L740 — B5.1 verify by bytes (applies to selfie uploads)
- EI:L680 — B1.12 "every surveillance feature (selfie, GPS, video) must be balanced by a benefit"
- No EI line mentions liveness; EI:L402-404 "Not present" list does not name face verification or liveness.

EMS anti-patterns touching L04
- EI:L258 — selfie-by-default
- EI:L746 — face recognition dropped (biometric consent and storage law)

---
## L05 workflow / SOP / checklists / hours and overtime

Ranked / most valuable
- EI:L65 — rank 7 "resumable checklist wizard (B5.1, B5.4, B5.5)... 'already done, don't overwrite' guard"
- EI:L67 — rank 9 "Versioned duty rules + corrections that can shorten a day (B3.14, B3.15)"

§3 hours (L194-259)
- EI:L218 — `attendance_shift`: start/end local time, 7-char working_days, `grace_minutes` default 10
- EI:L223-230 — `classify_day`; `late` flag; `order_violation`
- EI:L247 — overnight shifts; `start == end` gives 1,440 minutes
- EI:L253-259 — verdict; split/overnight shifts, "waiting" duty state, trips reconcile away time
- EI:L201 — weekly payroll CSV (also L06)
- No EI line contains an overtime rule or computation; EI:L607 lists on-call duty and overnight as unrepresentable.

§5 SOP (L328-377), every line
- EI:L330 — "Every step is an audited timeline event, and the job cannot be closed without the required evidence."
- EI:L333-334 — source paths (`_TRANSITION_FROM`, `transition()`, wizard files)
- EI:L337-340 — guarded state machine open -> waiting -> ready -> closed; atomic conditional UPDATE; idempotent replay; 409 on forbidden transition
- EI:L341-346 — server gates: reasons for wait/abandon; close needs closing-phase media and completion form; bill freeze
- EI:L347 — evidence-gap report (closed jobs older than 2 days)
- EI:L348-352 — client checks: arrival gate (<= 100 m accuracy and > 250 m from pin), >= 2 before + 2 condition media, forward-only wizard, draft survives process death
- EI:L353 — "Configurability: none. The SOP steps are **hard-coded**."
- EI:L355-357 — tests
- EI:L359-365 — known limits (LAF)
- EI:L367-377 — verdict; configurable SOPs, examples morning vehicle check, school run, office drop, wait, evening return, park and lock with odometer photo; "checklist-template model plus per-day instances. EMS has none of that"

§7, §10, §11, §12
- EI:L437 — rule 14 wizard steps never block (flag-never-block)
- EI:L457-460 — wizards: create-job 4 steps; arrival 6 steps
- EI:L599 — need: configurable SOP/checklist templates, "Template + daily instance model, with photo/odometer/checkbox steps"
- EI:L607 — need: overnight and split shifts, on-call duty
- EI:L628 — §12 row: job lifecycle state machine + evidence gates
- EI:L632 — §12 row: payroll CSV + variance report
- EI:L545 — weekly payroll CSV, one row per tech per day with evidence flags
- EI:L558 — bonus spec blocked (see L07)

Part B
- EI:L683 — B1.15 weekly disbursement; money-free payroll CSV (also L06)
- EI:L696 — B2.6 reason-required corrections on closed records; "held" reasons
- EI:L718 — B3.14 versioned (Type-2) duty rules
- EI:L719 — B3.15 corrections must be able to shorten a day
- EI:L728 — B4.1 claim/assign/implicit claim ("who took the school run")
- EI:L743 — B5.4 evidence gates on capture; odometer photo; walk-around video; online-only close
- EI:L744 — B5.5 resumable checklist wizard, AlreadyDone guard, "make the steps data-driven"
- EI:L745 — B5.6 voice notes for drivers (also L04)
- EI:L771 — B7.5 "needs attention" digest (missed SOP step, missing odometer photo)
- EI:L772 — B7.6 month dot grid
- EI:L775 — B7.9 record-detail page -> trip/day detail
- EI:L799 — B8.16 lessons (correct patterns not generalised to lifecycle/evidence)

EMS anti-patterns touching L05
- EI:L353 — hard-coded SOP steps
- EI:L361 — replayed media-create leaves orphan pending row that satisfies close gate (LAF §5)
- EI:L360 — `log_payment` accepts cash on closed job (LAF §6)
- EI:L363 — 250 m / 100 m constants kept in sync with server "only by a comment"
- EI:L364 — failed offline create unreachable in UI
- EI:L365 — fully offline close deliberately unsupported
- EI:L744 — wizard upload-state map loses entries (B5.5)
- EI:L696 — note-as-reason hack "DRAIN WINDOW ONLY" (B2.6)
- EI:L719 — correction cannot shorten a day

---
## L06 payroll, pay release, advances, deductions, money ledger (staff money)

Ranked / most valuable
- EI:L59 — rank 1 append-only ledger + hash chain + advances + PaymentRail
- EI:L61 — rank 3 clean-day bonus design (B1.1, B1.2, B1.8) (also L07)
- EI:L63 — rank 5 idempotent money writes with freeze, revisions, reason-required corrections (B2.1-B2.5)
- EI:L83 — "5. The hash-chained money ledger"
- EI:L67 — rank 9 corrections that can shorten a day

§3 / §10 / §11 / §12
- EI:L201 — "A weekly payroll CSV is written every Sunday"
- EI:L207 — endpoints `payroll`, `payroll/exports`, `ledger*`, `advances*`
- EI:L220 — `payroll_export` idempotent on (shop, window)
- EI:L249 — payroll CSV frozen
- EI:L545 — weekly payroll CSV Sunday 23:00 to R2, evidence flags
- EI:L552 — scheduler: weekly payroll, daily ledger-chain verify
- EI:L556-558 — `tech_metrics` "Per-principal window stats a HUMAN decides pay from — never a formula"; "No leaderboard, bonus, commission, points or ranking exists"
- EI:L560-566 — staff money: `staff_ledger` kinds earning/advance/settlement/adjustment_credit/adjustment_debit, signed by kind, integer minor units, void + re-log; advances min(balance, accrued x bps, absolute cap), cooldown, auto-approve threshold, ship OFF, `PaymentRail` default manual cash; hash chain; tests; limit: lifetime gross cap
- EI:L569-571 — verdicts: payroll CSV "map directly onto driver salary"; ledger/advances/chain "PORTS AS-IS, effort M"; scoring "NOT APPLICABLE / must be built"
- EI:L598 — need: approval flows (spouse approves fuel advance) (also L15)
- EI:L600 — need: incentives engine posts `adjustment_credit` rows (also L07)
- EI:L608 — need: driver earnings view (`/ledger/me`, `/advances/me`) (also L07)
- EI:L609 — need: expense claims beyond fuel, "same ledger and receipt pipeline"
- EI:L626 — §12 row: staff ledger + advances + payment-rail seam "Ports as-is"
- EI:L632 — §12 row: payroll CSV + variance report

Part B
- EI:L671 — B1.3 daily self-state feedback; gross vs net; trigger on gross delta
- EI:L672 — B1.4 daily-wage (dehari) auto-accrual; effective-dated rate table; D-1..D-7 rescan with `uuid5` client_id
- EI:L674 — B1.6 earned-wage advance UX and audit defects
- EI:L675 — B1.7 worker reads own ledger `/ledger/me`
- EI:L676 — B1.8 publish pay rules in advance
- EI:L677 — B1.9 "A human decides pay; raw metrics only"
- EI:L679 — B1.11 "Additive only: no penalty kind"; "wage deductions are legally constrained in Sindh"
- EI:L681 — B1.13 lock write paths before a metric drives pay
- EI:L683 — B1.15 weekly disbursement executes only approved items; payroll CSV carries no balance column
- EI:L685 — B1.17 blockchain payroll rejected
- EI:L691-699 — B2.1-B2.9 (bill revisions, freeze, discount cap, idempotent payments, web idempotency-key lifecycle, held reasons, pending overlay, PaymentRail, settings registry)
- EI:L707-708 — B3.3 minor-unit money; B3.4 fact date vs audit time, voided filter in one place
- EI:L706 — B3.2 snapshot rates onto documents
- EI:L776 — B7.10 manager-UI specs W2 ledger write UI, W3 pay-decision panel, W10 advance approval queue
- EI:L815 — B9 ERP/tax/accounting export not applicable

EMS anti-patterns touching L06
- EI:L565 — "% of accrued" cap uses lifetime gross earnings
- EI:L674 — `actor="auto"` in FK column made auto-approve dead; voided advance blocked cooldown; `reject` accepted a `failed` request
- EI:L719 — correction pays 14.8 h with no flag
- EI:L249 — payroll CSV frozen
- EI:L558, L670 — bonus blocked because signal empty
- EI:L695 — web idempotency key minted per attempt double-charged
- EI:L696 — note-as-reason hack
- EI:L681 — `void_payment` open to any technician
- EI:L685 — blockchain payroll rejected
- EI:L679 — no penalty/deduction kind (policy, not defect)

---
## L07 incentives, rewards, gamification, competition, anti-gaming

Ranked / most valuable
- EI:L60 — rank 2 "Daily earnings feedback with gross vs net and gain-only pushes (B1.3, B1.5)... cheapest motivational lever"
- EI:L61 — rank 3 clean-day bonus design, "never pay on an unverified signal"
- EI:L62 — rank 4 "Work *for* the worker, not only *on* them" and additive-only money (B1.12, B1.11)
- EI:L66 — rank 8 "k-anonymity... cross-household driver league... resolves the EMS 'no peer comparison' rule (B1.10)"

Sections
- EI:L433 — §7 rule 10 "Gain-framed only — never loss-framed, never a warning, never a peer comparison"
- EI:L476 — "Tension to resolve: EMS's own rule says 'never a peer comparison'... My Driver explicitly wants *competition between drivers*"
- EI:L555-558 — `tech_metrics`; "No leaderboard, bonus, commission, points or ranking exists. The bonus spec (3.7) is blocked because its refail signal is dead"
- EI:L560 — staff money "closest thing to incentives" (L560-566 also L06)
- EI:L570 — "a bonus is an `adjustment_credit`"
- EI:L571 — "Scoring: NOT APPLICABLE / must be built. Only a raw metrics panel exists."
- EI:L600 — need: incentives engine (on-time %, zero fuel anomalies, safe-driving score, checklist completion)
- EI:L601 — need: leaderboards; "Cross-household league (opt-in, anonymised), streaks, badges. Needs a privacy design."
- EI:L602 — need: driving-behaviour scoring
- EI:L608 — need: driver earnings view "Primary motivator screen"
- EI:L635 — §12 row: tech metrics panel "base for scoring"

Part B
- EI:L665 — B1 preface "deliberately anti-leaderboard, anti-penalty and anti-formula"
- EI:L669 — B1.1 clean-job threshold bonus spec (rolling window, derived progress, manager approval)
- EI:L670 — B1.2 bonus signal was empty; store award rows
- EI:L671 — B1.3 daily self-state feedback
- EI:L672 — B1.4 daily-wage accrual
- EI:L673 — B1.5 notification framing
- EI:L675 — B1.7 own ledger
- EI:L676 — B1.8 publish pay rules; thresholds reachable in 3-5 weeks
- EI:L677 — B1.9 human decides pay; raw metrics
- EI:L678 — B1.10 no leaderboards (EMS decision) -> "CONFLICT with the My Driver goal"
- EI:L679 — B1.11 additive only
- EI:L680 — B1.12 work for the worker; no added burden
- EI:L681 — B1.13 lock write paths before a metric drives pay
- EI:L682 — B1.14 guardrails as tests
- EI:L684 — B1.16 no driving-behaviour scoring in v1
- EI:L715 — B3.11 k >= 20 aggregates (also L08)
- EI:L716 — B3.12 leaderboards and trends read from rollups
- EI:L761 — B6.9 profile screen becomes earnings and rank screen
- EI:L776 — B7.10 incentive-funding screens

EMS anti-patterns touching L07
- EI:L678 — "Public relative standing reads as humiliation"; gamified points/badges rejected, "documented backlash"
- EI:L669 — "a raw threshold... is trivially gamed — cherry-pick easy work, rush near the line, split one repair into two visits"
- EI:L670 — bonus on a populated-by-nothing signal ("clean" meant "no data")
- EI:L558 — bonus spec blocked
- EI:L681 — editable inputs become gaming vector once they affect pay
- EI:L682 — "a future agent will helpfully add a leaderboard" (quote of BR via B1.14)
- EI:L684 — behaviour scoring needs new privacy-sensitive channel

---
## L08 privacy, consent, retention, data law

- EI:L66 — rank 8 consent log + PII/pseudonymous zones + k-anonymity (B3.5, B3.11)
- EI:L84-85 (not privacy) — n/a
- EI:L236-242 — §3 privacy bounds on tracking (four layers, 14 h failsafe, visible foreground-service notification, "There is no 'locate now' feature")
- EI:L622 — §12 row: privacy bounds "Ports as-is (policy)"
- EI:L517 — settings include "PII minimisation" key
- EI:L47-49 / L48 — missing "July 2026 strategy review (§4 data asset, §5 telemetry, §6 human factors)" (see not-read section)
- EI:L549 — telemetry `app_event` ingest, "no tests"
- EI:L598 — household roles incl. family viewer (also L15)
- EI:L680 — B1.12 every surveillance feature balanced by a benefit (principle)
- EI:L679 — B1.11 "wage deductions are legally constrained in Sindh"; "Check Pakistani labour law before adding any deduction"
- EI:L684 — B1.16 behaviour scoring conflicts with time-bounded tracking caps; "explicit consent (B3.5)"
- EI:L701-709 — B3.5 consent event log (given/withdrawn x scope x channel x recorded_by); "driver location-tracking consent log plus family-member consent. Add the ordering guard."
- EI:L715 — B3.11 PII vs pseudonymous zones; k >= 20; deletion = anonymise PII rows
- EI:L711 — B3.7 loose-reference policy (retention-adjacent: nightly orphan sweep)
- EI:L729 — B4.2 role-scoped reads plus minimised view (`_minimise_detail`)
- EI:L746 — B5.7 "Face recognition was dropped because of biometric consent and storage law."
- EI:L742 — B5.3 stale-pending sweep 48 h (retention of media)
- EI:L747 — B5.8 media delete policy
- EI:L777 — B7.11 ops console "tokens held server-side" (security, adjacent)
- EI:L759 — B6.7 secrets committed in `app.json`/`eas.json` (also L12)
- EI:L774 — (n/a)
- EI:L757 — (n/a)
- EI:L797 — (n/a)
- No EI line states a data-retention period for location pings beyond ping queue/window limits (EI:L269-270) and the 14 h duty cap (EI:L240).

EMS anti-patterns touching L08
- EI:L709 — consent replay re-grants consent (no ordering guard)
- EI:L677 — B1.9 rejected scoring/ranking
- EI:L759 — secrets committed
- EI:L549 — telemetry with no tests

---
## L09 client technology (EI notes on EMS's stack and portability)

- EI:L77 — "It is not Rust... Expo SDK 52 / React Native 0.76 Android-only technician app (TypeScript)... Nothing ports as code into a Rust project."
- EI:L96 — Mobile row: Expo SDK 52, RN 0.76.9, Android-only, EAS dev build; libraries list
- EI:L97 — Web row: React 19, Vite 6, Tailwind 4, React Router 7, Leaflet, OSM tiles
- EI:L98 — Ops console Node BFF
- EI:L110 — Google Maps SDK default on Android, `google-services.json`
- EI:L112-113 — platform geocoder; `google.navigation:` intent
- EI:L178 — iOS unsupported
- EI:L187-190 — mobile geofencing "has to be rebuilt in whatever client stack My Driver picks: Kotlin, or Rust core via UniFFI... Flutter or Tauri-mobile client also needs native glue"
- EI:L180 — "The mobile side depends on the client choice"
- EI:L447-448 — web primitives; "The phone app has no theme file"
- EI:L463 — no i18n framework
- EI:L467 — "The code is not reusable (React Native StyleSheet and Tailwind)"
- EI:L503-505 — offline queue rewrite; "SQLite-backed queue (`rusqlite`/`sqlx`) in a shared core crate"
- EI:L568 — FCM / UnifiedPush / ntfy for Android push
- EI:L581, L583 — media S3 crates, identity crates (server side, L16)
- EI:L606 — need: iOS "Decide early"
- EI:L610 — need: i18n framework
- EI:L619 — §12 row OS geofence "TS/Expo -> native client rewrite"
- EI:L627 — §12 row offline queues "TS -> Rust core / client rewrite"
- EI:L640 — "None of the code is Rust, so everything is a rewrite."
- EI:L660 — Part B "Every port is a rewrite"
- EI:L753 — B6.1 Android permission recipe; Play Store restriction; "EMS ships an internal APK"
- EI:L755 — B6.3 headless task registration (Expo specifics)
- EI:L757 — B6.5 read-cache tricks; "In Rust, SQLite transactions replace the mutex"
- EI:L758 — B6.6 build-profile trap (EAS env baked at build time, OTA carries none)
- EI:L759 — B6.7 Maps API key and Sentry DSN committed in plain text
- EI:L760 — B6.8 no screen-level tests; ~451 mobile tests all pure-logic
- EI:L797 — B8.14 Android compile gate `expo prebuild` + `gradlew assembleRelease`
- EI:L798 — B8.15 min-client-version / force update (also L12)
- EI:L785 — B8.2 field-client replay tests
- EI:L787 — B8.4 executable architecture rules (mobile scan)
- EI:L791 — B8.8 CI mobile job (`expo export`)
- EI:L464 — `JobDetailScreen.tsx` 1,161 lines breaks minimalism

EMS anti-patterns touching L09
- EI:L759 — secrets in plain text
- EI:L760 — no UI tests
- EI:L758 — build profile trap
- EI:L463 — hard-coded Urdu, no i18n framework
- EI:L755 — OS task modules defined by side-effect import (pattern with trap)
- EI:L177 — TS side does not yet consume `verdict-vectors.json`

---
## L10 local-first storage and sync, offline behaviour

- EI:L64 — rank 6 "offline queue engine with one origin-aware error classifier (§8, B6.5)... survived a fleet-wide outage"
- EI:L84 — "6. The hand-rolled offline queue design with one error classifier (`technician-app/src/lib/syncClassification.ts`)"
- EI:L100 — §1 Sync model: server source of truth, local queues, `client_id` + atomic conditional UPDATE; "no bidirectional sync or conflict resolution, and no sync library"
- EI:L123 — "No sync SaaS."
- EI:L141 — geofence cached in AsyncStorage for offline launches
- EI:L197 — punch "works offline"
- EI:L269 — up to 1,000 pings queued offline
- EI:L270 — server `captured_at` window; outside rejected, not re-bucketed
- EI:L304 — clock trust re-buckets punches to server time
- EI:L339 — idempotent replay
- EI:L343 — "a pending upload counts, so offline closes are not blocked"
- EI:L349 — offline replays pass arrival gate ungated
- EI:L365 — fully offline close unsupported
- EI:L405 — AsyncStorage plain JSON, no tamper detection (also L02)
- §8 L480-505, every line
- EI:L482 — "Every technician write succeeds instantly offline and drains later... visible list with Retry or Discard"
- EI:L485-490 — source paths; fixed drain order outbox -> pending media -> punches -> presence -> pings -> travel; `queueStore` corrupt copy to `<key>.corrupt`
- EI:L493-497 — queued item fields; one classifier results `landed`/`pause_auth`/`park`/`count_and_retry`/`free_retry`/`drop`
- EI:L498 — origin-aware: trust a status only with `X-FixFlow-Api: 1` header; "an edge 404 parked every write on the fleet"
- EI:L499-501 — money writes idempotent; reads resume from server truth; ~435 tests
- EI:L503-505 — verdict "PORTS WITH CHANGES. Effort M"; SQLite-backed
- EI:L578-581 — media pending queue (also L04)
- EI:L627 — §12 row offline queues
- EI:L605 — need: offline maps / self-hosted tiles (also L11)

Part B
- EI:L697 — B2.7 pending overlay against offline double charge
- EI:L695 — B2.5 web idempotency-key lifecycle (localStorage unconfirmed attempts)
- EI:L710 — B3.6 `client_id UNIQUE` everywhere and where missing
- EI:L711 — B3.7 loose references where an FK could block offline write, with reconciliation sweep
- EI:L717 — B3.13 timeline plus transactional outbox (server side)
- EI:L731 — B4.4 PIN rotation must not bump `token_version`, or queued offline writes are lost
- EI:L733 — B4.6 shared-phone protections (queue tagged with worker id)
- EI:L743 — B5.4 close stays online-only
- EI:L744 — B5.5 draft survives process death
- EI:L756 — B6.4 honest-unknown status
- EI:L757 — B6.5 read-cache memo, in-flight promise, debounce, async mutex, "offline copy" banner
- EI:L760 — B6.8 outbox and media drains never exercised together; voice-note id never back-filled
- EI:L769 — B7.3 polling with stale-response protection
- EI:L785 — B8.2 field-client replay tests
- EI:L787 — B8.4 test fails if a write call sits outside the outbox modules
- EI:L795 — B8.12 edge returns 503 "so phones keep their queues"
- EI:L798 — B8.15 old outbox dropped any non-network error (queued offline cash would be deleted)

EMS anti-patterns touching L10
- EI:L100 — no conflict resolution
- EI:L405 — plain JSON queue
- EI:L361 — missing `client_id` on notes/assign/adjustments/media-create/negotiate (B3.6 L710)
- EI:L760 — untested drain interplay
- EI:L744 — upload-state map loses entries
- EI:L317 — `sendPunch` treats landed and queued the same
- EI:L315 — offline depart double-punch
- EI:L697 — idempotency cannot stop a second tap
- EI:L798 — non-network error drop in old outbox

---
## L11 maps, tiles, routing / distance

- EI:L97 — web Leaflet + OSM public tiles (TravelMapCard.jsx:88, GeofenceCard.jsx:92)
- EI:L96 — `react-native-maps` 1.18
- EI:L109 — OSM public tile servers "subject to the OSM tile-usage policy"
- EI:L110 — Google Maps SDK default on Android; `google-services.json`
- EI:L112 — address search via platform geocoder, no paid Places API
- EI:L113 — navigation hands off to Google Maps `google.navigation:` intent
- EI:L121 — "There are no routing or snap-to-road APIs: road distance is a straight line x a 1.35 circuity factor, or the sum of GPS breadcrumbs"
- EI:L127 / L147 — haversine in-house (`shared/geo.py`, L134)
- EI:L273 — web job page draws trail, outbound solid, return dashed
- EI:L291-295 — path-sum, leg ladder, circuity 1.35
- EI:L306-310 — maps: Leaflet/OSM, `react-native-maps` Google provider, `decimate_trail`, address search pipeline (Karachi aliases, bounding box, 100 m de-dup, LRU; 32 tests)
- EI:L324 — "Replace the OSM public tile servers with self-hosted tiles or a paid provider for production volume."
- EI:L604 — need: route vs expected-route comparison; "self-hosted OSRM/Valhalla or simple straight-line x circuity bands"
- EI:L605 — need: offline maps; "Self-host vector tiles (e.g. PMTiles) to meet the low-cloud goal"
- EI:L596 — need: polygon geofences (map editor)
- EI:L810 — B9 job intake wizard: "Address search is in §4.2"
- EI:L773-774 — B7.7/B7.8 fence editor map click
- EI:L775 — B7.9 Route & Fuel card with basis caption
- EI:L721 — B3.17 live vehicle map (SSE/WebSocket)
- EI:L759 — B6.7 Google Maps API key committed

EMS anti-patterns touching L11
- EI:L97/L109 — OSM public tiles in production
- EI:L759 — committed Maps API key
- EI:L121 — no routing API, only circuity estimate

---
## L12 server, tenancy, hosting, backups, operations

Ranked
- EI:L70 — rank 12 "Self-host operations: no published ports, a restore gate, backups with prune safety, an off-box dead-man heartbeat, restore drills (B8.9-B8.11). This fits the 'little cloud dependency' goal directly."
- EI:L68 — rank 10 field-client replay tests + deploy-ordering + minimum-client-version (B8.2, B8.15)
- EI:L69 — rank 11 device/service principals (B3.16)

§1 / §9 / §10
- EI:L94 — backend: FastAPI, Pydantic 2, SQLAlchemy, Alembic head 0048 (~43 tables), APScheduler in-process single replica, boto3, sentry
- EI:L99 — storage: Postgres 17 self-hosted container; formerly Supabase; media to R2 signed URLs
- EI:L102 — deploy: docker-compose on owner-controlled VPS/home box via Cloudflare Tunnel; EAS Build
- EI:L103 — locale Karachi, PKR integer paisa
- EI:L107-111 — cloud APIs: R2, FCM, OSM, Google; optional Sentry, WhatsApp, SMTP, Tunnel/Access
- EI:L115-124 — how it avoids depending on more (own JWT, plain Postgres, self-host, in-process scheduler, "build the seam, ship it OFF")
- EI:L98 — ops console BFF
- EI:L511-522 — §9 roles and tenancy (see L15); tenant `shop`, `DEFAULT_SHOP_ID = "default"`, "code runs single-tenant"; `shop_setting` registry; verdict "real tenant isolation from day one. EMS never built that."
- EI:L516 — `PRR` lists tenant isolation (repository scoping vs RLS) as open ADR
- EI:L548 — ops health, in-process API metrics
- EI:L551-553 — scheduler: weekly payroll, nightly DB backup, media sweeps, 5-min rollup, daily chain verify, WhatsApp; "Single replica only"
- EI:L575-581 — media pipeline server side (R2, signed PUT, HEAD-verified `/complete`, 64 MB, stale-pending sweep with canary)
- EI:L637 — §12 row: ops console "Optional; concept only"
- EI:L631 — §12 row: tenancy + append-only settings registry
- EI:L629 — §12 row: media signed-upload pipeline (self-hosted S3)
- EI:L597 — need: real multi-tenancy "Repository-level scoping or RLS from day one"
- EI:L605 — need: self-hosted tiles

Part B
- EI:L699 — B2.9 settings registry details (append-only, seq, OFF defaults)
- EI:L712 — B3.8 safe migrations (NOT VALID then VALIDATE; never downgrade; never roll back deployment once DB head ahead)
- EI:L716 — B3.12 Kimball fact types, read-layer growth path
- EI:L717 — B3.13 outbox flaws (seq visibility, cursor seed)
- EI:L721 — B3.17 no real-time channel
- EI:L722 — B3.18 API versioning from day one
- EI:L742 — B5.3 sweep with canary
- EI:L741 — B5.2 signed upload, reservation cap
- EI:L758 — B6.6 build-profile trap
- EI:L777 — B7.11 ops console (HMAC sessions, `timingSafeEqual`, 16 KB cap, "not_configured") -> "self-host health page"
- EI:L784 — B8.1 real-Postgres integration tests with skip guard
- EI:L786 — B8.3 two-session race tests, advisory locks
- EI:L788 — B8.5 boot gate and config validation
- EI:L789 — B8.6 migration tests on scratch DBs
- EI:L790 — B8.7 middleware and edge correctness
- EI:L791 — B8.8 CI gates
- EI:L792 — B8.9 self-host compose hardening
- EI:L793 — B8.10 restore gate
- EI:L794 — B8.11 backups, prune safety, dead-man heartbeat, restore drills
- EI:L795 — B8.12 edge that fails like an outage (503)
- EI:L796 — B8.13 operator scripts dry-run by default
- EI:L798 — B8.15 deploy-ordering rule; no minimum client version
- EI:L800 — B8.17 latency lesson (app in sfo, DB in Mumbai, ~230 ms per query)
- EI:L801 — B8.18 architecture decision aids / anti-roadmap
- EI:L802 — B8.19 index set; offset paging, no keyset
- EI:L734 — B4.7 out-of-band operator recovery scripts
- EI:L816 — B9 Railway deploy workflow n/a; "manual, environment-gated deploy rule is kept in B8.15"

EMS anti-patterns touching L12
- EI:L553 — in-process scheduler single replica
- EI:L516 — single-tenant in code
- EI:L712 — 39 of 46 downgrade bodies drop tables
- EI:L717 — seq visibility flaw; cursor seeded at 0 replays history
- EI:L800 — cross-region DB latency
- EI:L802 — offset paging only
- EI:L798 — no min client version; manual deploys
- EI:L759 — secrets in repo
- EI:L801 — "Error tracking was missing in production (no DSN set)"
- EI:L541 — enabling dispatcher with unseeded cursor replays history (HANDOFF B1)

---
## L13 notifications

- EI:L60 — rank 2 "gain-only pushes (B1.3, B1.5)"
- EI:L108 — FCM HTTP v1 direct (`notifications/service.py:121`), RS256 assertion, cached OAuth token
- EI:L111 — WhatsApp Cloud API, SMTP relay optional/off
- EI:L433 — §7 rule 10 gain-framed only, template keys not sentences
- EI:L435 — rule 12 banners two tones amber/red
- EI:L436 — rule 13 one engine-wide status
- EI:L428-429 — rule 5 buzz; rule 6 bilingual notifications
- EI:L463 — (i18n gap; template keys)
- EI:L529-532 — push: FCM, only `notify_assignment`, best-effort swallow; tables `device`, `device_token`; 11 tests
- EI:L534-537 — local notifications: geofence prompts, travel/return prompts debounced, deep links
- EI:L539-542 — customer messaging WhatsApp; "Not relevant to My Driver"
- EI:L568 — verdict: FCM only cloud push; UnifiedPush or ntfy as self-host alternatives
- EI:L572 — WhatsApp not applicable
- EI:L634 — §12 row: Push (FCM) + local geofence prompts
- EI:L636 — §12 row: WhatsApp customer messaging not applicable
- EI:L133 — `attendanceNotifications.ts` (§2 source)
- EI:L163 — warning hook re-offers battery exemption while on duty
- EI:L96 — expo-notifications
- EI:L673 — B1.5 notification framing rules (after commit from router; FCM data values strings; `tag` collapses pushes)
- EI:L671 — B1.3 "Push only on an increase"; silence on zero days
- EI:L717 — B3.13 outbox for employer alerts
- EI:L720 — B3.16 device registry (`device` table)
- EI:L754 — B6.2 notifications permission first
- EI:L755 — B6.3 notification-tap deep links cold start
- EI:L756 — B6.4 `attendancePrompt` pre-primes button
- EI:L771 — B7.5 "needs attention" digest
- EI:L812 — B9 WhatsApp: claim-and-commit before external call, at-most-once delivery
- EI:L610 — need i18n: "Template keys from the server, rendered on the client"

EMS anti-patterns touching L13
- EI:L529 — failures swallowed (best-effort)
- EI:L541 — dispatcher unseeded cursor replays history as live messages
- EI:L717 — `seq` visible-after-commit skip
- EI:L673 — sending inside advisory lock runs 10 s HTTP under DB lock
- EI:L108 — `pyproject.toml` still mentions Expo push though unused (stale)
- EI:L433 — loss-framing/peer comparison forbidden (conflicts with L07)

---
## L14 money movement / payment rails (PaymentRail etc.)

- EI:L59 — rank 1 "exactly-once disbursement is designed in"
- EI:L124 — "build the seam, ship it OFF" for "payment rail"
- EI:L562 — advances "disburse through a `PaymentRail` protocol (default manual cash, `backend/app/core/payment_rail.py`)"
- EI:L626 — §12 row "Staff ledger + advances + payment-rail seam"
- EI:L698 — B2.8 PaymentRail: `disburse(idempotency_key)` -> success, or `DisbursementError` leaving request `failed`, retryable, no money row; `ManualCashRail` default; "mobile-money seam is planned"; "A seam for JazzCash/Easypaisa/bank transfer of incentives. Note the platform's money-handling rules."
- EI:L674 — B1.6 advance statuses pending/disbursed/failed/rejected; online only
- EI:L683 — B1.15 scheduler executes only manager-approved disbursement, idempotent on week key
- EI:L694 — B2.4 idempotent payments, receipt, void, replay (also L06)
- EI:L695 — B2.5 idempotency-key lifecycle
- EI:L685 — B1.17 blockchain payroll rejected ("PKR being the only legal tender")
- EI:L591 — need: "employer-funded fuel card or cash advance through the ledger"
- EI:L69 — rank 11 "fuel-card feed" as input (inbound, B3.16 L720)
- EI:L812 — B9 HMAC webhook verification (for tracker/payment webhooks)
- EI:L111 — "Optional and off by default: ... SMTP relay" (anchor email; no payment API listed)
- No EI line names JazzCash/Easypaisa integration beyond L698.

EMS anti-patterns touching L14
- EI:L674 — `actor="auto"` FK defect; voided advance blocked cooldown
- EI:L685 — blockchain rejected
- EI:L695 — per-attempt key double-charged

---
## L15 identity, keys, authentication, roles

- EI:L101 — §1 Auth: custom JWT, PBKDF2 PIN hash, PIN policy, login throttle, `token_version`, roles `tech`, `manager`
- EI:L94 — PyJWT HS256, stdlib PBKDF2
- EI:L117 — "Its own JWT auth instead of an identity provider."
- EI:L399 — auth hardening row (§6)
- EI:L511-515 — §9 roles: `tech`/`manager` DB CHECK; `CurrentPrincipal`, `CurrentManager`; tech punches only as self; web refuses non-manager; ops console own password
- EI:L519-522 — verdict: roles `owner`, `family_member`, `driver`, possibly `fleet_admin`; "real tenant isolation from day one"
- EI:L582-583 — Identity: name + PIN, PBKDF2, throttle, revocation, 91 tests; "argon2/pbkdf2 + jsonwebtoken crates"
- EI:L598 — need: household roles; "Approval flows (e.g. a spouse approves a fuel advance)"
- EI:L597 — need: real multi-tenancy; "drivers possibly shared across households"
- EI:L630 — §12 row: identity "Ports with changes (household roles)"
- EI:L631 — §12 row: tenancy
- EI:L720 — B3.16 machine principals (device and service), revocable, least privilege
- EI:L728 — B4.1 claim/assign (shared drivers)
- EI:L729 — B4.2 role-scoped reads, minimised view
- EI:L730 — B4.3 cross-slice access answer
- EI:L731 — B4.4 login hardening details (FOR UPDATE, generic 401, lock escalation 30 s -> 900 s, per-IP 20/60 s, PIN 6-12 digits, weak PIN list, default PIN 403, `revoke-sessions`, legacy-secret window)
- EI:L732 — B4.5 public roster login; "use device pairing (QR or invite code)"; roster leaks across tenants
- EI:L733 — B4.6 shared-phone protections
- EI:L734 — B4.7 operator recovery scripts (`set_pin.py`, `unlock_account.py`)
- EI:L767 — B7.1 session survives outages (only 401 clears token)
- EI:L769 — B7.3 `authEpoch` drops in-flight responses after logout
- EI:L777 — B7.11 ops-console HMAC sessions
- EI:L788 — B8.5 refuses boot on dev/blank/short JWT secret
- EI:L790 — B8.7 `compare_secret` hashes both sides
- EI:L681 — B1.13 `void_payment` role-gating
- EI:L675 — B1.7 `/ledger/me` token-scoped (no id parameter)
- EI:L792 — (n/a; edge)
- EI:L96 — (n/a)

EMS anti-patterns touching L15
- EI:L101, L511 — only two roles; role CHECK closed
- EI:L732 — public world-readable roster login
- EI:L731 — lock checked before PIN re-armed it forever; PIN rotation bumping `token_version` loses queued writes
- EI:L516 — single-tenant in code
- EI:L681 — `void_payment` open to any technician
- EI:L759 — secrets committed

---
## L16 overall module architecture (EI §12 portability rows and related)

§12 (L614-642)
- EI:L618 — Geofence verdict R1 + BSSID + test vectors: "Ports as-is (logic)" S
- EI:L619 — OS geofence monitoring: with changes M
- EI:L620 — Attendance punches, day rollup, shifts, adjustments: with changes M-L
- EI:L621 — pings -> intervals, sampler liveness: as-is S-M
- EI:L622 — privacy bounds: as-is S
- EI:L623 — travel breadcrumbs -> path-sum -> fuel: with changes M
- EI:L624 — anti-spoof flags, clock trust: as-is S-M
- EI:L625 — hash-chained money ledger + external anchor: as-is M
- EI:L626 — staff ledger + advances + payment-rail seam: as-is M
- EI:L627 — offline queues + classifier + origin marker: with changes M
- EI:L628 — job lifecycle state machine + evidence gates: with changes M-L
- EI:L629 — media signed-upload pipeline: with changes S-M
- EI:L630 — identity: with changes S
- EI:L631 — tenancy + settings registry: with changes M
- EI:L632 — payroll CSV + variance report: with changes S-M
- EI:L633 — low-cognitive-load UI rules: as-is S
- EI:L634 — push + local prompts: with changes S-M
- EI:L635 — tech metrics panel: with changes S
- EI:L636 — WhatsApp, catalog, customers, bill/negotiate: not applicable
- EI:L637 — ops console: optional, concept only
- EI:L639-642 — "Overall": all rewrite; "The best assets are the written rules and their test cases"; build Rust test suite from `test_derive.py`, `verdict.py`, route tests

Other
- EI:L77 — "What ports is the algorithms, rules, data model and invariants. Most of them are small, pure functions with good tests"
- EI:L78-84 — "Most valuable to port" six items
- EI:L93 — §1 Shape: modular monolith, vertical slices, same-named folders per runtime, slice walls enforced (import-linter, ESLint)
- EI:L95 — twelve backend slices
- EI:L134-135 — shared verdict + contract vectors across runtimes
- EI:L409 — `chain.py` stdlib-only
- EI:L505 — "shared core crate"
- EI:L641 — pure functions + JSON contract file
- EI:L595 — need: vehicle entity (vehicle table)
- EI:L705 — B3.1 raw + resolved
- EI:L706 — B3.2 snapshot + FK
- EI:L707 — B3.3 minor-unit money
- EI:L708 — B3.4 fact date vs audit time
- EI:L711 — B3.7 JSONB policy and loose-reference policy
- EI:L713 — B3.9 merge pointers and pending review
- EI:L714 — B3.10 asset entity -> Vehicle
- EI:L716 — B3.12 Kimball fact types and read layer
- EI:L717 — B3.13 timeline + transactional outbox
- EI:L722 — B3.18 API versioning
- EI:L730 — B4.3 cross-slice access answer ("media slice asks the jobs service")
- EI:L787 — B8.4 executable architecture rules; "In Rust, use crate boundaries plus a `cargo deny` / grep test"
- EI:L801 — B8.18 architecture decision aids; anti-roadmap (no microservices, Kafka, K8s, GraphQL, IoT platform)
- EI:L802 — B8.19 index set / paging
- EI:L808 — B9 appliance catalogue: only pattern (bilingual chip vocabularies with `pending_review`) carries over
- EI:L19-21 — completeness counts (322 index rows; 99 Part B entries)

EMS anti-patterns touching L16
- EI:L799 — B8.16 lessons: correct patterns built for money never generalised; tests pinned broken behaviour; mocked repos hid FK defects
- EI:L177 — runtime-duplicated logic drifted (TS does not consume vectors)
- EI:L363 — constants kept in sync "only by a comment"
- EI:L802 — offset paging

---
## Entries that fit no domain (or only the product shell)

- EI:L414-476 — §7 UI rules, design tokens, touch targets, wizards, known gaps (no UI domain among L01-L16); L476 tension points to L07
- EI:L424-439 — §7 rules 1-4, 7-8, 11, 14-16 (big icons, one obvious button, three cards, bilingual tap-chip labels, Urdu default `language_pref`)
- EI:L416-420 — finding "there is no written 'three things on a single page' rule in the repo"
- EI:L441-455 — design tokens and touch-target sizes
- EI:L466-475 — §7 port verdict (design rules; "put tokens in one theme module")
- EI:L103 — locale Karachi / PKR / Asia/Karachi
- EI:L610 — need: i18n framework (nearest L09, L13)
- EI:L636 — §12 row not-applicable
- EI:L542, L572 — WhatsApp not relevant
- EI:L768 — B7.2 server refusals reach user (UI pattern)
- EI:L770 — B7.4 demo honesty labels
- EI:L772 — B7.6 month dot grid (UI; also L05)
- EI:L778 — B7.12 date helpers, toasts, crash fallback, Sentry boundary
- EI:L761 — B6.9 profile screen
- EI:L784-791 — B8.1, B8.5-B8.8 test/CI practices (nearest L12, L16)
- EI:L799 — B8.16 recorded review lessons (process)
- EI:L788-789 — boot gate, migration tests (nearest L12)
- EI:L808-816 — B9 whole table (judged not applicable by EI): catalogue L808, customers L809, intake L810, outcome/reliability index L811, WhatsApp L812, bill/negotiation L813, troubleshooting/demo L814, stock/ERP/tax L815, Railway/hang-stub L816
- EI:L685 — B1.17 blockchain payroll N/A (nearest L06/L14)
- EI:L89-124 — §1 table as a whole is cross-domain (stack facts)
- EI:L85 — "Paths noted but not analysed" (agent/orchestration material, out of scope)
- EI:L51-53 — "Deliberately left out" (agent/process material)

---
## Overlaps (items EI places in more than one candidate domain)

- Hash-chained ledger: L02 (EI:L397, L83) and L06 (EI:L563, L59) and L14 (EI:L59)
- Selfie: L02 (EI:L391), L04 (EI:L746), L08 (EI:L746 biometric law)
- Mock-GPS / clock-drift / trust windows: L01 (EI:L288, L304) and L02 (EI:L387-389) and L03 (EI:L288-295)
- Path-sum, teleport filter: L01 (EI:L288-291), L02 (EI:L394), L03 (EI:L289-303)
- Maps/tiles: L11 (EI:L324, L605) and L09 (EI:L97) and L12 (EI:L605)
- Odometer photo / receipts: L03 (EI:L592, L404), L04 (EI:L740 bytes), L05 (EI:L743, L376)
- Consent log: L08 (EI:L709) and L07 (EI:L684) and L01 (EI:L240-242 bounds)
- k-anonymity / league: L07 (EI:L66, L601) and L08 (EI:L715)
- Notification framing: L07 (EI:L433, L673) and L13 (EI:L673)
- Bonus as `adjustment_credit` / fuel advance as `advance`: L06 and L07 and L03 (EI:L570)
- PaymentRail: L06 (EI:L562) and L14 (EI:L698)
- Offline queue: L10 and L09 (EI:L503-505, L627) and L16
- Device/service principals, tracker webhook: L02 (EI:L69), L15 (EI:L720), L12 (EI:L720), L03
- Tenancy/roles: L12 (EI:L516, L597), L15 (EI:L511-522, L598), L16 (EI:L631)
- Shift versioning, corrections shortening day: L01 (EI:L718-719), L05, L06
- Overnight/split shifts: L01 (EI:L247, L607), L05, L06
- Payroll CSV: L05 (EI:L545), L06 (EI:L201, L683)
- Evidence-by-bytes and media pipeline: L02, L03, L04, L12 (EI:L575-581, L740-742)
- Idempotency/`client_id`: L02 (EI:L398), L06 (EI:L694-695), L10 (EI:L710), L05 (EI:L339)
- Behaviour scoring: L01 (EI:L602), L07 (EI:L684), L08
- Min client version / replay tests: L09 (EI:L785, L798), L10, L12 (EI:L68)
- Real-time live map: L01 (EI:L721), L11, L12
- Settings registry (fuel price, tolerances, advance policy, bonus): L03 (EI:L699), L06, L07, L12 (EI:L517)
- Timeline + outbox (events/alerts): L12, L13 (EI:L717), L16
- Architecture lessons (EI:L801, L799): L16 and L12
- EI:L476 — peer-comparison tension: L07 (conflict) and L13 (framing rule)

---
## What EI did not read (EI:L30-49), grouped by domain

L12 server/ops/hosting/backups
- EI:L31 — `docs/RUNBOOK-SELFHOST.md` "(about 3,900 lines): headings and the §7-§8 introductions only" (basis of B8.9-B8.11, EI:L792-794)
- EI:L38 — `docs/adr/0001-database-region-topology.md` (context, options, Amendment 2) (basis of B8.17, EI:L800)
- EI:L44 — "Alembic migration bodies (only table names were taken)"
- EI:L45 — "the `ops/health.py` check bodies"
- EI:L37 — `docs/SOLUTION-ARCHITECT-GUIDE.md` (Parts 1, 2, 6 and 7 only) (also L16; basis of B8.18, EI:L801)
- EI:L35 — `docs/archive/phase1-backend-safety-plan.md` (to line 137) (also L15, B4.4 EI:L731)
- EI:L34 — `docs/archive/REMEDIATION-PLAN.md` (to line 240) (also L10 / L06; B2.7 EI:L697, B8.15 EI:L798)

L16 architecture
- EI:L32 — `docs/fixflow-target-erd.mermaid` "not read" (diagram of ERD spec, which was read in full)
- EI:L46 — "repository and schema bodies beyond greps"
- EI:L37 — SOLUTION-ARCHITECT-GUIDE (above)

L01 / L03 / L11 trips and routes
- EI:L41-42 — `TravelScreen.tsx` body read by structure only (EI:L40 `JobDetailScreen.tsx`, `ArrivalJobBillScreen.tsx`, `CompleteJobScreen.tsx` same line group)
- EI:L36 — `docs/lifecycle-audit-followups-2026-07.md` to about line 160 (source of travel bugs EI:L314-317 and SOP limits EI:L359-364)

L05 workflow / SOP
- EI:L40 — `src/features/jobs/pages/JobDetail.jsx` (1,454 lines): structure, header comments, greps only
- EI:L41 — `technician-app/src/features/jobs/JobDetailScreen.tsx` (1,161 lines): same
- EI:L42 — `ArrivalJobBillScreen.tsx`, `TravelScreen.tsx` body, `CompleteJobScreen.tsx`
- EI:L47 — "the body of `jobs/tests/test_service.py`"
- EI:L36 — lifecycle-audit-followups (partial)

L06 payroll / money
- EI:L43 — `backend/scripts/export_week_csv.py` (1,440 lines): structure only
- EI:L34 — REMEDIATION-PLAN (partial)

L08 privacy
- EI:L48 — "Missing from the repo: the 'July 2026 strategy review' (§4 data asset, §5 telemetry, **§6 human factors**)... cited by `docs/fixflow-erd-specification.md:3`"; "Ask the user for it." (§4 data asset and §5 telemetry touch L08; §6 human factors touches no domain, see section above)

L07 incentives / competition
- EI:L48 — strategy-review gap (human factors; the "most likely written home of the 'three things on a single page' rule")

All domains
- EI:L19-23 — counts; "I did not deduplicate exactly" (L26); "I did not keep a per-row tally of which partial rows needed nothing" (L28)
- EI:L49 — "Test counts are counts of test functions. I did not run any tests."
- EI:L15 — only "about ten of the most important claims" checked against source by the EI author
- EI:L5-13 — enumeration by six subagents; the six scopes (L8-13) map: backend core -> L01, L06, L12, L13, L15; jobs/media -> L03, L04, L05, L06; web -> L12 (ops), L16; mobile -> L01, L09, L10; docs -> L07, L08; engineering -> L12

Not covered by EI (no EI line found): liveness (L04), overtime rules (L05), location data retention period (L08), tile hosting specifics beyond L324/L605 (L11), iOS push (L13).

DONE
