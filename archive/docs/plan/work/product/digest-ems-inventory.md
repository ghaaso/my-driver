# Digest of docs/scout/ems-feature-inventory.md (816 lines)

All numbers are line numbers in the source file ("L"). "§" = section number in the source. "B1.x" etc = Part B entry ids. Facts only. EMS = FixFlow / EMS Workshop 1 (Python FastAPI + React + Expo Android-only; appliance repair shop in Karachi; no Rust anywhere, so every port is a rewrite, L77, L660).

## 1. Structure (heading, line range)

| Lines | Heading |
|---|---|
| 1-4 | Title; scout report, read-only, 2026-12-05 |
| 5-54 | Completeness (pass 2): method (6 subagents, L7-15), counts table (L17-23), meaning of counts (L25-28), not read / partly read (L30-49), deliberately left out (L51-53) |
| 55-71 | Most valuable items for My Driver the user did not name (ranked, 12 items) |
| 72-86 | §0 Summary (resolved path, not Rust, 6 most valuable ports) |
| 89-125 | §1 Stack and architecture (table L91-103; cloud APIs L105-113; how it avoids more cloud L115-124) |
| 128-190 | §2 Geofencing (verdict L180) |
| 194-259 | §3 Attendance and presence (verdict L253) |
| 263-324 | §4 Location and map tracking; 4.1 on-duty pings L265-270; 4.2 job-travel breadcrumbs/route/fuel L272-324 (verdict L319) |
| 328-377 | §5 SOP / workflow tracking (verdict L367) |
| 381-410 | §6 Anti-spoofing and tamper detection (table L385-399; "Not present" L401-406; verdict L408) |
| 414-476 | §7 Visual cognitive-load rules, tokens, UI (rules table L422-439; tokens L441-448; verdict L466) |
| 480-505 | §8 Offline behaviour and sync (verdict L503) |
| 509-522 | §9 Roles, permissions, multi-tenancy (verdict L519) |
| 526-583 | §10 Notifications, reports, scoring, ranking (push L528-532; local L534-537; customer msg L539-542; reports L544-549; scheduler L551-553; scoring L555-558; staff money L560-565; verdict L567-572); "Other subsystems" L574-583 (media L575-581, identity L582-583) |
| 587-610 | §11 What My Driver needs that EMS lacks (19-row table L589-610) |
| 614-642 | §12 Portability summary (table L616-637; overall L639-642) |
| 646-661 | Part B intro and abbreviations (BR, HOW, GAP, ERD, FG, LAF, PRR) |
| 663-686 | B1 Incentives, pay, motivation (17 entries) |
| 687-699 | B2 Money integrity and correction patterns (9) |
| 701-722 | B3 Data-model patterns (18) |
| 724-734 | B4 Access control, identity, privacy (7) |
| 736-747 | B5 Evidence and media (8) |
| 749-761 | B6 Mobile app shell and UX (9) |
| 763-778 | B7 Web manager console (12) |
| 780-802 | B8 Engineering practices, tests, CI, ops (19) |
| 804-816 | B9 Reviewed, judged not applicable (9 rows) |

Verdict vocabulary: PORTS AS-IS / WITH CHANGES / NOT APPLICABLE, effort S/M/L (L660). Index counts (L19-23): 322 index rows (backend core 74, backend jobs/media 39, web 41, mobile 43, docs 79, engineering 46); 80 fully covered pre-pass, 116 partly, 126 not covered; Part B adds 99 entries + 9 B9 rows (L23). 322 is not deduplicated (L26).

## 2. Ranked shortlist (L55-70; user already named geofencing, SOP, three-things-per-page, L57)

