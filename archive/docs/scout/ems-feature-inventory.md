# EMS Workshop 1 → My Driver: feature inventory and portability

Scout report, read-only, written 2026-12-05. No code was copied and nothing in EMS Workshop 1 was changed.

## Completeness (pass 2, same day)

**How the index was built.** Six read-only subagents enumerated the live `main` code (`EMS_workshop1\.claude\worktrees\coord-main`), one scope each:
1. backend core slices: identity, attendance, tenancy, notifications, telemetry, ops, health, core, shared, scripts, tables;
2. backend jobs, media, customers, catalog and customer messaging;
3. the web manager console and the ops console;
4. the mobile technician app;
5. every product and design document;
6. engineering practice: tests, CI, self-hosting, hardening, performance, release.

Each listed every endpoint group, service, scheduler job, table, screen, flow, library module, documented rule and decision in its scope, and marked whether §1–§12 already covered it. I then checked about ten of the most important claims against the source myself (the BR and HOW quotes, the lock technique, the FCM endpoint, the transition table).

| Measure | Count |
|---|---|
| Index rows across the six scopes | **322** (backend core 74, backend jobs/media 39, web 41, mobile 43, docs 79, engineering 46) |
| Already fully covered by §1–§12 before this pass | 80 |
| Partly covered before this pass | 116 |
| Not covered before this pass | 126 |
| **Entries added in this pass** (Part B, at the end of this file) | **99 entries**, plus **9 rows** in the "reviewed, not applicable" table (B9) |

**What the counts mean**
- The 322 rows are index rows, not distinct items. A few items appear in two scopes (for example the geofence verdict rule, the path-sum, the outbox), so the number of distinct items is somewhat lower. I did not deduplicate exactly.
- All 126 previously uncovered rows are now in a Part B entry or in the B9 not-applicable table. Part B entries group related rows, which is why 99 entries cover them.
- Partly covered rows were deepened in Part B where the missing detail mattered: money rules, evidence, identity, tests and operations. The rest, mostly one-line stack mentions in §1, were judged already covered. I did not keep a per-row tally of which partial rows needed nothing.

**Not read, or read only in part**
- `docs/RUNBOOK-SELFHOST.md` (about 3,900 lines): headings and the §7–§8 introductions only.
- `docs/fixflow-target-erd.mermaid`: not read. It is a diagram of `docs/fixflow-erd-specification.md`, which was read in full.
- Read only partly:
  - `docs/archive/REMEDIATION-PLAN.md` (to line 240);
  - `docs/archive/phase1-backend-safety-plan.md` (to line 137);
  - `docs/lifecycle-audit-followups-2026-07.md` (to about line 160);
  - `docs/SOLUTION-ARCHITECT-GUIDE.md` (Parts 1, 2, 6 and 7);
  - `docs/adr/0001-database-region-topology.md` (context, options, Amendment 2).
- Very large files read only by structure, header comments and greps:
  - `src/features/jobs/pages/JobDetail.jsx` (1,454 lines);
  - `technician-app/src/features/jobs/JobDetailScreen.tsx` (1,161 lines);
  - `ArrivalJobBillScreen.tsx`, the `TravelScreen.tsx` body, `CompleteJobScreen.tsx`;
  - `backend/scripts/export_week_csv.py` (1,440 lines);
  - Alembic migration bodies (only table names were taken);
  - the `ops/health.py` check bodies;
  - repository and schema bodies beyond greps;
  - the body of `jobs/tests/test_service.py`.
- **Missing from the repo:** the "July 2026 strategy review" (§4 data asset, §5 telemetry, **§6 human factors**) is cited by `docs/fixflow-erd-specification.md:3` but is not in the repository. It is the most likely written home of the "three things on a single page" rule. Ask the user for it.
- Test counts are counts of test functions. I did not run any tests.

**Deliberately left out**
- Agent and process material, per the brief: `.claude/` (agents, skills, hooks, worktrees), `docs/program/`, orchestration documents, the agent-process parts of `CLAUDE.md`.
- The checked-out docs branch `docs/orchestration-design-2026-10`, which adds 179 commits of orchestration documents and no product code.

## Most valuable items for My Driver that the user did not name (ranked)

The user named geofencing, SOP tracking and the three-things-per-page UI.

1. **Append-only staff ledger + hash chain + advances + PaymentRail.** These are §10, §6, B1.6 and B2.8. The ledger is a ready-made, tamper-evident rail for employer-funded incentives and fuel or salary advances. Amounts are signed by kind, corrections are voided rather than edited, and exactly-once disbursement is designed in.
2. **Daily earnings feedback with gross vs net and gain-only pushes (B1.3, B1.5).** This is the cheapest motivational lever EMS identified. It makes the driver *want* the app without paying faster.
3. **Clean-day bonus design (B1.1, B1.2, B1.8).** Progress is derived and visible from day one, the window is rolling, awards are stored and manager-approved, and the rules are published. It also carries the lesson "never pay on an unverified signal". This is the blueprint for driver incentives.
4. **"Work *for* the worker, not only *on* them" and additive-only money (B1.12, B1.11).** This is EMS's core adoption principle for any monitored worker, plus the legal reason to avoid fines.
5. **Idempotent money writes with freeze, revisions and reason-required corrections (B2.1–B2.5).** Each fuel claim, cash hand-over or bonus has one writer, can be replayed safely, and is frozen once approved.
6. **The offline queue engine with one origin-aware error classifier (§8, B6.5).** Drivers spend hours in poor coverage. This design has already survived a fleet-wide outage.
7. **Evidence verified by bytes + resumable checklist wizard (B5.1, B5.4, B5.5).** This is the machinery for odometer photos, fuel receipts and the pre-trip checklist, including the "already done, don't overwrite" guard.
8. **Consent log + PII/pseudonymous zones + k-anonymity (B3.5, B3.11).** This is how location-tracking consent is proven, and how a cross-household driver league can exist without exposing households. It resolves the EMS "no peer comparison" rule (B1.10).
9. **Versioned duty rules + corrections that can shorten a day (B3.14, B3.15).** Drivers' schedules change and forgotten clock-outs are common. EMS documents both failure modes.
10. **Field-client replay tests + deploy-ordering rule + a minimum-client-version endpoint (B8.2, B8.15).** Phones lag the server. EMS learned this the hard way and still has no forced-update path.
11. **Device and service principals with webhook ingest (B3.16).** This is the integration shape for a hardware GPS tracker, an OBD-II dongle or a fuel-card feed. Those are the strongest future anti-spoofing sources for fuel.
12. **Self-host operations: no published ports, a restore gate, backups with prune safety, an off-box dead-man heartbeat, restore drills (B8.9–B8.11).** This fits the "little cloud dependency" goal directly.

## 0. Summary