| Rank | Ids | Name | Why (L) |
|---|---|---|---|
| 1 (L59) | §10, §6, B1.6, B2.8 | Append-only staff ledger + hash chain + advances + PaymentRail | tamper-evident rail for employer-funded incentives and fuel/salary advances; signed by kind, void not edit, exactly-once disbursement |
| 2 (L60) | B1.3, B1.5 | Daily earnings feedback, gross vs net, gain-only pushes | cheapest motivational lever; makes driver want the app without paying faster |
| 3 (L61) | B1.1, B1.2, B1.8 | Clean-day bonus design | derived visible progress, rolling window, stored awards, manager approval, published rules; "never pay on an unverified signal" |
| 4 (L62) | B1.12, B1.11 | "Work for the worker, not only on them"; additive-only money | core adoption principle; legal reason to avoid fines |
| 5 (L63) | B2.1-B2.5 | Idempotent money writes, freeze, revisions, reason-required corrections | one writer, replay-safe, frozen once approved (fuel claim, cash, bonus) |
| 6 (L64) | §8, B6.5 | Offline queue engine with one origin-aware error classifier | drivers in poor coverage; survived a fleet-wide outage |
| 7 (L65) | B5.1, B5.4, B5.5 | Byte-verified evidence + resumable checklist wizard | odometer photos, fuel receipts, pre-trip checklist, "already done" guard |
| 8 (L66) | B3.5, B3.11 | Consent log + PII/pseudonymous zones + k-anonymity | proves tracking consent; enables cross-household league; resolves B1.10 |
| 9 (L67) | B3.14, B3.15 | Versioned duty rules + corrections that can shorten a day | schedules change; forgotten clock-outs common |
| 10 (L68) | B8.2, B8.15 | Field-client replay tests + deploy-ordering rule + min-client-version endpoint | phones lag server; EMS still has no forced-update path |
| 11 (L69) | B3.16 | Device/service principals + webhook ingest | shape for hardware GPS tracker, OBD-II dongle, fuel-card feed (strongest future anti-spoof for fuel) |
| 12 (L70) | B8.9-B8.11 | Self-host ops: no published ports, restore gate, backups with prune safety, dead-man heartbeat, restore drills | fits "little cloud dependency" goal |

Separate "most valuable to port" list in §0 (L78-84): 1 verdict rule R1; 2 ping interval algebra + sampler liveness; 3 route distance to fuel (path-sum, teleport filter, circuity); 4 anti-spoof evidence model; 5 hash-chained ledger; 6 offline queue + classifier. §12 overall (L639-642): best assets are written rules and test cases; build Rust tests from `test_derive.py`, `verdict.py`, route/path-sum tests.

## 3. Item counts and themes

### Counts per section
- §1-§12 are narrative sections, not itemised: §6 has 13 signal rows (L387-399) + 5 "not present" bullets (L402-406); §7 has 16 rule rows (L424-439); §11 has 19 need rows (L591-610); §12 has 20 rows (L618-637); §10 lists 7 subsystems (push, local, WhatsApp, reports, scheduler, scoring, staff money) + media + identity.
- Part B: B1 17 (L669-685), B2 9 (L691-699), B3 18 (L705-722), B4 7 (L728-734), B5 8 (L740-747), B6 9 (L753-761), B7 12 (L767-778), B8 19 (L784-802), B9 9 rows (L808-816). Total 99 entries (matches L23) + 9 B9 rows.
- Verdict tallies in Part B are not stated by the file; not tallied here.

### (a) Geofence / attendance / presence
- Geofence §2 L128-190: R1 verdict rule L147-154 (unknown if accuracy missing/<=0/>100 m or mock; inside if d+a<=r; outside if d-a>r; BSSID promotes unknown to inside only L152); enter/exit confirmation, 3 min debounce, 20 s dwell re-check, hysteresis max(1.5r, r+40 m) L142-146; one fence per shop L175; flag-only never blocks L176; phone still uses raw point-in-radius L177; iOS unsupported L178; changes for My Driver (many fences, parking-spot fence, polygons, home as attendance) L182-190.
- Attendance §3 L194-259: punches insert-only L210-215; day statuses holiday/absent/field/half/present + late + order_violation L224-230; duty_intervals inside/outside/no_data/unknown L231-233; sampler states L234; variance report L235; tracking only while clocked in, 4 layers, 14 h failsafe, no locate-now, never auto-punch L236-242; known limits (overnight shifts unrepresentable, payroll CSV frozen, leave manager-only) L246-251; driver changes (field/away redefined, reconcile against trips, selfie optional, "waiting" state) L255-258.
- Part B: B3.14 L718 (versioned duty rules), B3.15 L719 (corrections shorten day), B1.4 L672 (daily-wage accrual from attendance), B7.5 L771, B7.6 L772, B7.7 L773, B7.8 L774 (fence/shift editors), B6.1-B6.4 L753-756 (permissions, onboarding order, headless tasks, honest-unknown status), B5.7 L746 (selfie), B4.1 L728 (claim/assign shared drivers).
- §11 rows: multiple geofences L596; overnight/split shifts L607. §12 rows L618-622.

### (b) Map tracking, trips, routes, offline tracking
- §4 L263-324: pings L265-270 (5 min cadence, Balanced, 1,000 queued offline ~9 days, window 240 h back / 2 min forward); breadcrumbs L272-312 (20 s / 50 m High accuracy sampler, 4 h MAX_TRAVEL failsafe L285, trust filter accuracy >50 m and mock dropped L288, path-sum needs >=5 samples, skip <10 m, skip >35 m/s L289-292, leg ladder with 1.35 circuity L293-296, origin fallbacks L297-301, round trip L302, fuel = km x rate snapshotted L303, clock trust 48 h L304, maps L306-310 (Leaflet+OSM web, react-native-maps/Google phone, decimate_trail, geocoder pipeline)); known bugs L314-317 (double offline depart punch corrupts route); My Driver changes L319-324 (trips as entity, failsafe = shift cap, odometer cross-check, km/L, replace OSM public tiles).
- §11 rows: trip logging L594; route vs expected-route / detour L604; offline maps / self-hosted tiles (PMTiles) L605; driving-behaviour scoring L602.
- Part B: B3.17 L721 (no real-time channel; live vehicle map wants SSE/WebSocket), B7.9 L775 (trip/day detail page), B3.16 L720 (hardware tracker / OBD source tagging), B3.18 L722, B8.19 L802 (keyset paging for trip/ping history), B1.16 L684 (driving-behaviour scoring, accelerometer = new privacy channel).
- Offline queue: §8 L480-505 (drain order L490; classifier L497; origin header L498), B6.5 L757, B2.7 L697, B6.4 L756.

### (c) SOP, checklists, daily workflow, tasks
- §5 L328-377: guarded state machine open->waiting->ready->closed L337-340; server gates (reason for wait/abandon, close needs closing-phase media, completion form, bill freeze) L341-346; evidence-gap report L347; client checks (arrival gate 100 m / 250 m, >=2 before + >=2 condition media, forward-only resumable wizard) L348-352; **SOP steps hard-coded, no configurability L353**; known limits L359-365; My Driver needs configurable checklist templates + per-day instances (examples: morning vehicle check, school run, office drop, wait, evening return, park/lock with odometer photo) L375-377.
- §11 L599 (configurable SOP templates). B5.5 L744 (resumable wizard = engine for daily SOP), B5.4 L743 (evidence gates, odometer photo start/end, pre-trip walk-around video), B5.6 L745 (voice notes), B4.1 L728 (claim/assign), B3.9 L713 (driver-added places await approval), B1.1 L669 (clean day = SOP complete + on time + no fuel anomaly).
- Wizards: create-job 4 steps, arrival 6 steps L458-460.

### (d) Fuel, mileage, odometer, expenses
- EMS has only a running-cost-per-km estimate, not fuel accounting L323, L591. Absent: receipt OCR, fuel-pump photo checks, odometer photos L404. Rate seed Rs 20/km, per-shop setting, snapshotted L303.
- §11 L591 (fuel accounting), L592 (odometer verification), L593 (km/L model per vehicle), L595 (vehicle entity), L609 (expenses beyond fuel: tolls, parking, car wash).
- Part B: B2.1 L691 (single writer + revisions), B2.2 L692 (freeze, manager override with reason), B2.3 L693 (flag above expected, cap, escalate), B2.4 L694 (idempotent payments, void), B2.5 L695 (idempotency key lifecycle), B2.7 L697 (pending overlay), B2.8 L698 (PaymentRail; JazzCash/Easypaisa seam), B2.9 L699 (policy settings: fuel price, km/L baseline, tolerances), B3.2 L706 (snapshot rates), B3.10 L714 (asset becomes Vehicle), B1.6 L674 (fuel/salary advance), B5.1 L740, B3.16 L720 (fuel-card feed), B9 L815 (derive tank inventory from movements; flag negatives; stale-count badge).
- Ledger and advances §10 L560-565, B1.6-B1.7 L674-675, B1.15 L683.