- **Resolved path:** `C:\Users\User\Documents\projects\EMS_workshop1` (folder `EMS_workshop1`; the product inside is called **FixFlow**).
  - The main checkout is on the docs branch `docs/orchestration-design-2026-10`: 179 commits ahead of `main`, almost all orchestration docs. **The live source is `main` at `8c0c74c7` (2026-11-14)**, checked out read-only at `EMS_workshop1\.claude\worktrees\coord-main`. Every path below is relative to that worktree.
  - Other copies: about 16 review worktrees under `EMS_workshop1\.claude\worktrees\` (`rv2xx-*`, `p2b2-draintree`, `harness-ideas-*`), all detached HEADs of PR branches, plus `C:\Users\User\.fixflow-cache\lab\l3a\src\app-a31924a3818f` (a device-lab checkout). No folder matching the name exists under `OneDrive\Documents`, `C:\rust-work` or `Downloads`.
- **It is not Rust.** The stack is a FastAPI (Python 3.12) backend, a React 19 + Vite web manager console, and an Expo SDK 52 / React Native 0.76 Android-only technician app (TypeScript). The database is Postgres 17, media is on Cloudflare R2, and push goes directly to Firebase FCM HTTP v1. Nothing ports as code into a Rust project. What ports is the **algorithms, rules, data model and invariants**. Most of them are small, pure functions with good tests behind them, which makes them unusually easy to port.
- **Most valuable to port**, in order:
  1. The three-state geofence verdict rule (`backend/app/shared/verdict.py`), which has cross-runtime test vectors.
  2. The on-duty ping → inside/outside/no_data/unknown interval algebra and sampler-liveness states (`backend/app/features/attendance/derive.py`).
  3. Route distance → fuel, with breadcrumb path-sum, teleport filtering and a circuity fallback (`backend/app/features/jobs/service.py` `derive_route` / `path_sum_m`).
  4. The anti-spoof evidence model: mock-GPS flag, Wi-Fi BSSID, device-vs-server clock drift, trust windows, selfie, and "flag, never block".
  5. The hash-chained money ledger (`backend/app/features/attendance/chain.py`).
  6. The hand-rolled offline queue design with one error classifier (`technician-app/src/lib/syncClassification.ts`).
- **Paths noted but not analysed** (other scouts cover them): `docs/ORCHESTRATION-DESIGN-2026-10.md`, `docs/program/`, `docs/orchestration-design-2026-10` (branch), `.claude/agents/`, `.claude/skills/`, `.claude/worktrees/`, `CLAUDE.md` (agent ground-truth file; read here only for product invariants).

---

## 1. Stack and architecture

| Area | What EMS Workshop 1 uses | Source |
|---|---|---|
| Shape | Modular monolith with vertical slices. The same capability is a same-named folder in each runtime (`backend/app/features/attendance` ⇄ `technician-app/src/features/attendance` ⇄ `src/features/attendance`). Slice walls are enforced in CI: import-linter for the backend, ESLint `no-restricted-imports` for the web. | `ARCHITECTURE.md`, `docs/CODE-MAP.md` |
| Backend | FastAPI, Pydantic 2, SQLAlchemy 2 async + asyncpg, Alembic (head 0048, about 43 tables), APScheduler (in-process, single replica), PyJWT HS256, stdlib PBKDF2 for PINs, boto3 (R2 S3 API), httpx, sentry-sdk (off unless a DSN is set) | `backend/pyproject.toml`, `backend/app/main.py` |
| Backend slices (12) | identity, jobs, media, attendance, notifications, ops, health, tenancy, customers, catalog, telemetry, customer_messaging | `backend/app/features/*`, `CLAUDE.md` "The twelve backend slices" |
| Mobile | Expo SDK 52, RN 0.76.9, **Android-only**, needs an EAS dev build. expo-location + expo-task-manager (background geofence and location updates), expo-battery + expo-intent-launcher (battery-optimisation exemption), @react-native-community/netinfo (Wi-Fi BSSID), expo-image-picker (selfie and video), react-native-compressor (720p video), react-native-maps 1.18, expo-notifications, AsyncStorage | `technician-app/package.json` |
| Web | React 19, Vite 6, Tailwind 4, React Router 7, Leaflet 1.9 with **OpenStreetMap public tiles** (`https://{s}.tile.openstreetmap.org/...`), lucide-react icons, Plus Jakarta Sans font | `package.json`, `src/features/jobs/components/TravelMapCard.jsx:88`, `src/features/settings/components/GeofenceCard.jsx:92` |
| Ops console | Separate read-only Vite build (`ops.html`), served by the zero-dependency Node BFF `ops-server.mjs` | `CLAUDE.md` "Ops console" |
| Storage | Postgres 17. Self-hosted container in `docker-compose.prod.yml`; formerly Supabase, used only as a Postgres host (no RLS, GoTrue or PostgREST). Media bytes go to Cloudflare R2 through signed PUT/GET URLs, so the phone never holds credentials. | `CLAUDE.md` stack table |
| Sync model | The server is the source of truth. The phone writes to local queues first, and that local write *is* the success the UI shows. Queues drain later. Safety comes from **idempotency** (a client-generated `client_id` UUID with a unique index) plus **atomic conditional UPDATEs** (jobs `try_claim` / `try_transition`). There is no bidirectional sync or conflict resolution, and no sync library: the queues are hand-rolled. | `CLAUDE.md` "Offline engine", `technician-app/src/lib/outbox.ts` |
| Auth | Custom JWT (name + PIN → token), PBKDF2 PIN hash, PIN policy, login throttle, `token_version` revocation. Two roles: `tech`, `manager`. | `backend/app/features/identity/*` |
| Deploy | Self-hosted docker-compose on an owner-controlled VPS or home box, reachable only through a Cloudflare Tunnel. The mobile app is built with EAS Build. | `CLAUDE.md`, `docs/RUNBOOK-SELFHOST.md` |
| Locale | Karachi, Pakistan. `Asia/Karachi` timezone, PKR money in integer paisa, Urdu notes supported in hashes | `backend/app/features/tenancy/models.py` |

**Cloud APIs it depends on**

- Cloudflare R2, which is S3-compatible, so any S3/MinIO store works. Used for media and selfies.
- Firebase FCM HTTP v1, called directly (`backend/app/features/notifications/service.py:121`). The backend signs an RS256 service-account assertion and caches the OAuth token. `pyproject.toml` still mentions the Expo push service, but the code no longer uses it.
- OpenStreetMap public tile servers, for web maps (no API key, but subject to the OSM tile-usage policy).
- Google Maps SDK. `react-native-maps` defaults to Google on Android, and `technician-app/google-services.json` exists.
- Optional and off by default: Sentry, the Meta WhatsApp Cloud API, an SMTP relay (chain-anchor email), and Cloudflare Tunnel/Access (deploy edge).
- Address search uses the platform geocoder via `expo-location` (Google Play Services on Android). There is no paid Places API (`technician-app/src/features/jobs/create-job/addressSearch.ts`).
- Navigation hands off to Google Maps through the `google.navigation:` intent (`technician-app/src/features/jobs/TravelScreen.tsx:361`).

**How it avoids depending on more**

- Its own JWT auth instead of an identity provider.
- Plain Postgres with no vendor platform features.
- A self-hosted deploy.
- An in-process scheduler instead of cloud cron.
- Geofence and distance math done in-house with haversine. There are no routing or snap-to-road APIs: road distance is a straight line × a 1.35 circuity factor, or the sum of GPS breadcrumbs.
- OS-level geofencing on the phone instead of a cloud geofence service.
- No sync SaaS.
- A "build the seam, ship it OFF" posture for paid integrations (WhatsApp sender, payment rail, dispatcher).

---

## 2. Geofencing

**What it does for the user.** The employer draws a circle around the workplace (the workshop). The phone notices entering and leaving it even when the app is closed. It logs each crossing as evidence and nudges the technician to clock in or out. Manager settings edit the fence on a Leaflet map.

**Source paths**
- Phone: `technician-app/src/features/attendance/geofence.ts` (OS task, crossing confirmation, debounce, cache), `location.ts`, `wifi.ts`, `presenceQueue.ts`, `presenceSync.ts`, `attendanceNotifications.ts`, `useAttendanceBackground.ts`
- Server rule: `backend/app/shared/verdict.py` (ruling "R1", `RULE_VERSION = 2`), `backend/app/shared/geo.py` (haversine), `technician-app/src/lib/geo.ts` (TS mirror)
- Cross-runtime contract: `technician-app/src/shared/contracts/verdict-vectors.json`
- Data: `backend/app/features/attendance/models.py`: `AttendanceGeofence` (`center_lat`, `center_lng`, `radius_m` default 150, `is_active`, `wifi_bssids` CSV, soft delete) and `AttendancePresenceEvent`
- API: `GET /api/attendance/geofence/active`, `GET/PUT /api/attendance/geofences`, `POST /api/attendance/presence` (`backend/app/features/attendance/router.py`)
- Web editor: `src/features/settings/components/GeofenceCard.jsx`

**How it works**
1. **Fence definition.** Each shop has one active circle: centre lat/lng and a radius in metres (live value about 80 m per `docs/HANDOFF.md`), plus an optional list of the site's Wi-Fi BSSIDs. The phone fetches the active fence, caches it in AsyncStorage (`attendance.geofence.cache.v1`) for offline launches, and registers it with `Location.startGeofencingAsync` with notify-on-enter and notify-on-exit. It re-registers on every app foreground, because Android drops geofences on reboot.
2. **Enter/exit detection.** A headless TaskManager task receives the OS event. `handleGeofenceEvent` does four things:
   - (a) It drops a repeat of the same kind within **3 minutes**, which debounces boundary jitter.
   - (b) It **confirms** the OS event against a fresh High-accuracy fix. A fix is judged only if its accuracy is ≤ **100 m**. Arrival is confirmed when the fix is within the radius. Departure requires the fix to be clearly outside, beyond `max(radius × 1.5, radius + 40 m)`: this hysteresis kills flapping.
   - (c) If the first fix contradicts the OS event, it does **one 20-second dwell re-check**, which keeps the task inside Android's roughly 30-second headless budget, and only then calls the event "contradicted".
   - (d) Contradicted crossings are still recorded as evidence (`confirmed=false`) but raise no notification. "Unknown" (no cache, no fix, or a coarse fix) trusts the OS event.
3. **Server verdict (R1).** Every judgement in the system uses one pure function. With `d` = haversine distance to the centre, `a` = reported accuracy and `r` = radius:
   - The verdict is `unknown` if `a` is missing, ≤ 0, not finite or > 100 m, or if the fix is a mock.
   - `inside` if `d + a <= r`.
   - `outside` if `d - a > r`.
   - Otherwise `unknown`, because the confidence circle straddles the edge.
   - Then one promotion: on a punch or a presence crossing only, a Wi-Fi BSSID match turns `unknown` into `inside`. It never overrides `outside`, never applies to mock fixes, and a miss never demotes.
   - The result is stored as a tri-state boolean `inside_geofence` (`None` = unknown) plus `distance_m` as evidence.
   - The inequalities are "normative exactly as written" for ports, and a JSON vector file pins them across runtimes.
4. **Dwell.** There is no time-in-zone dwell timer as such. Dwell is approximated by (i) the 20-second re-check, (ii) the 3-minute debounce, and (iii) on the server, on-duty pings classified into inside/outside runs (see §3).
5. **Accuracy handling.**
   - The 100 m ceiling, applied everywhere.
   - Android's `accuracy = 0` is treated as unknown, not perfect.
   - Confidence-circle geometry instead of point-in-circle.
   - BSSIDs are normalised: lower-cased, `-` read as `:`, and the redacted placeholder `02:00:00:00:00:00` becomes NULL.
6. **Battery handling.**
   - OS geofencing costs almost nothing.
   - Onboarding asks for the **battery-optimisation exemption** (`REQUEST_IGNORE_BATTERY_OPTIMIZATIONS`, falling back to the settings list), because Xiaomi/Oppo/Vivo-class phones kill foreground services. A warning hook re-offers it while on duty.
   - Sources: `technician-app/src/features/onboarding/battery.ts`, `features/attendance/useBatteryExemptionWarning.ts`.
   - Pings use `Accuracy.Balanced` every 5 minutes. Only confirmations and punches use High accuracy.

**Dependencies:** expo-location, expo-task-manager, expo-notifications, NetInfo, AsyncStorage, and Android `ACCESS_BACKGROUND_LOCATION`. No cloud geofencing API.

**Tests and maturity:**
- Phone: `geofence.test.ts` (295 lines), plus presence queue and sync tests.
- Backend: the verdict is exercised throughout `attendance/tests/test_service.py`, `test_derive.py` and `test_router.py` (272 backend attendance test functions in total).
- It has been live in production with real technicians since mid-2026.

**Known limits:**
- **One fence per shop** (`get_active_geofence`). There are no multiple named places.
- The geofence is **flag-only, never blocks**, by the owner's decision (`docs/HANDOFF.md:71`).
- The phone's `evaluateFix` still uses a raw point-in-radius test, not the R1 confidence-circle rule. `verdict.py` says phone prompt suppression moves to R1 "from P5a", and the TS side does not yet consume `verdict-vectors.json`.
- iOS is unsupported: BSSID and mock flags are Android-only.

**Port verdict for My Driver: PORTS WITH CHANGES. Effort M. Rust rewrite of the server rule (trivial). The mobile side depends on the client choice.**
- The R1 verdict, BSSID normalisation and the test vectors port almost as-is into a pure Rust crate.
- Changes needed:
  - **Many fences per employer**: home or garage (where the car is parked), office, school, frequent destinations.
  - A fence per **vehicle parking spot**.
  - Probably polygon support for large compounds.
  - Arrival at the employer's home is the attendance event, not a workshop.
- Mobile geofencing has to be rebuilt in whatever client stack My Driver picks:
  - Kotlin, or Rust core via UniFFI, uses Android `GeofencingClient`.
  - A Flutter or Tauri-mobile client also needs native glue.
  - Keep: the confirm-with-fresh-fix, hysteresis, dwell re-check and debounce constants.

---

## 3. Attendance and presence

**What it does.**
- The technician taps Clock In / Clock Out. Each punch captures a front-camera selfie, GPS, the mock flag and the Wi-Fi BSSID/SSID. It works offline.
- The manager sees a today-board, a monthly grid, per-tech day detail, a **variance report** (geofence crossings vs. punches) and a selfie-gap list.
- The manager can enter corrections, which are recorded as *new* events with a reason.
- Per-tech shifts can be edited.
- A weekly payroll CSV is written every Sunday.

**Source paths**
- Phone: `technician-app/src/features/attendance/ClockScreen.tsx`, `punch.ts`, `selfie.ts`, `queue.ts`, `sync.ts`, `dutyTruth.ts`, `todayCache.ts`, `useAttendance.ts`, `pingTracker.ts`, `pingQueue.ts`, `pingSync.ts`
- Backend: `backend/app/features/attendance/{models,service,derive,repository,router,schemas}.py`
- Web: `src/features/attendance/pages/{Attendance,AttendanceTechDetail,AttendanceVariance}.jsx`, `lib/cells.js`, `lib/sampler.js`
- About 31 endpoints under `/api/attendance/`: `punches`, `presence`, `pings`, `today`, `board`, `grid`, `techs/{id}/days`, `payroll`, `variance`, `selfie-gaps`, `payroll/exports`, `adjustments`, `shifts/{tech_id}`, `geofences`, `ledger*`, `advances*`

**Data model** (`attendance/models.py`)
- `attendance_event` is an **insert-only** punch. Fields:
  - `client_id`: unique, the offline dedup key.
  - `kind` (clock_in/clock_out) and `source` (mobile/kiosk/manual).
  - `server_time` (authoritative), `device_time`, `drift_seconds`, `effective_time`.
  - `lat`, `lng`, `accuracy_m`, `inside_geofence` (tri-state), `distance_m`, `is_mock_location`, `wifi_bssid`, `wifi_ssid`, `wifi_match`.
  - `selfie_path` and `selfie_status` (pending → uploaded is the only mutation).
- `attendance_presence_event`: geofence crossings (arrive/depart, `confirmed`).
- `attendance_ping`: on-duty samples, with `captured_at` vs `received_at`.
- `attendance_shift`: start/end local time, a 7-character Mon→Sun `working_days` bitmask, `grace_minutes` (default 10), timezone.
- `attendance_adjustment`: manager correction linking original → new event, with a reason.
- `payroll_export`: idempotent on (shop, window).

**Algorithms**
- **Day rollup** (`derive.classify_day`):
  - non-working day → `holiday`;
  - no clock-in → `absent`;
  - first clock-in judged outside the fence → `field` (a legitimate offsite punch);
  - worked < half the shift → `half`;
  - else `present`.
  - `late` is a separate flag: first in > start + grace.
  - `order_violation` flags a clock-out before any clock-in. Worked minutes clamp to 0.
- **On-duty pings → intervals** (`derive.duty_intervals`). The clocked window is partitioned into `inside`, `outside`, `no_data` (any gap > 2× cadence) and `unknown` (pings that could not be judged; never assumed inside).
  - An unjudged sample inherits the last known verdict only while it is ≤ 2× cadence old.
  - `duty_summary` gives the minutes per kind plus a coverage %. An away flag is raised at ≥ 30 outside-minutes on a non-field day.
- **Sampler liveness** (`derive.sampler_state`): `not_expected`, `expired` (past 14 h), `unknown_fence`, `pending` (< 2× cadence since clock-in), `ok` (newest ping within 3× cadence), `stale`, `silent`. The board never claims "ok" without positive evidence.
- **Variance report** (`AttendanceService` around line 1165). It lines up geofence arrive/depart crossings and pings against manual punches per tech per day, and gives arrival and departure deltas on `effective_time`.
- **Privacy bounds on tracking** (`pingTracker.ts`). Pings are sampled **only while clocked in**, enforced by four layers:
  1. clock-out awaits the stop;
  2. the task self-stops when the tech is off duty;
  3. logout or a 401 stops it;
  4. a **14-hour max-duration failsafe** (`config.attendance.maxDutyHours`).
  - A visible foreground-service notification shows while it runs.
  - There is no "locate now" feature. A forgotten clock-out is *never* auto-punched ("that would fabricate attendance evidence").

**Tests:** 272 backend test functions in `attendance/tests/` (including `test_derive.py` with 418 lines and `test_service.py` with 1,685 lines); phone `punch`, `queue`, `sync`, `dutyTruth`, `dutyRefusal`, `pingTracker`, `pingQueue`, `pingSync` and `todayCache` tests. Mature and in production.

**Known limits** (`docs/HANDOFF-2026-07-28-open-work.md` §backlog, around lines 392–394):
- Overnight shifts are accepted but cannot be represented in `classify_day`, because it buckets by calendar day; `start == end` gives 1,440 minutes.
- The payroll CSV for a window is frozen and cannot be regenerated.
- A timezone typo in web Settings used to return 500 for the whole module (item B4).
- Leave workflow: `leave` status exists but is set by managers only.
- The ping backdate ceiling has since been raised to 240 h (`backend/app/core/config.py:123`).

**Port verdict: PORTS WITH CHANGES. Effort M–L. Rust rewrite.**
- `classify_day`, `duty_intervals`, `duty_summary`, `sampler_state` and the effective-time window are pure functions. They port line for line into Rust with their test cases.
- Changes for drivers:
  - Drivers routinely work **split and overnight shifts** and are "on duty" while away from the home fence. The `field` status and the away flag must be redefined: being outside the home fence on a trip is expected, not suspicious.
  - Away time should be reconciled against **trips** rather than flagged.
  - Drop the selfie-by-default rule, or keep it as an employer-configurable option.
  - Add a duty state "waiting" (parked, engine off, at a destination).

---

## 4. Location and map tracking

### 4.1 On-duty pings
Covered in §3.
- Cadence: `ping_interval_minutes` from the fence (default 5).
- `Accuracy.Balanced`.
- Up to 1,000 pings queued offline (about 9 working days).
- Server-side `captured_at` trust window of 240 h back and 2 minutes forward. Pings outside the window are rejected, never re-bucketed.

### 4.2 Job-travel breadcrumbs → route → fuel (the closest thing to trip tracking)
**What it does.** When a technician drives to a customer, the phone records a breadcrumb trail between punches. The server turns it into a driven distance and a fuel line on the bill. The web job page draws the trail on a Leaflet/OSM map, with the outbound leg solid and the return leg dashed.

**Source paths**
- Phone: `technician-app/src/features/jobs/travelTracker.ts`, `travelState.ts`, `travelQueue.ts`, `travelSync.ts`, `TravelScreen.tsx`, `travelPrompt.ts`, `returnPrompt.ts`
- Backend: `backend/app/features/jobs/service.py` (`derive_route`, `_leg_ladder`, `path_sum_m`, `_trusted_samples`, `punch_verdict`, `route_fuel_paisa`, around lines 104–420); job location and travel-sample models in `jobs/models.py`; settings in `backend/app/core/config.py:137–154`
- Web: `src/features/jobs/components/TravelMapCard.jsx`

**How it works**
- **Punch kinds** (GPS punches on the job): `depart_workshop`, `arrive_customer`, `depart_customer`, `arrive_workshop`, plus `*_delivery` variants. Each punch is judged against a reference circle: the customer pin for customer-side kinds, the workshop fence for the rest. This is the "flag, never block" posture.
- **Sampler:**
  - Armed by the depart punch. Takes `Accuracy.High` fixes every **20 s / 50 m**.
  - Keeps an on-screen trail ring of up to 1,000 points.
  - Has a **4-hour `MAX_TRAVEL_MS` failsafe** and the same privacy layers as the pings.
  - Re-arms after an app kill.
  - The geofence exit plus an assigned visit nudges "start travel"; the geofence enter nudges the return punch.
- **Trust filter** (`_trusted_samples`): drops mock fixes and fixes with accuracy > **50 m** (`travel_sample_accuracy_ceiling_m`).
- **Path-sum** (`path_sum_m`):
  - Needs ≥ 5 trusted samples.
  - Sums the haversine segments, skipping segments < **10 m** (parked jitter) and segments implying > **35 m/s (about 126 km/h)** (a "GPS teleport").
  - A long time gap at a sane speed still counts in full.
- **Leg ladder** (`_leg_ladder`):
  - Uses the breadcrumb path-sum when it is ≥ the straight line.
  - Otherwise uses straight line × **1.35 circuity factor**.
  - The basis is labelled `breadcrumbs` or `estimate`.
- **Origin fallbacks:**
  - No depart punch → the fence centre (estimate only).
  - A depart punch farther than `max(2 × radius, 500 m)` from the fence → the fence centre.
  - The return leg mirrors this with the customer pin.
  - Samples are window-clipped to [depart − 120 s, arrive + 120 s].
- **Round trip:** outbound + measured return, else outbound × 2. Rounding happens once, on the summed distance.
- **Fuel:** `route_fuel_paisa = round(distance_km × rate_paisa_per_km)`. The rate is a per-shop setting (`fuel_rate_paisa_per_km`, seed Rs 20/km), **snapshotted** onto each bill revision along with the basis.
- **Clock trust:** device time is used only within 48 h back / 2 minutes forward. Punches outside it are re-bucketed to server time; samples outside it are rejected.

**Maps:**
- Web: Leaflet + OSM public tiles (no key).
- Phone: `react-native-maps` (Google provider on Android).
- The manager map thins long trails with `decimate_trail` (`backend/app/features/jobs/service.py` around line 449).
- Address search: platform geocoder. The pipeline normalises Karachi area aliases, tries up to 3 progressively relaxed queries, filters to the Karachi bounding box, de-duplicates within 100 m and keeps an LRU cache of recent picks (`create-job/addressSearch.ts`, 32 tests).

**Tests:** `travelTracker.test.ts` (16), `travelSync` (7), `travelState` (6), `travelQueue` (3), `travelPrompt` (7), `returnPrompt` (5), plus route and decimation cases in `backend/app/features/jobs/tests/test_service.py`.

**Known bugs** (`docs/lifecycle-audit-followups-2026-07.md`):
- §1 (High): an offline depart can be punched twice, because `travelTracker.ts:229` reconciles against the OS task while `TravelScreen.tsx:117` reads server counts. This corrupts the route.
- §7: `sendPunch` treats "landed" and "queued" the same.
- HANDOFF C-section: the arrival anchor takes the *first* `arrive_customer` punch.

**Port verdict: PORTS WITH CHANGES. Effort M. Rust rewrite.** This is the single most reusable money-relevant algorithm for My Driver.
- Generalise "job travel legs" into **trips**: start, stop and waypoints with a purpose.
- Keep: path-sum, the teleport filter, the jitter floor, the accuracy filter, the circuity fallback and the window clip.
- The sampler must run for the whole duty or trip, not 4 hours. A driver's day can be 12 hours of driving, so set the failsafe to the shift cap.
- Add an **odometer** cross-check and fuel-efficiency (km/L) logic. The EMS logic is a *running-cost per km* estimate, not fuel accounting.
- Replace the OSM public tile servers with self-hosted tiles or a paid provider for production volume.

---

## 5. SOP / workflow tracking and compliance

**What it does.** Each repair job follows a fixed procedure. Every step is an audited timeline event, and the job cannot be closed without the required evidence.

**Source paths**
- Backend: `backend/app/features/jobs/service.py` (`_TRANSITION_FROM` :1055, `_TRANSITION_SETTLED` :1072, `transition()` around :1560, `submit_completion` around :1808, `_write_bill` around :1706, `evidence_gaps` around :2773); `jobs/models.py` (`JobStatus` :86 with a DB CHECK at :104; job types carry-in / home-visit / pickup-delivery :93; `job_event` timeline, which doubles as a transactional outbox); `jobs/repository.py` (`try_transition`, `try_claim`)
- Phone: `technician-app/src/features/jobs/arrivalGate.ts`, `arrival-job/ArrivalJobWizard.tsx` (6 steps), `arrival-job/arrivalDraft.ts`, `arrival-job/wizardState.ts`, `closeJobWithVideo.ts`, `punchReport.ts`, `create-job/CreateJobWizard.tsx` (4 steps)

**How it works**
- **Guarded state machine.** The statuses are `open → waiting → ready → closed`, and only `closed` is terminal. Each action (ready, wait, close, abandon, reschedule, haul) lists its legal from-states in a table.
- A transition is applied by an **atomic conditional UPDATE** (no load-mutate-save).
- A replay is an idempotent success: it is deduped by `client_id`, or by the "already settled" table.
- A forbidden transition returns 409 with `detail` ending in `(current status: X)`.
- **Server-side compliance gates:**
  - wait and abandon need a reason;
  - close needs at least one `closing`-phase media row (a pending upload counts, so offline closes are not blocked);
  - close needs the completion form.
  - Completion auto-moves a non-home-visit job to `ready`.
  - The **bill freeze** applies once a bill is sent, negotiated or paid against: a resubmit is refused, and only a manager can override, with a reason.
- **Evidence-gap report.** It lists closed jobs older than 2 days whose closing media never finished uploading. Shown in red on the dashboard.
- **Client-side checks:**
  - The arrival gate soft-blocks "I HAVE ARRIVED" only when fix accuracy is ≤ 100 m **and** the distance from the customer pin is > 250 m. Offline replays pass ungated.
  - The capture step needs ≥ 2 "before" and ≥ 2 "condition" media.
  - The wizard state only moves forward (run → pending/failed/done), and the draft survives process death.
  - Diagnosis codes stay optional ("flag-never-block").
- **Configurability: none.** The SOP steps are **hard-coded**. `backend/app/features/tenancy/specs.py` only holds rates and policy values, and `backend/app/features/catalog` holds appliance taxonomies, not workflow steps.

**Tests:**
- Backend: `test_lifecycle.py` (23), `test_service.py` (99), `test_router.py` (44), `test_money_guards.py` (8), `test_evidence_gaps.py` (2), `test_schemas.py` (9).
- Phone: `arrivalGate` (9), `wizardState` (17), `arrivalDraft` (10), `completionPrefill` (21), `punchReport` (12).

**Known limits** (`docs/lifecycle-audit-followups-2026-07.md`):
- §6: `log_payment` accepts cash on a closed job.
- §5: notes, follow-ups, negotiate, assign, adjustments and media-create have no `client_id`. A replayed media-create leaves an orphan pending row that still satisfies the close gate.
- §8: the wizard's upload-state map loses entries.
- §9: the 250 m / 100 m constants are kept in sync with the server only by a comment.
- §10: a failed offline create cannot be reached in the UI.
- A fully offline close is deliberately unsupported.

**Port verdict: PORTS WITH CHANGES (pattern), NOT APPLICABLE (content). Effort M–L. Rust rewrite.**
- Port the *machinery*:
  - the transition table plus atomic conditional UPDATE;
  - idempotent replays;
  - reason-required actions;
  - evidence-gated completion;
  - the evidence-gap report;
  - the forward-only resumable wizard.
- Drop the appliance-repair content (job types, bill, materials, catalog).
- My Driver needs **configurable SOPs**: employer-defined checklists, because daily routines differ per household. Examples: morning vehicle check (tyres, oil, coolant, cleanliness photo), school run, office drop, wait, evening return, park and lock with an odometer photo.
- So it needs a checklist-template model plus per-day instances. EMS has none of that and hard-codes steps in code.

---

## 6. Anti-spoofing and tamper detection

EMS Workshop 1 follows the principle **"flag, never block; data with context, never an auto-accusation"**. Every signal is stored raw, and flags surface to the manager on the board, the grid and the payroll CSV, all computed in one place (`attendance/service.py` `DayFlags` / `_day_flags`).

| Signal | How it works | Source |
|---|---|---|
| Mock-location flag | Android `pos.mocked` captured on every punch, crossing, ping and breadcrumb. A mock fix makes the verdict `unknown` and is excluded from fuel path-sums. Shown as `flag_mock_gps`. | `technician-app/src/features/attendance/location.ts`, `backend/app/shared/verdict.py`, `jobs/service.py` `_trusted_samples` |
| Wi-Fi BSSID corroboration | The BSSID/SSID of the connected AP is captured and compared with the fence's configured BSSIDs. It can promote `unknown` to `inside` on punches and crossings only; it never demotes. The redacted placeholder is ignored. | `features/attendance/wifi.ts`, `shared/verdict.py` |
| Clock tampering | `server_time` is authoritative. `drift_seconds = server − device`, flagged at ≥ **120 s** (`flag_clock_drift`). `effective_time` trusts the device clock only inside [server − 24 h, server + 2 min] for punches; pings use 240 h and are *rejected* outside the window; job GPS uses 48 h. | `attendance/service.py` `_effective_time`, `_ping_in_window`; `jobs/service.py` `_gps_trust_window` |
| Confidence-circle geofence | A blurry fix (> 100 m) or one straddling the edge cannot claim "inside". | `shared/verdict.py` |
| Selfie | A front-camera selfie on each punch, uploaded later, is best-effort corroboration and never a gate. `flag_no_selfie` and a selfie-gaps report (14-day lookback) cover missing ones. | `features/attendance/selfie.ts`, `attendance/service.py` |
| Presence vs punch variance | OS geofence crossings are logged passively even without a punch. That defeats "I forgot but I was here", and also exposes punches made from outside. | `geofence.ts` header comment, `/api/attendance/variance` |
| Coverage honesty | Gaps become `no_data`, and unjudged pings become `unknown`, never `inside`. Sampler `silent`/`stale` states expose a disabled tracker. | `attendance/derive.py` |
| GPS teleport / jitter filter | Speed > 35 m/s and segments < 10 m are excluded from billed distance. | `jobs/service.py` `path_sum_m` |
| Origin sanity | A depart punch far from the fence is replaced by the fence centre, so a "both ends punched at the customer" trick cannot zero the fuel line. | `jobs/service.py` `derive_route` |
| Insert-only evidence | Punches are never edited. Corrections are new events plus `attendance_adjustment` with the manager's id and reason. | `attendance/models.py` |
| Hash-chained money log | `staff_ledger_chain`: one per-shop append-only chain over staff ledger, job payments and bill revisions. `row_hash = sha256(version ‖ payload ‖ prev_hash)`, genesis 64 zeros, pinned canonical JSON-array serialisation, a per-shop advisory lock. A daily verify recomputes and reconciles against the live tables (catching amount edits, deleted or smuggled rows and void-flips) and **emails the head hash** to an external address as an anchor. The honest limit is documented: tail truncation is detectable only against the anchor or backup. | `backend/app/features/attendance/chain.py`, `backend/app/chain_verify.py`, `CLAUDE.md` "Staff money" |
| Idempotency against replay/double-pay | `client_id` unique keys on every write; atomic conditional UPDATEs for job transitions. | `attendance/models.py`, `jobs/repository.py` |
| Auth hardening | PBKDF2 PIN hash, PIN policy, login throttle, `token_version` revocation, roles read from the live row and not from the token. | `identity/pin_policy.py`, `throttle.py`, `deps.py` |

**Not present:**
- No Play Integrity / SafetyNet attestation, root detection or device binding.
- No accelerometer or activity-recognition cross-checks.
- No receipt OCR, fuel-pump photo checks or odometer photos.
- No tamper detection on the phone's local queue: AsyncStorage is plain JSON.
- No signing of client payloads.

**Port verdict: PORTS AS-IS (concepts) / WITH CHANGES (fuel). Effort M. Rust rewrite.**
- The flags, trust windows, effective-time rule and hash chain port directly. `chain.py` is stdlib-only and maps cleanly onto Rust `sha2` + `serde_json`.
- My Driver must add **fuel-specific anti-fraud** (see §11).

---

## 7. Visual cognitive-load rules, design tokens, UI conventions

**Finding: there is no written "three things on a single page" rule in the repo.**
- I searched for "three things", "3 things", "one screen", "single page", "one primary action", "glanceable", "cognitive", "per screen", "rule of three", "big button" and "touch target". The search covered CLAUDE.md, README, `docs/`, `technician-app/README.md` and code comments.
- None of them turned up a stated UI rule.
- `docs/fixflow-erd-specification.md:3` cites a "July 2026 strategy review … §6 human factors" that is not in the repo. The rule may live there, or only in the owner's head.
- **The pattern is applied in the code, though:** the technician app's hub and its jobs hub are each exactly three big choices, and the clock screen is one big button. The closest written equivalents are below, quoted verbatim:

| # | Rule or convention (verbatim) | Source |
|---|---|---|
| 1 | "Built for a tech with little app exposure: big icons, short lines, a little Urdu alongside the English, one obvious button." | `technician-app/src/features/onboarding/OnboardingScreen.tsx:6-7` |
| 2 | "One big button, the current status, a 'pending sync' indicator, the recent punches…" | `technician-app/src/features/attendance/ClockScreen.tsx:2-3` |
| 3 | "The old bottom tabs became three cards (Jobs / Attendance / Profile)" | `technician-app/src/features/dashboard/DashboardScreen.tsx:2-3` |
| 4 | "The Jobs track's landing hub: three filtered task categories + the intake FAB." | `technician-app/src/features/jobs/JobCategoriesScreen.tsx:2` |
| 5 | "A short buzz confirms success without the tech needing to read the screen — important for low-literacy users." | `technician-app/src/features/attendance/useAttendance.ts:233-234` |
| 6 | "Bilingual (EN/Urdu) like the onboarding copy, for the low-literacy field population." | `technician-app/src/features/attendance/attendanceNotifications.ts:68` |
| 7 | "tap-chip labels (§6: icon + Urdu + English)" | `docs/fixflow-erd-specification.md:152` |
| 8 | "One primary fault + one primary action for v1" | `docs/fixflow-erd-specification.md:287` |
| 9 | Flag-never-block: no new validation may return 4xx on an action a technician takes in the field | `docs/BACKEND-REQUIREMENTS-2026-07.md:93-95` |
| 10 | "Gain-framed only — never loss-framed, never a warning, never a peer comparison. Carry template keys and parameters, not English sentences" | `docs/BACKEND-REQUIREMENTS-2026-07.md:482-484` |
| 11 | Advance screen: "Request" is the one action, the whole available amount in one tap; "never render a negative" | `docs/frontend-gaps-2026-07.md:246-250` |
| 12 | Banners have two tones only, `"amber" \| "red"`. Red is used only when something needs the technician's attention; amber reassures ("your work is saved on this phone"). One icon per banner. | `technician-app/src/lib/bannerText.ts:3-55` |
| 13 | "One engine-wide status" (ok / offline / server_unreachable / signed_out) instead of the same words for every failure | `technician-app/src/lib/engineStatus.ts:2-8` |
| 14 | Wizard steps never block: "codes stay optional-forever (flag-never-block)" | `technician-app/src/features/jobs/arrival-job/ArrivalJobStep3.tsx:4-6` |
| 15 | Language preference defaults to Urdu: `language_pref` default `'ur'` | `backend/app/features/identity/models.py:45` |
| 16 | "reuse the existing design system and patterns … rather than starting fresh" | `docs/SOLUTION-ARCHITECT-GUIDE.md:690-692` |

**Design tokens**
- Web, Tailwind v4 `@theme` (`src/index.css:3-21`):
  - Font: Plus Jakarta Sans.
  - "Status palette — the design language of the app": open #3b82f6, waiting #f59e0b, ready #10b981, closed #6b7280, danger #ef4444, each with a `-soft` tint.
  - Neutrals: surface #f8fafc, ink #1e293b, muted #64748b; page background #eef2f6.
- `src/shared/lib/statusConfig.js`: "status colors carry the visual meaning of the app". It also has `presenceConfig` (present, absent, field, leave, half).
- Primitives in `src/shared/ui/` (`StatusChip`, `StatCard`, `Avatar`, `Overlay`, `IntegrationBadge`).
- **The phone app has no theme file.** Inline `StyleSheet` values reuse the same slate and blue hexes.

**Touch-target sizes in practice** (not codified):
- Cards 48–72 px tall.
- Text inputs 56 px; keypad keys 50 px; price input 64 px at font size 24.
- Minimum height 44 px.
- Capture boxes 220–260 px.
- `hitSlop` of 8–20 on small buttons.

**Wizards:**
- Create-job: 4 steps (who → what, voice-first → where/how → estimate and consent).
- Arrival: 6 steps.
- Each step has one or two inputs or pickers.

**Known gaps:**
- No i18n framework. Urdu is hard-coded in a few places, and "The client renders Urdu" describes code that does not exist (`docs/HANDOFF-2026-07-28-open-work.md:463-464`).
- The job detail screen (`JobDetailScreen.tsx`, 1,161 lines) breaks the minimalism.

**Port verdict: PORTS AS-IS (as design rules). Effort S.**
- The code is not reusable (React Native StyleSheet and Tailwind).
- My Driver should **write the rule down** as a design principle:
  - at most three choices per hub screen and one primary action;
  - big icons;
  - bilingual or icon-first copy;
  - haptic confirmation;
  - two banner tones;
  - flag-never-block.
- It should also put tokens in one theme module from day one.
- **Tension to resolve:** EMS's own rule says "never a peer comparison" in notifications (#10), but My Driver explicitly wants *competition between drivers*. The product owner needs to decide how leaderboards are framed (gain-framed, opt-in, private rank vs public).

---

## 8. Offline behaviour and sync

**What it does.** Every technician write succeeds instantly offline and drains later. Nothing is silently lost: failed writes become a visible list with Retry or Discard.

**Source paths**
- Jobs outbox: `technician-app/src/lib/outbox.ts`, `outboxSync.ts`, `jobsReconcile.ts`
- Attendance queues: `features/attendance/{queue,sync,presenceQueue,presenceSync,pingQueue,pingSync}.ts`
- Travel queues: `features/jobs/{travelQueue,travelSync}.ts`
- Pending media: `features/media/pendingMedia.ts`
- Read caches: `lib/jobsCache.ts`, `features/attendance/todayCache.ts`
- Shared machinery: `lib/drainAll.ts` (fixed drain order: outbox → pending media → punches → presence → pings → travel), `lib/syncClassification.ts`, `lib/queueStore.ts` (a corrupt store is copied to `<key>.corrupt` before being read as empty), `lib/engineStatus.ts`, `lib/mutex.ts`

**How it works**
- Each queued item carries:
  - a client-generated UUID `client_id`, which is the server dedup key;
  - the technician id, so a shared phone never flushes one person's writes under another's session;
  - an attempt count and a status of `queued` or `failed`.
- **One classifier** (`classify(error, kind)`) maps each error to one of: `landed`, `pause_auth` (401: stop and keep everything), `park` (the server definitively refused: visible failed list), `count_and_retry` (5xx/429, parked after max attempts), `free_retry` (offline, timeout, or a non-app response), or `drop` (pings and breadcrumbs only).
- **Origin-aware:** a status code is trusted only if the response carries the `X-FixFlow-Api: 1` header. That fixed a real outage in which an edge 404 parked every write on the fleet.
- Money writes are idempotent server-side.
- Job reads resume from server truth.
- Tests: about 435 phone `it/test` cases overall, with the queue and sync modules each having a test file.

**Port verdict: PORTS WITH CHANGES. Effort M. Rewrite** (TypeScript → whatever the client is).
- The design (local-first queue, per-kind policy table, origin marker, never-delete except telemetry, per-user tagging, corrupt-store guard) is directly reusable.
- In a Rust stack this would naturally become a SQLite-backed queue (`rusqlite`/`sqlx`) in a shared core crate.

---

## 9. Roles, permissions and multi-tenancy

- **Roles:** `tech` and `manager` only, as a DB CHECK on `technician.role` (`backend/app/features/identity/models.py`).
  - `CurrentPrincipal` means any authenticated user; `CurrentManager` gives 403 to technicians (`identity/deps.py`).
  - A technician may only punch as themselves; a manager can record for anyone.
  - The web console refuses non-manager logins.
  - The ops console has its own password and session.
- **Tenancy:** `shop` is the tenant root (`backend/app/features/tenancy/models.py`) with timezone, currency and WhatsApp number. Every table has `shop_id`, but **the code runs single-tenant** with `DEFAULT_SHOP_ID = "default"` (`backend/app/shared/tenancy.py`). `docs/PRODUCT-READINESS-REVIEW.md` lists tenant isolation (repository scoping vs RLS) as an open ADR.
- **Per-tenant settings:** `shop_setting` is an **append-only, versioned key/value registry** with a typed code registry in `tenancy/specs.py`. Keys include the labour rate, the fuel rate per km, the advance policy (enabled, cap fraction, absolute cap, cooldown, auto-approve threshold), PII minimisation and the negotiate discount cap. Managers edit it via `GET/PUT /api/shop/settings`, and money rates are snapshotted onto documents.

**Port verdict: PORTS WITH CHANGES. Effort M. Rust rewrite.**
- My Driver's tenant is a **household or employer**, possibly with several members (spouse, family) who can view, and one or more drivers, possibly shared across households.
- It needs roles such as `owner`, `family_member` (view or approve), `driver`, and possibly `fleet_admin` for a platform operator, plus **real tenant isolation from day one**. EMS never built that.
- The append-only `shop_setting` registry pattern ports well, as employer-policy settings.

---

## 10. Notifications, reports, scoring and ranking

**Push notifications**
- `backend/app/features/notifications/service.py` calls FCM HTTP v1 directly. Only `notify_assignment` exists, and it is best-effort: failures are swallowed.
- Tables: `device`, `device_token`.
- The phone registers its native FCM token (`technician-app/src/lib/push.ts`).
- Tests: 11.

**Local notifications** (no server needed)
- Geofence-triggered clock-in/out prompts: `technician-app/src/features/attendance/attendanceNotifications.ts`, bilingual, high-importance channel.
- "Start travel" and "back at workshop?" prompts: `features/jobs/travelPrompt.ts` and `returnPrompt.ts`, debounced 1 h and 10 min.
- Tapping a notification deep-links to the right screen (`useAttendanceBackground.ts`).

**Customer messaging**
- WhatsApp only (`backend/app/features/customer_messaging/service.py`): wa.me click-to-chat logging, plus an optional Meta Cloud API template sender with HMAC-verified webhooks. At most once per (job, kind).
- The owner has cut WhatsApp (`docs/HANDOFF.md:45`), and the dispatcher is off by default. Known hazard (HANDOFF B1): enabling it with an unseeded cursor replays history as live messages.
- Not relevant to My Driver.

**Reports and exports**
- Weekly payroll CSV, Sunday 23:00, written to R2. One row per tech per day with evidence flags. Idempotent per window. (`attendance/service.py` `payroll_csv`, `run_weekly_export` around :1651)
- Attendance board, monthly grid, per-tech days, variance report, selfie gaps (web `src/features/attendance/pages/*`).
- Evidence gaps.
- Ops health and in-process API metrics (`backend/app/features/ops`, `src/features/ops`).
- Telemetry `app_event` ingest (`backend/app/features/telemetry`, no tests).

**Scheduler**
- In-process APScheduler (`backend/app/core/scheduler.py`, wired in `backend/app/main.py`): weekly payroll, nightly DB backup, media sweeps, 5-minute metric rollup, daily ledger-chain verify, and the optional WhatsApp dispatch.
- Single replica only.

**Scoring and ranking**
- `tech_metrics` (`jobs/service.py:2804`, `GET /api/jobs/reports/tech-metrics`, 11 tests): per technician over a window, revenue, payment count, completions by type, refail count and rate, fuel stats by basis, and category mix.
- It is explicitly "Per-principal window stats a HUMAN decides pay from — never a formula".
- **No leaderboard, bonus, commission, points or ranking exists.** The bonus spec (3.7) is blocked because its refail signal is dead (`docs/HANDOFF-2026-07-28-open-work.md` around :450).

**Staff money: the closest thing to incentives**
- `staff_ledger` is append-only, with kinds earning / advance / settlement / adjustment_credit (bonus) / adjustment_debit. Sign comes from the kind only, amounts are integer minor units, and corrections are a void plus a re-log.
- Earned-wage **advances**: available = min(balance, accrued × bps, absolute cap). They have a cooldown and an auto-approve threshold, ship OFF, and disburse through a `PaymentRail` protocol (default manual cash, `backend/app/core/payment_rail.py`).
- Everything is covered by the hash chain (§6).
- Tests: advances 29, ledger 21, money chain 37, ledger chain 15, payroll export 7.
- Known limit: the "% of accrued" cap uses lifetime gross earnings, so it stops binding within months.

**Port verdict:**
- **Push and local prompts: PORTS WITH CHANGES, effort S–M, rewrite.** Keep geofence-triggered local prompts, which need no cloud. FCM stays the only cloud push on Android (UnifiedPush or ntfy are self-host alternatives).
- **Reports: PORTS WITH CHANGES, effort M, rewrite.** The payroll CSV with evidence flags and the variance report map directly onto driver salary.
- **Staff ledger, advances and hash chain: PORTS AS-IS, effort M, Rust rewrite.** This is the ideal ledger for employer-funded incentives: a bonus is an `adjustment_credit` and a fuel advance is an `advance`.
- **Scoring: NOT APPLICABLE / must be built.** Only a raw metrics panel exists.
- **WhatsApp: NOT APPLICABLE.**

### Other subsystems (brief)
- **Media evidence pipeline** (`backend/app/features/media`, `technician-app/src/features/media`, `backend/app/core/storage.py`):
  - Signed R2 PUT, bound to content type and length, followed by a HEAD-verified `/complete`. 64 MB ceiling.
  - On-device 720p / 2.5 Mbps compression.
  - Phases include before/after/closing/condition. A manager can always delete; a tech can delete only their own media while the job is open.
  - A stale-pending sweep runs with a canary guard.
  - Tests: service 45, router 19.
  - **Port: WITH CHANGES, effort S–M, rewrite.** Useful for fuel-receipt, odometer and vehicle-condition photos. Any S3 API store works, including self-hosted MinIO or Garage.
- **Identity** (`backend/app/features/identity`): name + PIN, PBKDF2, PIN policy, throttle, token-version revocation. 91 tests.
  - **Port: WITH CHANGES, effort S, Rust rewrite** (`argon2`/`pbkdf2` + `jsonwebtoken` crates).

---

## 11. What My Driver needs that EMS Workshop 1 does not have

| Need | Status in EMS | Notes for My Driver |
|---|---|---|
| **Fuel accounting**: litres bought, price per litre, receipts, tank level | Absent. EMS has only a *running cost per km* estimate (`fuel_rate_paisa_per_km`). | Fuel purchase log with receipt photo, pump/station geofence check at time of purchase, amount vs. expected consumption, employer-funded fuel card or cash advance through the ledger |
| **Odometer verification** | Absent | Odometer photo at start/end of day and at each fill-up (OCR optional, done locally), and GPS-distance vs odometer-delta reconciliation with a tolerance flag |
| **Fuel-efficiency model per vehicle** (km/L, expected litres for distance) | Absent | Vehicle profile, a rolling km/L baseline, and anomaly flags. This is the core of fuel anti-fraud. |
| **Trip logging** as a first-class entity (start, stop, purpose, passengers, waypoints, waiting time) | Partial. Job travel legs exist only around a repair visit, with a 4-hour cap. | Generalise breadcrumbs into trips for the whole duty. Add stop detection (dwell clustering) and an idle/waiting classification. |
| **Vehicle entity**: multiple cars, assignment, maintenance and service reminders, documents (registration, insurance) | Absent | Vehicle table and per-vehicle fences (parking spot) |
| **Multiple geofences / named places per employer** | Only one fence per shop | Home, office, school, regular destinations; polygon option |
| **Real multi-tenancy** (household = tenant, drivers possibly shared across households) | Columns only; single tenant in code | Repository-level scoping or RLS from day one |
| **Household roles** (owner, family viewer, driver, platform admin) | Only `tech` / `manager` | Approval flows (e.g. a spouse approves a fuel advance) |
| **Configurable SOP / checklist templates** | Hard-coded workflow | Template + daily instance model, with photo/odometer/checkbox steps |
| **Incentives engine** (rules → earned bonus) | Absent. The ledger can hold bonuses, but nothing computes them. | Employer-funded rules (on-time %, zero fuel anomalies, safe-driving score, checklist completion) that post `adjustment_credit` rows |
| **Leaderboards / competition between drivers** | Absent. The EMS doc explicitly forbids peer comparison in notifications. | Cross-household league (opt-in, anonymised), streaks, badges. Needs a privacy design. |
| **Driving-behaviour scoring** (speeding, harsh braking/acceleration, phone use) | Absent. Only a teleport filter at 35 m/s. | Speed from GPS, accelerometer events, and speed-limit data if available offline |
| **Device-integrity anti-spoofing** (Play Integrity, root/emulator detection, signed payloads, sensor-fusion plausibility) | Absent. EMS relies on the mock flag, Wi-Fi, clock drift and geometry only. | Needed because a driver has strong motive to spoof location for fuel claims |
| **Route vs expected-route comparison / detour detection** | Absent | Offline routing (e.g. self-hosted OSRM/Valhalla) or simple straight-line × circuity bands |
| **Offline maps / self-hosted tiles** | Uses OSM public tiles (web) and the Google SDK (phone) | Self-host vector tiles (e.g. PMTiles) to meet the low-cloud goal |
| **iOS support** | Android-only | Decide early. The BSSID and mock flags do not exist on iOS. |
| **Overnight and split shifts, on-call duty** | Unrepresentable in `classify_day` | Duty sessions not bucketed by calendar day |
| **Driver-facing earnings view** (balance, upcoming bonus, rank) | Partial (`/ledger/me`, `/advances/me` APIs; advance screen spec) | Primary motivator screen; three-things rule applies |
| **Expense claims beyond fuel** (tolls, parking, car wash) | Absent | Same ledger and receipt pipeline |
| **i18n framework** | Absent (hard-coded Urdu bits) | Template keys from the server, rendered on the client |

---

## 12. Portability summary

| Feature | Verdict | Effort | EMS code language → My Driver |
|---|---|---|---|
| Geofence verdict rule R1 + BSSID + test vectors | Ports as-is (logic) | S | Python → Rust rewrite (pure function) |
| OS geofence monitoring (confirm, hysteresis, dwell re-check, debounce) | Ports with changes (multi-fence, polygons) | M | TS/Expo → native client rewrite |
| Attendance punches, day rollup, shifts, adjustments | Ports with changes (split/overnight shifts, trips excuse "away") | M–L | Python/TS → Rust rewrite |
| On-duty pings → intervals, coverage, sampler liveness | Ports as-is (logic) | S–M | Python → Rust rewrite |
| Privacy bounds (sample only on duty, max-duration failsafe, no locate-now) | Ports as-is (policy) | S | Rewrite |
| Travel breadcrumbs → path-sum → fuel estimate | Ports with changes (trips for the whole duty, add odometer and km/L) | M | Python/TS → Rust rewrite |
| Anti-spoof flags, clock trust windows, effective time | Ports as-is | S–M | Python → Rust rewrite |
| Hash-chained money ledger + external anchor | Ports as-is | M | Python stdlib → Rust (`sha2`, `serde_json`) |
| Staff ledger + advances + payment-rail seam | Ports as-is (reuse for incentives and fuel advances) | M | Python → Rust rewrite |
| Offline queues + single error classifier + origin marker | Ports with changes (SQLite-backed) | M | TS → Rust core / client rewrite |
| Job lifecycle state machine + evidence gates | Ports with changes (configurable checklists) | M–L | Python → Rust rewrite |
| Media signed-upload pipeline | Ports with changes (receipts, odometer photos; self-hosted S3) | S–M | Python → Rust rewrite (`aws-sdk-s3`/`rust-s3`) |
| Identity (PIN + JWT, throttle, revocation) | Ports with changes (household roles) | S | Python → Rust rewrite |
| Tenancy + append-only settings registry | Ports with changes (real isolation) | M | Python → Rust rewrite |
| Payroll CSV + variance report | Ports with changes | S–M | Python → Rust rewrite |
| Low-cognitive-load UI rules | Ports as-is (as written principles; the rule must be written down first) | S | Design rules only |
| Push (FCM) + local geofence prompts | Ports with changes | S–M | Rewrite |
| Tech metrics panel | Ports with changes (base for scoring) | S | Rewrite |
| WhatsApp customer messaging, appliance catalog, customers, bill/negotiate | Not applicable | — | — |
| Ops console | Optional; concept only | S | — |

**Overall:**
- None of the code is Rust, so everything is a rewrite.
- The best assets are the **written rules and their test cases**: pure functions with numeric thresholds and documented reasons, and a JSON contract file for the geofence verdict. They port faster than a typical rewrite.
- Building a Rust test suite from `attendance/tests/test_derive.py`, `shared/verdict.py` and the route and path-sum tests in `jobs/tests/test_service.py` is the cheapest way to carry the behaviour over.

---

# Part B — completeness pass (2026-12-05)

This part adds everything in the exhaustive index (see "Completeness" at the top) that §1–§12 did not already describe.

**How to read the entries:**
- Each row gives what the item does and how it works, its source, its dependencies and maturity, and its verdict for My Driver.
- Paths are relative to `EMS_workshop1\.claude\worktrees\coord-main`. Abbreviations:
  - `BR` = `docs/BACKEND-REQUIREMENTS-2026-07.md`
  - `HOW` = `docs/HANDOFF-2026-07-28-open-work.md`
  - `GAP` = `docs/requirements-2026-07-gap-analysis.md`
  - `ERD` = `docs/fixflow-erd-specification.md`
  - `FG` = `docs/frontend-gaps-2026-07.md`
  - `LAF` = `docs/lifecycle-audit-followups-2026-07.md`
  - `PRR` = `docs/PRODUCT-READINESS-REVIEW.md`
- **Every port is a rewrite**, because no EMS code is Rust. The verdict column therefore gives only: AS-IS / CHANGES / N/A, then effort S/M/L.
- "Maturity" uses the EMS test counts (`def test_` / `it(`).

## B1. Incentives, pay and motivation (from the product specs)

EMS's written spec is the best material in the repo for designing driver incentives. It is also deliberately **anti-leaderboard, anti-penalty and anti-formula**, and My Driver must consciously override or reshape those rules (see B1.10).

| # | Item | What it does / how it works | Source | Deps / maturity | My Driver verdict |
|---|---|---|---|---|---|
| B1.1 | **Clean-job threshold bonus spec (3.7)** | The bonus counts *clean* jobs (no re-fail), not raw jobs, because "a raw threshold … is trivially gamed — cherry-pick easy work, rush near the line, split one repair into two visits". Rules: <ul><li>A re-fail is a flag, never a debit. A manager can dismiss it with a reason, which restores the count.</li><li>Progress is derived, not stored.</li><li>The window is rolling and resets on award, not monthly, because a calendar window creates cliffs.</li><li>Progress is visible from day one ("otherwise a lottery").</li><li>A pure module with an injected clock emits a *proposal*. Manager approval writes the money.</li></ul> | BR:443-474 | Spec only; not built | **CHANGES, M.** The template for a driver "clean-day / clean-trip" bonus: days with no fuel anomaly, SOP complete and on time. The derived counter, rolling window, visible progress and approval step all port. |
| B1.2 | **Lesson: the bonus signal was empty** | The re-fail auto-link joins on `appliance_unit_id`, which no intake path writes, so "clean" meant "no data". The rules that follow: <ul><li>Fix the signal first, gated by an integration test that creates data only through the public API.</li><li>Store an **award row**, so two approval taps cannot double-pay and voiding a bonus does not re-arm the counter.</li><li>Derive progress; store awards.</li></ul> | HOW:452-462; `jobs/service.py:638-700` (dead scan) | — | **AS-IS (rule), S.** Never pay on a metric whose data source has not been proven populated. |
| B1.3 | **Daily self-state feedback (3.6)** | The worker sees what they did, earned and are owed, with no need to ask. A daily rollup shrinks the work→money link from a month to about 12 h "**without paying anyone faster**". Rules: <ul><li>Gross accrued and net balance are shown separately, because an advance would otherwise make the balance fall after a good day.</li><li>Daily figures are stored, not recomputed.</li><li>The day boundary follows the shift in local time.</li><li>Silence on zero-activity days.</li><li>Push only on an increase.</li><li>Implement the trigger on the **gross** delta, not net (phase0-audit:128-134).</li></ul> | BR:408-440; `docs/requirements-2026-07-phase0-audit.md:128-134` | Spec only | **AS-IS, M.** The cheapest motivational lever for drivers. Make it the driver home screen. |
| B1.4 | **Daily-wage (dehari) auto-accrual design** | Each attended day posts one `earning` ledger row, which is idempotent, voidable and chained. Rules: <ul><li>The rate comes from a per-worker, manager-set, effective-dated table, and the loop is driven from that table (otherwise the manager pays themselves).</li><li>Rescan D-1..D-7 nightly around 04:00 with `uuid5(shop, worker, day)` as the `client_id`, because late-synced punches land on the wrong day.</li><li>One DB session per worker, because a dedup rollback is session-wide.</li></ul> | HOW:433-451 | Planned | **AS-IS, M.** Drivers are on daily or monthly wages. The late-sync rescan and the deterministic id are the key ideas. |
| B1.5 | **Notification framing rules (3.8)** | "Gain-framed only — never loss-framed, never a warning, never a peer comparison." Rules: <ul><li>Send template keys plus parameters, not English sentences.</li><li>Best-effort: a failed push never fails the transaction.</li><li>Send **after commit, from the router**, never inside a service holding an advisory lock (otherwise a 10 s HTTP call runs under a DB lock).</li><li>FCM data values must be strings, and a parameter named `tag` collapses two pushes into one.</li></ul> | BR:478-485; HOW:463-469 | Partial: only the "job assigned" push exists | **AS-IS, S.** |
| B1.6 | **Earned-wage advance UX (3.4)** | "The fastest and most dignified route to money already earned." Behaviour: <ul><li>One tap requests the full available amount.</li><li>Online only.</li><li>Statuses pending/disbursed/failed/rejected, with a reject reason ("never a black hole").</li><li>"Never render a negative."</li></ul> Audit defects: <ul><li>`actor="auto"` written into an FK column made auto-approve dead on arrival.</li><li>A voided advance still blocked the cooldown.</li><li>`reject` accepted a `failed` request.</li><li>The %-of-accrued cap used lifetime gross; window it to the pay period.</li></ul> | BR:356-386; FG:176-191, 239-257; HOW:471-492; `attendance/service.py:1815-2136` | Implemented, off by default; `test_advances` 29 | **CHANGES, M.** Becomes a **fuel advance / salary advance** with optional spouse or owner approval. Seed a system-actor row and use pay-period caps. |
| B1.7 | **The worker can read their own ledger** | "A record kept for him, not about him." Behaviour: <ul><li>A token-scoped `/ledger/me` (no id parameter).</li><li>Voided rows are shown struck through with the reason.</li><li>Read-only and cached offline.</li><li>Amounts are rendered from a server-sent `signed_minor`; the client never re-derives the sign.</li><li>The balance is labelled in plain words ("shop owes technician").</li></ul> | BR:336-352; FG:44-47, 197-211, 269-270 | Implemented (API); phone screen not built | **AS-IS, S.** The driver sees every bonus, advance and deduction-free correction. |
| B1.8 | **Publish the pay rules; calibrate targets** | Active bonus and advance parameters are readable *before* the period starts, because fairness comes from predictability and the ability to contest a figure. Bonus thresholds should be reachable in about 3–5 weeks ("too long and it is invisible"), sanity-checked against real data. | BR:642-649, 670-686 | Planned | **AS-IS, S.** |
| B1.9 | **A human decides pay; raw metrics only** | The metrics API returns raw inputs, not a score, rank, percentile or recommended pay (a schema test was planned to forbid those field names). Rules: <ul><li>Revenue is attributed by the immutable `recorded_by`, not the mutable assignee.</li><li>Manager rows are labelled and not ranked.</li><li>Rates show a dash at zero and carry a "cohort still maturing" badge.</li><li>Fuel "manual" is not suspicious on its own.</li></ul> | BR:242-246, 489-507; FG:54-118 (W3); `jobs/service.py:2804` | Live v1 (`tech_metrics`, 11 tests); W3 panel not built | **CHANGES, M.** Keep immutable attribution and maturity badges. My Driver *does* want computed incentives, so put the formula in employer-visible, published rules (B1.8), not hidden scoring. |
| B1.10 | **No leaderboards, no peer comparison (EMS decision)** | "Public relative standing reads as humiliation in this workplace." Gamified points and badges were rejected as the core motivator, because of documented backlash. Recognition is private, and no route returns one worker's data to another. | BR:250-252, 264-269 | Rejected in EMS | **CONFLICT with the My Driver goal.** If competition ships, make it opt-in and gain-framed. Show a private rank or an anonymised cross-household league with k-anonymity (B3.11), and never use loss framing. Treat the EMS reasoning as the risk list. |
| B1.11 | **Additive only: no penalty kind** | No penalties, clawbacks or auto-deductions, because wage deductions are legally constrained in Sindh and loss framing breeds gaming. A `penalty` ledger kind cannot exist without a migration (a DB CHECK). | BR:247-249, 266-267, 508-521; `attendance/models.py` `LedgerKind` | Implemented | **AS-IS, S.** Fines for fuel or speeding carry the same legal and gaming risk. Check Pakistani labour law before adding any deduction. |
| B1.12 | **Work *for* the worker, not only *on* them** | "The app must work *for* the technician, not only on him … the difference between a tool people use and one they route around." Every surveillance feature (selfie, GPS, video) must be balanced by a benefit (ledger, advances, daily feedback). Corollary: no added burden, meaning no new mandatory field and no extra tap to earn a reward. | BR:236-240, 254-257 | Principle | **AS-IS, S.** This is the core adoption principle for a driver-monitoring product. |
| B1.13 | **Lock write paths before a metric drives pay** | `void_payment` was open to any technician. That was harmless while revenue was only a record, but it becomes a gaming vector once revenue affects pay. Now manager-gated, plus `CHECK amount > 0` (shipped NOT VALID, then VALIDATE). | GAP:218-226 | Implemented | **AS-IS, S.** Before fuel or trip data feeds a bonus, lock who can edit it. |
| B1.14 | **Guardrails as tests (3.10)** | Product ethics are enforced by tests: no route returns another worker's data, no ranking route exists, no penalty kind, the geofence never blocks, and nothing blocks the worker on a metric. Rationale: "a future agent will helpfully add a leaderboard". | BR:510-520 | Partial | **CHANGES, S.** Encode My Driver's own red lines (e.g. no tracking off duty) as route and schema sweep tests. |
| B1.15 | **Weekly disbursement; money-free payroll CSV** | The scheduler only *executes* what a manager approved; with nothing approved it does nothing and logs. Idempotent on the week key. The weekly CSV carries attendance and flags but **no balance column**: a balance is point-in-time, so the same idempotent key would yield different bytes. | BR:633-640; GAP:184-190 | Partial / implemented | **AS-IS, S.** |
| B1.16 | **No driving-behaviour scoring in v1** | Harsh-braking and speed scoring needs continuous accelerometer sampling, a new privacy-sensitive channel that conflicts with the time-bounded tracking caps. v1 was zero new collection plus manual incentive entries in the ledger. | GAP:198-212 | Rejected for EMS | **CHANGES.** My Driver wants this. Keep the phasing: manual incentives first, then behaviour scoring within duty-bounded sampling and with explicit consent (B3.5). |
| B1.17 | Rejected: blockchain payroll | Rejected because of the oracle problem, PKR being the only legal tender, key management, and irreversibility vs void-and-re-log. The hash chain covers tamper-evidence. | BR:271 | — | **N/A** (the decision stands). |

## B2. Money integrity and correction patterns

| # | Item | What it does / how it works | Source | Deps / maturity | Verdict |
|---|---|---|---|---|---|
| B2.1 | **Bill revisions with a single writer** | Only `_write_bill` writes bill columns. It compares the new state with the latest revision and writes nothing if unchanged; otherwise it writes rev+1 to `job_bill_revision` (materials, labour, fuel, basis, rate, actor, note) and appends a chain entry. Lock order: job row first, then the chain advisory lock. | `jobs/service.py:1706-1783`; `tests/test_bill_single_writer.py` | `test_money_guards` 8, `test_bill_revision_integration` | **AS-IS, M.** Every fuel claim or expense figure gets one writer plus revisions. |
| B2.2 | **Freeze after send; manager override with a reason** | Once a bill is sent, negotiated or paid against, a worker's change is refused; a manager correction needs a reason of 256 characters or fewer and writes an `override` revision. `_is_identical_completion` separates an idempotent replay from a real edit. | `jobs/service.py:1855-1909` | `test_money_guards` | **AS-IS, S.** An approved fuel claim is frozen, and an employer correction requires a reason. |
| B2.3 | **Flag the discount; cap it; escalate** | Below-original amounts are allowed but flagged (`below_original`, `discount_paisa`, `reason_missing`). A per-tenant discount cap sends larger ones to a manager. The cap is measured against the max of the current and first original, so the original cannot be lowered first to dodge it. | `jobs/service.py:2101-2218`; `jobs/repository.py:359` | `test_service`, `test_money_guards` | **CHANGES, S.** Maps to driver-claimed amounts above an expected value (litres vs km/L): flag beyond the tolerance, escalate beyond the cap. |
| B2.4 | **Idempotent payments with receipt, void and replay** | Behaviour: <ul><li>Idempotent on `client_id`, with an IntegrityError race recovery.</li><li>Returns a receipt with `replayed:true` on a repeat. A reused key with a different amount is a 409.</li><li>A claimed `captured_at` is trusted only inside [−240 h, +120 s].</li><li>On a closed job only a manager may pay or void, with a reason.</li><li>A void is idempotent (the first reason is kept), stamps `voided_by` and `voided_at` from the DB clock, and appends a chain entry.</li></ul> | `jobs/service.py:2269-2525`; `jobs/repository.py` `try_void_payment` | `test_payment_integrity_integration`, `test_money_close_race_integration` | **AS-IS, M.** For fuel top-ups, cash given to the driver, and bonus payouts. |
| B2.5 | **Web idempotency-key lifecycle** | The key is bound to (job, amount, method), reused on retry, and retired on a 2xx or a definitive 4xx. Unconfirmed attempts persist in localStorage and are surfaced with Discard/Refresh. Lesson: a key minted per HTTP attempt double-charged on retry, while a naive `useState` key swallowed a legitimate second payment. Hold the key in modal state and rotate it on success. | `src/features/jobs/data/paymentAttempts.js` (339 lines); HOW:257-267 | test 494 lines | **AS-IS, S.** Any employer-side "record cash given" form needs the same lifecycle. |
| B2.6 | **Reason-required corrections on closed records; "held" reasons** | On a closed job a manager must give a reason to pay, void or correct. If the payment lands but the reason-note write fails, the reason is "held" and can be saved or dropped later, so it is never silently lost. | `src/app/providers/AppContext.jsx` (logPayment, saveHeldReason …); `JobDetail.jsx` | `billReason`, `heldReason`, `closedPaymentReason` tests | **CHANGES, S.** The workaround nature is noted in the code ("DRAIN WINDOW ONLY"). Port the rule, not the note-as-reason hack. |
| B2.7 | **Pending overlay against offline double charge** | Because each tap mints a new `client_id`, idempotency cannot stop a doubting second tap; only the UI can. Queued items are shown with a "syncing" badge, counted in the balance, and an identical pending entry triggers a warning. | `docs/archive/REMEDIATION-PLAN.md:143-148`; `technician-app/src/lib/useJobOutbox.ts`; `JobDetailScreen.tsx` | Implemented | **AS-IS, S.** For fuel entries logged offline. |
| B2.8 | **PaymentRail protocol** | `disburse(idempotency_key)` → success, or `DisbursementError` leaving the request `failed` and retryable with **no** money row. Default `ManualCashRail`; a mobile-money seam is planned. | `backend/app/core/payment_rail.py` | via `test_advances` | **AS-IS, S.** A seam for JazzCash/Easypaisa/bank transfer of incentives. Note the platform's money-handling rules. |
| B2.9 | **Settings registry details** | Append-only `shop_setting` rows; the effective value is the highest `seq` per key. Values are canonical text, ratios are basis points, there are no floats, unknown keys are refused and writes are idempotent. Policy values ship **OFF** ("never let a placeholder become de facto policy"), and the UI renders `is_default` as "not set yet". Web edit pattern: confirm **both** the old and the new figure before sending, then show the server value afterwards. | `tenancy/specs.py`, `tenancy/service.py`; `src/features/settings/components/LabourRateCard.jsx`; BR:300-315 | tenancy 14 + 11 integration; `LabourRateCard` test | **AS-IS, S–M.** Employer policy: fuel price, km/L baseline, tolerances, bonus amounts, advance caps. |

## B3. Data-model patterns

| # | Item | What it does / how it works | Source | Maturity | Verdict |
|---|---|---|---|---|---|
| B3.1 | **Raw + resolved** | A `*_raw` column sits beside the resolved FK, so normalisation never destroys input and resolution can be re-run. Alias tables make a manager-approved misspelling resolve forever. | ERD:23 | Implemented | **AS-IS, S.** Place names, fuel-station names, SOP labels. |
| B3.2 | **Snapshot + FK** | The intake snapshot is kept beside the FK. Rates (labour, fuel per km) are snapshotted on the document, so config edits never reprice history. | ERD:24 | Implemented | **AS-IS, S.** Snapshot fuel price, per-km rate and km/L baseline onto each trip or fill. |
| B3.3 | **Minor-unit money** | BigInteger `*_minor` columns; the unit is defined by the tenant currency. | ERD:19 | Implemented | **AS-IS, S.** |
| B3.4 | **Fact date vs audit time; voided filter in one place** | `occurred_on` (the event's local date) is separate from `created_at`. Voided rows are filtered only in `ledger_balances`. The hash covers creation-immutable fields only, because a void mutates a flag. | ERD:27; GAP:159-170 | Implemented | **AS-IS, S.** |
| B3.5 | **Consent event log** | An append-only `customer_consent_event` (given/withdrawn × scope × channel × recorded_by). Current-state columns answer "may we?"; the log answers "prove it". Known bug: an out-of-order replay of an old `given` re-grants consent. | ERD:111-121; `customers/models.py:159`; LAF §4 | Implemented, no ordering guard | **CHANGES, S.** A **driver location-tracking consent** log plus family-member consent. Add the ordering guard. |
| B3.6 | **`client_id UNIQUE` everywhere, and where it was missing** | Money and GPS writes have it. Notes, assign, adjustments, media-create and negotiate do not, so replays duplicate events or leave orphan rows that satisfy a gate. | ERD:21; LAF §5:69-86 | Partial | **AS-IS, S.** Put it on *every* client write from day one. |
| B3.7 | **JSONB policy and loose-reference policy** | Use columns for what you filter on and typed JSONB for what you only record. A loose (non-FK) reference is allowed only where an FK could block an offline money or evidence write, and it needs a named reconciliation sweep (e.g. the nightly media-orphan sweep raises an alarm). | ERD:25-26, 324-330; `jobs/service.py:703-745` | Implemented | **AS-IS, S.** |
| B3.8 | **Safe migrations** | FKs and CHECKs on populated tables ship `NOT VALID`, then `VALIDATE` in a later deploy. Never downgrade: 39 of 46 downgrade bodies drop tables. Never roll back the deployment once the DB head is ahead of the code head, because the container crash-loops. `alembic check` cannot see CHECKs. | ERD:330; HOW:74-86, 109-119 | Implemented | **AS-IS, S.** Same discipline with `sqlx` / `refinery` migrations. |
| B3.9 | **Merge pointers and pending review** | `merged_into_*` pointers instead of deletes. Catalogue items added by a worker land as `pending_review` until a manager approves. | ERD:27, 93 | Implemented | **AS-IS, S.** Driver-added places or stations await employer approval. |
| B3.10 | **Asset entity (appliance unit)** | A per-physical-unit entity makes history a fact. Serial numbers are not unique, so dedup goes through review. It was never populated live, so the re-fail signal is dead. | ERD:123-143; `customers/models.py` | Planned | **CHANGES, M.** Becomes the **Vehicle** entity: odometer history, service, fuel baseline. |
| B3.11 | **PII vs pseudonymous zones; k-anonymity** | `app_event`, outcomes and catalogues hold UUIDs and slugs only. External sharing is aggregates only, with k ≥ 20. Deletion means anonymising the PII rows while operational rows survive. | ERD:308-316 | Planned | **AS-IS, M.** This is how a **cross-household driver league** can exist without leaking households. |
| B3.12 | **Kimball fact types and a read-layer plan** | Transaction facts (payments), a periodic snapshot (`ops_metric_rollup`), an accumulating snapshot (the job row), and coverage facts (crossings). The growth path is aggregate endpoints → SQL views → scheduled rollups → a warehouse. Balances are semi-additive. | GAP:250-277 | Decision | **AS-IS, S.** Leaderboards and trends read from rollups. |
| B3.13 | **Timeline plus transactional outbox** | `job_event` is an append-only timeline and doubles as the outbox: a global `seq`, plus a `dispatch_cursor` per consumer. The dispatcher commits per event; a poisoned event goes to a dead-letter `app_event` and the cursor advances. Payloads hold ids and amounts only, no free text. Known flaws: <ul><li>`seq` is assigned at flush but visible at commit, so a lower seq can be skipped forever.</li><li>A cursor seeded at 0 replays all of history as live messages.</li></ul> | `jobs/models.py`; `jobs/service.py:480-630`; ERD:260; HOW §4.4-4.5 | Dispatcher off by default | **CHANGES, M.** Use it for employer alerts (late, off-route, fuel anomaly) and incentive events. Fix seq visibility (e.g. a commit-time sequence or a cursor lag) and seed cursors at head. |
| B3.14 | **Versioned (Type-2) duty rules** | `attendance_shift` is edited in place and read live, so editing a shift rewrites whether past days were late or absent. Fix: snapshot the effective ShiftSpec onto the day, or version rows with `effective_from/to`. | GAP:279-292; phase0-audit:118-124 | Planned | **AS-IS, S.** Driver schedules change often. |
| B3.15 | **Corrections must be able to shorten a day** | The derive takes min(in) and max(out), so correcting a forgotten 23:50 clock-out to 18:00 still pays 14.8 h with no flag (manual rows trip no flag, and the web never sends `original_event_id`). The fix needs `superseded_by_event_id` and a `flag_adjusted` column. | HOW:269-280 | Open bug | **AS-IS (lesson), S.** Forgotten clock-outs will be common for drivers. |
| B3.16 | **Machine principals, device registry, tracker integration** | The human role CHECK is closed, so add device and service principals (revocable, least privilege). A registry holds id, type, tenant, last-seen, firmware or app version and health. Punch evidence gets a `source` discriminator, a nullable selfie and JSONB evidence. "**Vehicle GPS tracker = vendor cloud → inbound webhook**; needs a service principal". Name the first device; do not build an IoT platform first. | PRR:93-112, 133-148; `notifications/models.py` (`device`) | Planned (the `device` table exists) | **CHANGES, M.** Likely future inputs for My Driver are a hardware GPS tracker, an OBD-II dongle and a fuel-card feed. Tag their fixes by source. |
| B3.17 | **No real-time channel** | There is no WebSocket or SSE; everything polls. | PRR:124-127 | Gap | **NEW, M.** A live vehicle map for the employer wants SSE or WebSocket from the start. |
| B3.18 | **API versioning; currency in field names** | Advice: add `/api/v1` and `*_minor` plus currency while consumers are few. Firmware that never updates makes it worse. | PRR:37-52 | Deferred | **AS-IS, S.** Version from day one. |

## B4. Access control, identity and privacy

| # | Item | What it does / how it works | Source | Maturity | Verdict |
|---|---|---|---|---|---|
| B4.1 | **Claim, assign and implicit claim** | A worker free-picks a job (409 if taken) and a manager assigns unconditionally. Any worker write on an unclaimed job auto-claims it and logs a `claim` event. Implemented with `try_claim`, a conditional UPDATE. | `jobs/service.py:1202-1252, 1512-1558`; `jobs/repository.py:57-180` | `test_lifecycle`, `test_unclaimed_write_claims_integration` | **CHANGES, S.** Useful when a household shares two drivers (who took the school run). |
| B4.2 | **Role-scoped reads plus a minimised view** | A worker sees their own jobs plus the unclaimed pool, never a colleague's. With the PII setting on, the pool view strips name, phone, address, coordinates, timeline, payments and route (`_minimise_detail`). | `jobs/service.py:866-890, 1027-1078`; key `job_pii_minimise_unclaimed` | `test_router` | **CHANGES, S.** A family viewer sees trips without the driver's off-duty data; a relief driver sees less. |
| B4.3 | **Cross-slice access answer** | The media slice asks the jobs service "may this caller read or write job X?" rather than reading jobs tables itself. | `jobs/service.py:1158-1178, 2744-2771` | `test_router` | **AS-IS, S.** |
| B4.4 | **Login hardening details** | Behaviour: <ul><li>Row loaded FOR UPDATE, with a generic 401 so no account oracle exists.</li><li>A locked account is refused even with a correct PIN.</li><li>Lock: 5 fails → 30 s, escalating to 900 s and decaying after a quiet hour. A per-IP limit of 20 per 60 s.</li><li>PINs are 6–12 digits and `1234` / `123456` are refused. A default PIN in production gets a 403 "must be changed by the manager".</li><li>`revoke-sessions` bumps `token_version`.</li><li>A legacy-secret window has an expiry, and legacy tokens cannot write.</li></ul> Lesson: the lock was first checked before the PIN, so one wrong request per window re-armed it forever. Also, PIN rotation must not bump `token_version`, or queued offline writes are lost. | `identity/{router,service,throttle,pin_policy,deps}.py`; HOW:236-246; `docs/archive/phase1-backend-safety-plan.md:50-57` | identity 91 + `test_identity_integration` 21 | **AS-IS, S.** |
| B4.5 | **Public roster login** | A world-readable roster plus a 4-digit masked PIN; no keypad. | `technician-app/src/features/auth/LoginScreen.tsx` | No screen test | **CHANGES, S.** For a household, use device pairing (QR or invite code) instead of a public roster. PRR notes that the roster leaks across tenants. |
| B4.6 | **Shared-phone protections** | Queued items are tagged with the worker id, and every drain step re-checks that the same worker is still signed in. Discarded-queue telemetry raises a board flag (`flagged_shared_phone_discard`). | `technician-app/src/lib/{outbox,drainAll,auth}.ts`; `attendance/service.py` | outbox 17, drainAll 6 | **AS-IS, S.** |
| B4.7 | **Out-of-band operator recovery** | `set_pin.py` (same policy as the API; PIN only via stdin) and `unlock_account.py`. Both dry-run by default, with `--apply`. | `backend/scripts/` | `test_set_pin_script` 10 | **AS-IS, S.** The household owner locked out needs a support path. |

## B5. Evidence and media (beyond §6 and §10)

| # | Item | What it does / how it works | Source | Maturity | Verdict |
|---|---|---|---|---|---|
| B5.1 | **Verify by bytes, not client claims** | `/complete` HEADs the object for the real size. A missing object is a 409 (no phantom evidence), and an oversized one is purged with a 413. Lesson (PR #164): `head_size()` returned None for both "missing" and "R2 down", so a closing-video gate could pass with zero bytes. Changing a shared Protocol's failure mode means visiting every implementor and every caller. | `media/service.py:221-342`; `core/storage.py`; HOW:192-206 | media 70 tests | **AS-IS, S.** Odometer and fuel-receipt photos must be byte-verified. |
| B5.2 | **Signed upload bound to type and length** | The PUT URL is signed with content type and declared Content-Length; key `{job}/{phase}/{uuid}.{ext}` with an extension allow-list; 64 MB cap. An optional per-user live-reservation cap via an advisory lock returns 429 with Retry-After. A closed job is frozen (403). Limit: bytes can be replaced within the 600 s URL window until an ETag check exists. | `media/service.py:156-219` | `test_media_hardening_integration` | **AS-IS, S.** |
| B5.3 | **Safe stale-pending sweep with canary** | Reaps pending rows older than 48 h (floor 1 h). The R2 *listing* is the evidence, not a HEAD. A **canary** requires at least 1 of the 3 latest finalized keys to be listed, or the run aborts, which guards against a wrong bucket. Closing rows are never deleted. Keyset pages of 500, committed per page. | `media/service.py:379-525`; `media/sweep.py` | `test_sweep` 1 | **AS-IS, S.** The "prove the store is the right one before deleting" pattern. |
| B5.4 | **Evidence gates on capture** | The video duration gate runs **before** upload (min 3 s, max 20 s or 75 s), and an unknown duration passes. Close is two-stage: upload (a pending row already satisfies the gate), then close via the outbox. Close stays online-only, because an offline close would let a missing video game the gate; the evidence-gaps report closes the loophole. | `technician-app/src/features/jobs/{closeJobWithVideo,videoDuration}.ts`; HOW:73 | videoDuration 6 | **AS-IS, S.** Odometer photo at start and end of day; short pre-trip walk-around video. |
| B5.5 | **Resumable checklist wizard with "already done" guard** | A 6-step arrival wizard whose per-job draft is persisted, so it survives process death and never needs a re-shoot. The wizard owns the data and the steps are dumb. Evidence uploads eagerly and falls back to the pending-media queue offline. An `AlreadyDone` screen prevents overwriting a completed record, after a production loop overwrote a bill with an empty completion. Known bug: the upload-state map loses entries. | `technician-app/src/features/jobs/arrival-job/*` | arrivalDraft 10, wizardState 17, completionFromWizard 5 | **CHANGES, M.** This is the engine for **driver daily SOP checklists** (pre-trip check, end-of-day handover). Make the steps data-driven (§5). |
| B5.6 | **Voice notes** | expo-av AAC `.m4a`, auto-stop at 120 s, a double-start guard, a 0-byte guard, a 1 s minimum on hold-to-record. Lessons: expo-audio 0.3.5 crashes on stop(); record mono. | `technician-app/src/features/jobs/VoiceNote.tsx`; `docs/HANDOFF.md:94-95` | No test | **CHANGES, S.** Voice remarks for low-literacy drivers ("stuck in traffic", "car making noise"). |
| B5.7 | **Selfie pipeline specifics** | Path `attendance/{shop}/{tech}/{uuid}.ext`, 5 MiB cap, verified on complete, 24 h grace before it counts as a gap. Face recognition was dropped because of biometric consent and storage law. | `attendance/service.py`; PRR:128-131 | `test_attendance_integration` 27 | **CHANGES, S.** Keep as an optional employer setting; no biometrics. |
| B5.8 | **Media delete policy** | A manager can always delete. A worker can delete only their own media while the record is open; closed records are frozen. | `media/service.py:343-377` | `test_delete_policy` 5 | **AS-IS, S.** |

## B6. Mobile app shell and UX (beyond §2–§8)

| # | Item | What it does / how it works | Source | Maturity | Verdict |
|---|---|---|---|---|---|
| B6.1 | **Android permission and foreground-service recipe** | Permissions: CAMERA, RECORD_AUDIO, FINE/COARSE/BACKGROUND_LOCATION, ACCESS_WIFI_STATE, POST_NOTIFICATIONS, FOREGROUND_SERVICE(+_LOCATION), REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, with "why" strings. The expo-location plugin enables background and foreground-service modes. | `technician-app/app.json` | — | **AS-IS (recipe), S.** Needed on any Android client. Play Store restricts the battery-exemption permission; EMS ships an internal APK. |
| B6.2 | **Onboarding permission order** | Notifications, then foreground location, then background ("Allow all the time", which Android will not offer first), then the battery exemption last. Bilingual, best-effort, never blocks; a "Maybe later" choice leaves the geofence off. | `technician-app/src/features/onboarding/{OnboardingScreen,permissions}.tsx/.ts` | permissions 2 | **AS-IS, S.** |
| B6.3 | **Headless task registration and cold-start deep links** | `index.ts` imports the geofence, ping and travel modules for their side effects, so the OS tasks are defined before any render (required for app-closed launches). A `navigationRef` lets notification taps deep-link even from a cold start. | `technician-app/index.ts`, `src/lib/navigation.ts`, `App.tsx` | architecture.test 1 | **AS-IS (pattern), S.** |
| B6.4 | **Honest-unknown status** | The dashboard duty badge reads the server's `today`; when offline or loading it shows neutral rather than guessing. A one-slot `attendancePrompt` signal pre-primes the button a notification tap lands on. | `DashboardScreen.tsx`, `todayCache.ts`, `attendancePrompt.ts` | todayCache 6 | **AS-IS, S.** |
| B6.5 | **Read-cache performance tricks** | <ul><li>A 15 s freshness memo plus a shared in-flight promise.</li><li>Writes are patched into the memo instead of invalidating it, so the list never blanks.</li><li>A trailing debounce turns N outbox changes into one reload.</li><li>An async mutex per store serialises load-modify-save.</li><li>An offline cached copy carries an "offline copy" banner with `savedAt`.</li></ul> | `technician-app/src/lib/{jobsMemo,jobsCache,jobsReconcile,coalesce,mutex}.ts`; `src/shared/lib/requestCache.js` | 7 + 5 + 6 + 3 | **CHANGES, S.** In Rust, SQLite transactions replace the mutex; keep the memo and coalescing. |
| B6.6 | **Build-profile trap** | EAS `env` is baked in at build time and OTA does not carry it, so a build and an OTA update can point at different backends. Preview and production share a Sentry DSN. | `technician-app/eas.json`, `README.md` | — | **AS-IS (lesson), S.** |
| B6.7 | **Secret hygiene finding** | A Google Maps API key and a Sentry DSN are committed in plain text in `app.json` / `eas.json`. | `technician-app/app.json`, `eas.json` | — | **Lesson.** Do not repeat in My Driver. |
| B6.8 | **No screen-level tests** | About 451 mobile tests, all pure-logic; there is no render harness and the screens are untested. Nothing exercises the outbox and media drains together, which is how a voice-note id was never back-filled. | `technician-app/src/**` | — | **Lesson.** Add UI and flow tests in My Driver. |
| B6.9 | Profile screen | Name, role and Log out only. | `features/profile/ProfileScreen.tsx` | — | **CHANGES, S.** Becomes the driver's earnings and rank screen (B1.3, B1.7). |

## B7. Web manager console (beyond §3–§10)

| # | Item | What it does / how it works | Source | Maturity | Verdict |
|---|---|---|---|---|---|
| B7.1 | **Session survives outages** | Only a 401 clears the token. A timeout or 5xx on `/auth/me` shows "Can't reach server; sign-in kept; Retry" instead of signing the manager out. | `src/app/App.jsx`, `src/app/providers/AuthContext.jsx` | session test, 181 lines | **AS-IS, S.** |
| B7.2 | **Server refusals reach the user** | `handOverRefusal` lets the originating form render the server's own sentence inline; if the form closed mid-flight it falls back to a toast, so a refusal is never swallowed. A 401 stays silent (handled globally); a network error says "please retry". Doc rule: "never a black hole", and an empty state must differ from a dead API. Open W1 bug: a jobs-load failure shows an empty board. | `AppContext.jsx` ~474-508; `src/shared/lib/api.js`; FG:30-37 | refusal tests 137 + 438 | **AS-IS, S.** |
| B7.3 | **Polling with stale-response protection** | Write-sequence counters discard a response issued before a newer local write. List rows keep detail-only fields. `ledgerRegresses` refuses an older ledger overwriting a newer one. An `authEpoch` drops in-flight responses after logout. The poll pauses on a hidden tab. | `AppContext.jsx` (refreshJobs, mergeServerJob …) | polling 397, reread 315 | **AS-IS, S–M.** The employer dashboard needs the same ordering safety. |
| B7.4 | **Demo honesty labels** | Placeholder data is labelled with a dashed border and an amber "Preview — sample data" banner and never posed as live. | `src/features/schedule/pages/Schedule.jsx`, `src/features/settings/pages/Settings.jsx`, `src/shared/ui/IntegrationBadge.jsx` | — | **AS-IS, S.** |
| B7.5 | **"Needs attention" digest** | Dashboard alerts: ready ≥ 4 days awaiting pickup, absent workers, evidence gaps, selfie gaps, plus four KPI StatCards. Limit (W5): it aggregates in the browser. | `src/features/dashboard/pages/Dashboard.jsx` | revenue test 122 | **CHANGES, S.** The employer's home: late arrival, missed SOP step, fuel anomaly, missing odometer photo. Compute on the server. |
| B7.6 | **Month dot grid** | A seven-wide month grid of present/field/half/leave/absent/holiday with a late marker. | `src/features/attendance/components/MonthDots.jsx`, `lib/cells.js` | — | **AS-IS, S.** |
| B7.7 | **Per-day evidence detail and corrections** | Per-day punches with selfie thumbnail, verdict ("Outside (N m)"), mock flag and geofence arrivals, plus an audited "Add correction" slide-over. | `src/features/attendance/pages/AttendanceTechDetail.jsx` | test 176 | **AS-IS, S** (fix B3.15). |
| B7.8 | **Settings editors: fence, shifts, rate** | `GeofenceCard`: map click and lat/lng fields share one form state, radius default 80 m, BSSID allow-list. `ShiftsCard` covers start/end, the weekday bitmask and grace. A rate editor confirms both figures. | `src/features/settings/components/*` | `LabourRateCard` test 205 | **CHANGES, S.** Needs multi-place and polygon support. |
| B7.9 | **Record-detail shape** | The job detail page is a set of cards: assignment, notes, completion, Route & Fuel (with basis caption "breadcrumbs vs estimate" and sample counts), bill, cash (append-only, void with reason), and an append-only timeline. Limit: a 1,454-line monolith. | `src/features/jobs/pages/JobDetail.jsx`, `components/CompletionForm.jsx`, `media/components/JobMediaGallery.jsx` | about 2,000 test lines | **CHANGES, M.** Becomes the **trip / day detail** page. Keep the provenance captions; split the monolith. |
| B7.10 | **Open manager-UI specs** | <ul><li>W2: staff-ledger write UI (unsigned amount, server `signed_minor`, void and re-log, idempotent).</li><li>W3: pay-decision panel.</li><li>W10: advance approval queue.</li><li>W7: persisted ops metrics.</li></ul> | FG:54-257 | Not built | **CHANGES, M.** These are exactly the employer's incentive-funding screens. |
| B7.11 | **Ops console** | A separate read-only app behind a zero-dependency Node BFF: HMAC sessions, `timingSafeEqual`, 16 KB body cap, per-IP login backoff, and a refusal to boot without strong secrets. Tokens are held server-side. Polling pauses on a hidden tab and keeps the last data on failure. Absent integrations show "not_configured", not as errors. | `ops-server.mjs`, `src/ops/*`, `src/features/ops/*` | 25 + about 156 tests | **CHANGES, S.** A self-host health page for whoever runs My Driver. |
| B7.12 | Shop-local date helpers, toasts, crash fallback | `isoDateInZone`; a toast host; a DSN-gated, PII-free Sentry error boundary. | `src/shared/lib/date.js`, `src/app/components/*`, `src/shared/lib/sentry.js` | small | **AS-IS, S.** |

## B8. Engineering practices: tests, CI, operations, hardening

| # | Item | What it does / how it works | Source | Verdict |
|---|---|---|---|---|
| B8.1 | **Real-Postgres integration tests with a skip guard** | `@integration` tests run against a real DB through the ASGI app, with truncation at teardown and fake storage injected. CI parses junit and **fails if any integration test was skipped or none ran**. | `backend/tests/conftest.py`, `.github/workflows/ci.yml` | **AS-IS, S.** |
| B8.2 | **Field-client replay tests** | Request bodies are rebuilt exactly as deployed old APKs serialise them. Each write is replayed twice, with and without `client_id`, under each setting, and the test asserts nothing is newly refused. The server keeps accepting both payload shapes. | `backend/tests/test_field_apk_replay_integration.py` | **AS-IS, S.** Mobile fleets lag the server. |
| B8.3 | **Two-session race tests plus lock techniques** | Session A holds an uncommitted close while session B's guarded write must block, re-evaluate, and write nothing. Techniques: <ul><li>`try_lock_unclosed`, a no-op `UPDATE … WHERE status != 'closed'`, makes a write wait behind an in-flight close.</li><li>A per-tenant `pg_advisory_xact_lock` for chain appends.</li><li>Fixed lock order: row first, then chain.</li></ul> | `backend/tests/test_money_close_race_integration.py`; `jobs/repository.py:108-180`; `attendance/repository.py:573` | **AS-IS, M.** |
| B8.4 | **Executable architecture rules** | A mobile test scans the source and fails if a write call sits outside the outbox modules (one direct call once lost a close). The backend slice walls use import-linter with a reasoned allow-list. | `technician-app/src/lib/architecture.test.ts`; `backend/pyproject.toml` | **AS-IS, S.** In Rust, use crate boundaries plus a `cargo deny` / grep test. |
| B8.5 | **Boot gate and config validation** | The default environment is production. The process refuses to boot on a dev, blank or short JWT secret. A subprocess test boots with only the OS-essential env vars and no `.env`, and asserts the refusal. Retired settings are ignored (`extra="ignore"`). | `backend/app/core/config.py`; `tests/test_boot_gate.py`, `test_retired_settings.py` | **AS-IS, S.** |
| B8.6 | **Migration tests on scratch DBs** | The real migration CLI runs on a seeded older revision and the test asserts constraints validate. A second test seeds about 5,000 rows and samples `pg_locks` and duration during the upgrade. | `tests/test_migration_0047/0048_integration.py` | **AS-IS, S** (once there is live data). |
| B8.7 | **Middleware and edge correctness** | <ul><li>The origin marker is on every response, including the synthesised 500.</li><li>Pure-ASGI body caps (login 4 KB, webhook 256 KB) cut off a chunked body mid-stream.</li><li>Client IP is the **last** X-Forwarded-For entry.</li><li>Request id in a contextvar and on log lines.</li><li>In-process metrics with a 1,000-sample reservoir and a 500-route cap, rolled up every 5 minutes.</li><li>`compare_secret` hashes both sides first.</li></ul> | `backend/app/core/{origin_marker,body_limit,client_ip,request_id,metrics,security}.py`; tests | **AS-IS, S.** (The axum/tower equivalents are straightforward.) |
| B8.8 | **CI gates** | Three parallel jobs: <ul><li>**Frontend**: lint, format, test, build.</li><li>**Mobile**: typecheck, jest, and `expo export` (it catches Metro errors that tsc misses).</li><li>**Backend**: ruff, mypy strict, import-linter, `alembic upgrade head` plus `alembic check` (model/migration drift), pytest with the skip guard.</li></ul> A doc-facts check verifies the facts in `CLAUDE.md` against the code. | `.github/workflows/ci.yml` | **AS-IS, S.** |
| B8.9 | **Self-host compose hardening, checked statically** | Profiles db/app/web/ops/edge. **No published ports.** The DB is on an internal network. Forced env values come after the env file. Healthchecks hit the deep DB check. A single API process (scheduler, limiter and metrics are per-process). A CI script renders compose and asserts all of this. An `ffc` wrapper stamps the git SHA and refuses to run without an explicit profile. | `docker-compose.prod.yml`; `ops/selfhost/{bin/ffc,smoke/compose-rules.mjs}` | **AS-IS, S–M.** Fits the low-cloud, self-host goal. |
| B8.10 | **Restore gate** | A one-shot container must exit 0 before the API starts. It needs a signed-off restore marker and refuses env files that spell forced keys differently, so a fresh empty DB is never migrated over a pending restore. | `ops/selfhost/bin/restore-gate.sh` | **CHANGES, S.** |
| B8.11 | **Backups with prune safety, dead-man heartbeat, restore drills** | Backups: <ul><li>`pg_dump --format=custom` to a *different provider*, with a key/size/sha256 receipt.</li><li>Prune only strictly-named keys; never `archive/`, never the dump just written.</li><li>Hourly (72 h), nightly (30 d) and post-event (never pruned). A `flock` prevents overlap.</li></ul> A per-minute heartbeat pings an off-box dead-man **only if the DB is ok**. Restore drills use fixed verification SQL (exact counts, sums, chain head, sequences) and negative runs prove each check can fail. A drill is required after any major schema change. | `backend/app/core/backup.py`; `ops/selfhost/{bin,cron,sql,smoke}`; `docs/RUNBOOK-BACKUPS.md` | **AS-IS, M.** |
| B8.12 | **Edge that fails like an outage** | The Cloudflare Tunnel catch-all returns `503`, never 404, so a misrouted host looks like an outage and phones keep their queues. Caddy adds a CSP; the font is bundled so there is no third-party origin. The old-hostname hang-stub never originates a status. | `ops/selfhost/cloudflared/config.example.yml`, `ops/selfhost/web/Caddyfile`, `ops/hang-stub/*` | **AS-IS (rule), S.** It ties to the origin-marker classifier in §8. |
| B8.13 | **Operator scripts are dry-run by default** | Every script needs `--apply`, and secrets go via stdin. | `backend/scripts/*` | **AS-IS, S.** |
| B8.14 | **Android compile gate** | `expo prebuild` plus `gradlew assembleRelease` in a container, with the worktree mounted read-only and credentials refused. The APK is compile evidence only. | `ops/lab/android-compile.sh`, `ops/lab/README.md` | **CHANGES, S** (only if the client is native Android). |
| B8.15 | **Deploy-ordering rule; no minimum client version** | Never deploy a server gate before the client build that can satisfy it is on every phone. (Worst case: an old outbox dropped any non-network error, so a new guard would silently delete queued offline cash.) Deploys are manual. `device.app_version` is recorded, but **no server-enforced minimum version exists**. | `docs/HANDOFF.md:96`; `docs/archive/REMEDIATION-PLAN.md:26-31`; `.github/workflows/deploy.yml` | **NEW, S.** Build a min-version / force-update endpoint in My Driver from day one. |
| B8.16 | **Recorded review lessons** | Lessons recorded: <ul><li>Correct patterns built for money were never generalised to lifecycle and evidence.</li><li>Tests pinned broken behaviour.</li><li>Mocked repos hid FK defects.</li><li>A default-path fixture was the untested fraud path.</li><li>A confident docstring is where reviewers stop looking.</li><li>Scope exclusions became blind spots.</li></ul> | HOW §6:560-579 | **AS-IS (lesson), S.** |
| B8.17 | **Latency lesson** | With the app in sfo and the DB in Mumbai, each query cost about 230 ms; 7–9 serial queries per detail endpoint put POST /payments at about 4.6 s. Co-locate the DB with the API. `asyncio.gather` on one session is unsafe. | `docs/adr/0001-database-region-topology.md`; HOW:542-554 | **AS-IS (lesson), S.** |
| B8.18 | **Architecture decision aids** | <ul><li>Place a capability by primary actor → physical location → must it work offline → who holds truth → who views it.</li><li>Use an adapter Protocol for every external system.</li><li>"Extend, don't rebuild".</li><li>Anti-roadmap: no microservices, Kafka, K8s, GraphQL, or an IoT platform before the first device.</li><li>Error tracking was missing in production (no DSN set).</li><li>Doc rot: "upcoming" claims and placeholder URLs go stale first.</li></ul> | `docs/SOLUTION-ARCHITECT-GUIDE.md` Parts 6–7; PRR:225-228; HOW:26; `docs/PLAYBOOK.md` | **AS-IS, S.** |
| B8.19 | **Index set; offset paging** | Composite indexes on (worker, time), (tenant, time) and (worker, effective_time). List endpoints use limit/offset; **no keyset paging** (except the media sweep). Advice: `GET /api/jobs` must stay a bare array until there is a versioned path. | model `__table_args__`; BR:219-229 | **CHANGES, S.** Use keyset paging for trip and ping history from the start. |

## B9. Reviewed and judged not applicable (no port)

| Item | Source | Why not |
|---|---|---|
| Appliance catalogue (categories, brands, models, aliases, fault/action codes, parts) and `catalog_map` | `backend/app/features/catalog/*`, `jobs/catalog_map.py` | Repair taxonomy. Only the *pattern* (bilingual chip vocabularies with `pending_review`) carries over, covered in B3.1 and B3.9. |
| Customers, phone normalisation (PK E.164) and repeat-customer lookup | `backend/app/features/customers/*`, `shared/phone.py` | No customers in a household product. |
| Job intake wizard, human job token sequence, intake channels | `technician-app/src/features/jobs/create-job/*`, `jobs/service.py:1292-1491` | Repair intake. Address search is in §4.2, and the offline catalogue cache idea is in B6.5. |
| Outcome auto-link (re-fail) scan and the reliability index (`area`, `job_outcome`) | `jobs/service.py:638-700`; ERD:67-77, 208-226 | Repair-reliability data asset. The k-anonymity idea is kept in B3.11. |
| WhatsApp messaging (compose, wa.me, Cloud API sender, webhook) | `backend/app/features/customer_messaging/*` | Cut by the owner. Two patterns are kept: claim-and-commit *before* the external call for at-most-once delivery, and HMAC webhook verification. Both are relevant to tracker webhooks (B3.16). |
| Bill sheet, negotiation UI, completion correction screen | `technician-app/src/features/jobs/arrival-job/ArrivalJobBillScreen.tsx`, `CompleteJobScreen.tsx` | Customer billing. The money rules are in B2. |
| Troubleshooting guide, Schedule preview, workshop-profile placeholders, PhoneFrame | `src/features/{troubleshooting,schedule,settings}`, `src/app/layouts/PhoneFrame.jsx` | Static or demo surfaces. |
| Stock on hand (derived), ERP / Odoo export, tax projection, free-repair billing types, data backfills | GAP:53-137; BR:526-628; `backend/scripts/export_week_csv.py`, `backfill_*.py` | Workshop accounting. One idea is worth noting for a fuel-tank model: "derive inventory from movements, flag negatives, show a stale-count badge". |
| Railway deploy workflow, hang-stub migration trick | `.github/workflows/deploy.yml`, `ops/hang-stub` | Platform-migration specific. The manual, environment-gated deploy rule is kept in B8.15. |