### (e) Anti-spoofing, fake GPS, attestation, tamper, integrity
- §6 L381-410: principle "flag, never block" L383; signals: mock flag L387, Wi-Fi BSSID L388, clock drift >=120 s flag + trust windows L389, confidence circle L390, selfie L391, presence vs punch variance L392, coverage honesty L393, teleport/jitter filter L394, origin sanity L395, insert-only evidence L396, hash-chained money log with daily verify and emailed head hash anchor, tail truncation limit L397, idempotency L398, auth hardening L399.
- **Not present (L401-406):** no Play Integrity/SafetyNet, root detection or device binding; no accelerometer/activity cross-checks; no receipt OCR / pump photo / odometer photo; no tamper detection on local queue (plain JSON AsyncStorage); no payload signing.
- §11 L603 (device-integrity anti-spoofing needed because drivers have motive to spoof for fuel claims). §6 verdict L408-410 (My Driver must add fuel-specific anti-fraud).
- Part B: B3.4 L708 (hash covers creation-immutable fields), B3.13 L717 (outbox flaws), B5.1-B5.3 L740-742, B1.2 L670, B1.13 L681 (lock write paths before a metric drives pay), B3.16 L720 (hardware sources), B8.3 L786.

### (f) Incentives, rewards, scoring, gamification, competition, leaderboards
- §10 L555-558: `tech_metrics` raw stats only, "a HUMAN decides pay — never a formula"; no leaderboard/bonus/commission/points/ranking exists; bonus spec 3.7 blocked because refail signal dead (L558). Staff money L560-565. Verdict "Scoring: NOT APPLICABLE / must be built" L571.
- §11 L600 (incentives engine absent), L601 (leaderboards absent; EMS forbids peer comparison; cross-household league opt-in anonymised, streaks, badges; needs privacy design), L602 (driving-behaviour scoring), L608 (driver earnings view).
- §7 L476 tension note; §7 rule #10 L433.
- B1 whole table L663-685: B1.1 L669 clean-job bonus; B1.2 L670 empty-signal lesson; B1.3 L671 daily feedback; B1.4 L672 daily-wage; B1.5 L673 framing; B1.6 L674 advances; B1.7 L675 own ledger; B1.8 L676 publish rules, targets reachable in ~3-5 weeks; B1.9 L677 human decides pay; B1.10 L678 no leaderboards; B1.11 L679 no penalty kind; B1.12 L680; B1.13 L681; B1.14 L682 ethics as tests; B1.15 L683; B1.16 L684 no behaviour scoring; B1.17 L685 blockchain payroll rejected.
- B3.11 L715 (league via k>=20), B3.12 L716 (leaderboards read from rollups), B6.9 L761 (profile becomes earnings and rank screen), B7.10 L776 (open W2/W3/W10 manager screens).

### (g) Privacy, consent, retention, data minimisation, labour law
- Tracking bounds L236-242 (on-duty only, 14 h cap, visible foreground notification, no locate-now). Biometric/face recognition dropped for consent and storage law L746 (B5.7). Wage deductions legally constrained in Sindh L679 (B1.11). Driving behaviour = new privacy channel L684 (B1.16). WhatsApp cut / not relevant L541-542.
- B3.5 L709 (consent event log; ordering bug: out-of-order replay of old `given` re-grants consent), B3.11 L715 (PII vs pseudonymous zones, anonymise on deletion), B4.2 L729 (minimised view; `job_pii_minimise_unclaimed`), B4.5 L732, B4.6 L733, B5.7 L746, B1.12 L680, B1.14 L682, B1.11 L679, B6.7 L759 (secrets in repo).
- §9 L517 (PII minimisation setting key). No retention policy or data-retention schedule is described anywhere in the file (grep: no retention section).
- Key claim L536? n/a. Unbacked: file never states a retention period for location data other than ping backdate window L251 and queue limits.

### (h) Notifications, messaging
- §10 L528-542: FCM HTTP v1 direct, only `notify_assignment`, best-effort L529; local geofence prompts L535; travel prompts L536 (debounce 1 h / 10 min); deep link L537; WhatsApp only (cut by owner, not relevant) L539-542, L572. L568: FCM only cloud push; UnifiedPush/ntfy self-host alternatives.
- B1.5 L673 (framing, template keys, send after commit, FCM data strings, `tag` param collapse), B1.3 L671 (push only on gross increase), B3.13 L717 (outbox for employer alerts), B9 L812 (WhatsApp patterns kept: claim-and-commit before external call; HMAC webhook), B6.2 L754 (notification permission first), §7 L428-429 (buzz, bilingual notification).
- §11 / §12: push row L634.

### (i) Multi-tenant, roles, households/employers
- §9 L509-522: roles `tech`/`manager` only (DB CHECK) L511; code single-tenant with DEFAULT_SHOP_ID L516; tenant isolation (repository scoping vs RLS) is an open ADR L516; append-only versioned `shop_setting` registry L517; My Driver tenant = household/employer, roles owner/family_member/driver/fleet_admin, real isolation from day one L520-522.
- §11 L597 (real multi-tenancy; drivers possibly shared across households), L598 (household roles; spouse approves a fuel advance).
- B2.9 L699, B3.16 L720 (machine principals), B4.1-B4.7 L728-734 (claim, minimised views, login hardening, device pairing instead of roster, shared-phone protection, operator recovery), B1.6 L674 (optional spouse/owner approval), B7.10 L776.
- Auth §1 L101, §10 L582.

### (j) Offline-first, sync, storage
- §1 sync model L100 (server source of truth, local queue write is the success, idempotency via client_id, no conflict resolution, no sync library); storage L99 (Postgres 17, R2 signed URLs); §8 L480-505; §3 L269-270 (queue sizes); §10 media L575-581.
- §6 L405 (queue plain JSON). B2.5-B2.7 L695-697, B3.6 L710 (client_id missing on notes/assign/adjustments/media-create/negotiate), B3.13 L717, B3.18 L722, B5.1-B5.3 L740-742, B5.4 L743, B6.4-B6.5 L756-757, B7.3 L769, B8.2 L785, B8.12 L795, B8.15 L798, B8.17 L800 (latency lesson).
- §8 verdict L503-505: SQLite-backed queue (`rusqlite`/`sqlx`).

### (k) Cloud dependencies (L105-124 unless noted)
| Dependency | Features that need it | L |
|---|---|---|
| Cloudflare R2 (S3-compatible; MinIO/Garage work) | media, selfies, payroll CSV exports (weekly CSV written to R2) | L107, L545, L581 |
| Firebase FCM HTTP v1 (direct; backend signs RS256 assertion) | push (`notify_assignment` only) | L108, L529, L568 |
| OpenStreetMap public tile servers (no key; usage policy) | web maps (TravelMapCard, GeofenceCard) | L109, L97, L324 |
| Google Maps SDK / google-services.json (react-native-maps default on Android) | phone map | L110, L96, L308 |
| Platform geocoder via expo-location (Google Play Services) | address search; no paid Places API | L112, L310 |
| Google Maps `google.navigation:` intent | navigation hand-off | L113 |
| Optional/off: Sentry, Meta WhatsApp Cloud API, SMTP relay (chain-anchor email), Cloudflare Tunnel/Access | error tracking; WhatsApp; ledger anchor; deploy edge | L111, L397 |
| Cloudflare Tunnel (deploy edge), EAS Build (app builds) | deployment | L102 |
No cloud geofencing API (L167); no routing or snap-to-road API (straight line x 1.35, L121); in-process scheduler (L552). Committed Maps API key and Sentry DSN in repo: L759. Avoidance list L115-124. Future cloud-ish inputs: vendor GPS tracker cloud via webhook L720.

### (l) Other large themes
- Cognitive-load / UI rules §7 L414-476 (no written "three things" rule exists in the repo L416-419; applied in code L420; 16 verbatim conventions L422-439; tokens L441-448; touch targets L450-455; no i18n framework L463; default language Urdu L437 row 15). Verdict: write the rule down L468-475.
- Engineering and ops B8 L780-802 (19 entries); data-model B3 L701-722; mobile shell B6; web console B7.
- Architecture decision aids and anti-roadmap B8.18 L801.
- Platform: iOS decision L606, L178; Android permission recipe B6.1 L753.
- Self-hosted tiles / offline maps L324, L605; i18n L610.
- Vehicle entity and maintenance/documents reminders L595.

## 4. Open questions, decisions, "decide early" flags

| L | Flag | Item concerned |
|---|---|---|
| 48 | "Ask the user for it": the July 2026 strategy review (§4 data asset, §5 telemetry, §6 human factors) is cited at ERD:3 but missing from the repo; likely home of the "three things per page" rule | §7 UI rule (also L419) |
| 476 | "Tension to resolve ... the product owner needs to decide how leaderboards are framed (gain-framed, opt-in, private rank vs public)" | §7 rule 10 vs competition goal |
| 678 | "CONFLICT with the My Driver goal"; if competition ships, opt-in, gain-framed, private rank or anonymised cross-household league with k-anonymity; treat EMS reasoning as risk list | B1.10 |
| 606 | iOS support: "Decide early" (BSSID and mock flags do not exist on iOS) | §11 |
| 187-189 | Client stack choice drives mobile geofencing rebuild (Kotlin, Rust core via UniFFI, Flutter, Tauri-mobile) | §2 |
| 516 | Tenant isolation (repository scoping vs RLS) is an open ADR in PRR | §9 |
| 521 | "real tenant isolation from day one" | §9 |
| 679 | "Check Pakistani labour law before adding any deduction" (fines for fuel/speeding carry same risk) | B1.11 |
| 684 | Phasing: manual incentives first, then behaviour scoring with explicit consent | B1.16 |
| 676 | Bonus thresholds should be reachable in ~3-5 weeks and sanity-checked against real data | B1.8 |
| 698 | "Note the platform's money-handling rules" for JazzCash/Easypaisa/bank seam | B2.8 |
| 720 | "Name the first device; do not build an IoT platform first" | B3.16 |
| 721 | Live vehicle map wants SSE/WebSocket from the start | B3.17 |
| 722 | Version API (`/api/v1`) and currency in field names from day one | B3.18 |
| 798 | Build a min-version / force-update endpoint from day one | B8.15 |
| 753 | Play Store restricts battery-exemption permission; EMS ships internal APK | B6.1 |
| 186, 258, 746 | Selfie: drop by default or keep as employer-configurable; no biometrics | §3, B5.7 |
| 258 | Redefine `field`/away; add "waiting" duty state | §3 |
| 322 | Sampler failsafe should be shift cap, not 4 h | §4.2 |
| 324, 605 | Tile provider: self-host (PMTiles) or paid | §4.2, §11 |
| 732 | Device pairing (QR/invite) instead of public roster login | B4.5 |
| 709 | Add ordering guard to consent log | B3.5 |
| 717 | Fix seq visibility and seed cursors at head before using outbox for alerts | B3.13 |
| 674 | Seed a system-actor row; use pay-period caps for advances | B1.6 |
| 696 | Port the reason rule, not the note-as-reason hack | B2.6 |
| 558, 669 | Bonus spec 3.7 never built; blocked on dead refail signal | §10, B1.1 |
| 564 | Advance "% of accrued" cap uses lifetime gross, stops binding within months | §10 |
| 30-49 | Not read or partly read: RUNBOOK-SELFHOST (about 3,900 lines), ERD mermaid, parts of 4 other docs, JobDetail.jsx, etc. | completeness caveats |
| 26, 28 | Counts not deduplicated; no per-row tally for partial rows | completeness |
| 249, 247-251 | Known limits: overnight shifts, frozen payroll CSV, leave workflow | §3 |

No explicit "user must choose" list exists beyond the above.

## 5. Part B summary

L646-816 (171 lines). 99 entries in 8 groups, plus 9 B9 not-applicable rows (L804-816):
- B1 Incentives, pay, motivation: 17 (L663-685)
- B2 Money integrity: 9 (L687-699)
- B3 Data-model patterns: 18 (L701-722)
- B4 Access, identity, privacy: 7 (L724-734)
- B5 Evidence and media: 8 (L736-747)
- B6 Mobile app shell and UX: 9 (L749-761)
- B7 Web manager console: 12 (L763-778)
- B8 Engineering practices: 19 (L780-802)
- B9 Not applicable: 9 rows (appliance catalogue; customers/phone; job intake; outcome auto-link; WhatsApp; bill sheet; troubleshooting/demo; stock/ERP/tax; Railway deploy), L808-816.
Source doc abbreviations L653-659. B1.17 and B3.10 etc carry verdicts; "NEW" verdicts: B3.17 L721, B8.15 L798.

## 6. What EMS did badly / must not be copied / red lines / anti-roadmap

- Hard-coded SOP steps, no configurability L353, L377.
- Single fence per shop L175; single-tenant code with only tenant columns L516, L597.
- No leaderboard, peer comparison; "public relative standing reads as humiliation"; gamified points/badges rejected, EMS decision B1.10 L678; notifications "never loss-framed, never a warning, never a peer comparison" L433, L673.
- Additive only, no penalty/clawback/auto-deduction, DB CHECK blocks `penalty` kind; legally constrained in Sindh L679.
- No behaviour scoring (accelerometer = privacy channel) L684; "human decides pay, never a formula" L557, L677.
- Blockchain payroll rejected L685.
- Flag never block; no 4xx on a field action L432, L383, L176, L437 row 14.
- Tracking only while clocked in, no locate-now, never auto-punch a forgotten clock-out ("would fabricate attendance evidence") L236-242.
- Face recognition dropped (biometric consent/storage law) L746.
- Bugs and gaps in EMS: double offline depart corrupts route L315; replayed media-create leaves orphan row satisfying close gate L361; `log_payment` accepts cash on closed job L360; upload-state map loses entries L362, L744; constants kept in sync by comment only L363; corrections cannot shorten a day L719; consent out-of-order replay re-grants L709; outbox seq skip and cursor-at-0 replay L717; dead refail signal made bonus "clean" mean "no data" L670; advance auto-approve dead on arrival, voided advance blocks cooldown, reject accepts failed L674; login lock re-armed forever L731; PIN rotation must not bump token_version L731; `head_size()` None ambiguity L740; no min client version L798; bytes replaceable in 600 s URL window L741; 1,454-line JobDetail monolith L775 and 1,161-line phone screen L464; no screen-level tests L760; secrets committed (Maps key, Sentry DSN) L759; no Sentry DSN in prod L801; no i18n L463; phone's evaluateFix not on R1 L177; latency lesson (app sfo, DB Mumbai ~230 ms/query, POST /payments ~4.6 s) L800; web idempotency key minted per attempt double-charged L695; offset not keyset paging L802; no tamper detection on local queue L405; no attestation/root/payload-signing L402-406; no real-time channel L721; uses OSM public tiles in production L324.
- Anti-roadmap (B8.18 L801): no microservices, Kafka, K8s, GraphQL, IoT platform before first device; "extend, don't rebuild"; adapter Protocol per external system; docs rot ("upcoming", placeholder URLs).
- Review lessons L799: patterns built for money not generalised to lifecycle/evidence; tests pinned broken behaviour; mocked repos hid FK defects; default-path fixture was untested fraud path; confident docstring stops review; scope exclusions became blind spots.
- Do not deploy a server gate before the client that satisfies it is on every phone L798. Do not roll back deployment once DB head ahead of code, and no downgrades L712. Never pay on a metric whose data source is not proven populated L670.
- Guardrails as tests (B1.14 L682): "a future agent will helpfully add a leaderboard".

DONE
