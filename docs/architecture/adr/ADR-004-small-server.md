# ADR-004: The small-footprint server

## 0. Header

- **Status:** proposed by P32. The decisions D1-D14 were made by session P32 (f2859421, kind analyse) and are fixed in `archive\.harness\P32-STATE.md`; this file is the write-up by a successor, which changed none. Where a decision contradicts a source read here, it is listed in section 10 and left as decided. The orchestrator ruled on every item of section 10 on 2026-12-05, on the user's delegation; those rulings are applied below and every edit they caused is marked "orchestrator's ruling".
- **Requirement prefix:** `SRV-`. P32 chose it; the §6.5.8 value list has no P32 entry (`archive\.harness\P32-STATE.md:5`).
- **Marks:** *web* = from the learning record `docs\learning\P32-learning-record.md` (resources [n] were fetched in P32's run); *verified* = read in a project file by the writer of this ADR; *inferred* = P32's reasoning or the writer's trace, not shown by a source. `[n]` always means a P32 learning-record resource number.
- **Precedence:** the user's rulings UR-1 to UR-27 (`.harness\ORCHESTRATOR-STATE.md:17-38`) and the answers A1-A12, X1-X3 (`docs\plan\product-timeline.md:67-93`) outrank this ADR. No ruling or answer is contradicted by a decision here (checked in section 9); points they leave open are written "Assumes X; if not: Y".
- **Window and form:** P32 stopped at 255 K, past the window-ceiling hook's line, before reading `P32-step2.md` §1-§2 and product-timeline §3.0 (`archive\.harness\P32-STATE.md:5`; form of `docs\plan\product-timeline.md:362-377`). This writer read both and checked every decision against them (section 9).

## 1. Context

**The problem** (`archive\docs\plan\briefs\P32-step2.md:28` verified): decide "the smallest server set that serves 10,000-30,000 users with the data on the phones (A7), no third-party cloud APIs, hosting near the launch country, backups, tenancy and low operating cost". This ADR replaces P05 (server, tenancy, hosting) of the earlier plan.

**What the user said** (`docs\plan\product-timeline.md:71`, verified, A7 and A10): "we want the data to live in the phones, and we want to not waste money on big servers"; at least 10,000 and up to 20,000-30,000 users; "no third-party cloud APIs"; push is skipped if possible; operating cost lowered. Rule X2 (`:92`): efficiency first, low operating cost.

**Rulings that reach the server** (`.harness\ORCHESTRATOR-STATE.md:17-38`, verified):
- UR-8: location is kept long term on "our own cheap-storage server". It overrides A10's "locally on the phones" for location only (also `archive\.harness\P30-STATE.md:17`).
- UR-4: face-check photos are deleted 30 days after the flag closes.
- UR-9: no privacy limits; the server may read records (`archive\.harness\P35-STATE.md:62`).
- UR-15: the server may fetch Google's public revoked-keys list daily.
- UR-18, UR-19, UR-20: receipts, onboarding photos, NIC, licence and selfie reach the server; advances, loans and final pay are server-computable.
- UR-22: phone-sensor driving data is uploaded (volume is P38's).
- UR-23: the owner's watchdog notifications, ranked. UR-24: traffic alerts from public sources fetched by our server. UR-25: find-my-driver, live.
- UR-14, UR-18, UR-26, UR-27, and the no-league ruling inside UR-1..8: no payment gateway, no in-app call or chat, no professional-network profiles, no league in R1; keep room.

**What the server must do** (collected from the decisions): hold per-household data under tenancy; store location (hot and archived) and images; run background jobs (watchdog, traffic fetch, revoked-keys fetch, deletion, archiving, restore tests); relay a live position; serve the phones over HTTPS; back up and be rebuildable; be observable.

**Where this ADR sits:** ADR-002 (local-first data, P30) and ADR-005 (notifications, P33) sit beside it; ADR-007 (identity and keys, P35) defines what the server authenticates; ADR-003 (offline maps, P31) uses its relay. None of these is written yet; they are assumptions (section 7).

## 2. Options considered

Cost against X2 is qualitative: no load test exists (decision 1, no experiments; section 8 R-1). Every "cost" below is *inferred* unless a source is cited.

**2.1 Server topology (decision D1)**

| Option | Evidence | Cost against X2 | Verdict |
|---|---|---|---|
| A. One application host (Rust binary plus PostgreSQL) plus one storage host at a different provider or location | Each task protects itself and sheds load [6 ch. 21][15] (web); one box keeps fan-out, jobs and database in-process or on-host | Two small machines; no managed-service fees; no per-request API fees | **Chosen** |
| B. Managed cloud database or cloud object storage | none read; rejected on cost and A7 "no third-party cloud APIs" (`product-timeline.md:83`, verified) | recurring service fees; breaks A7 | Rejected |
| C. Several app nodes behind a load balancer | [6 ch. 3] (web): the error budget does not need it yet; needs shared session and fan-out state | more machines and state to share | Rejected for R1 |
| D. Kubernetes | none read; "operational weight on a tiny team" (`archive\.harness\P32-STATE.md:15`) | high operating weight | Rejected |

Scale-out path kept: deployment stamps with a tenant-to-deployment map table [18] (web). Machine size is not chosen (needs a load test).

**2.2 Database (D2)**

| Option | Evidence | Cost | Verdict |
|---|---|---|---|
| A. PostgreSQL on the application host | PITR [8], RLS [8], logical replication for upgrades [8] (web); many concurrent writers is SQLite's own "use client/server" test [9] | one more process on the same host; autovacuum and XID care [8] | **Chosen** |
| B. SQLite plus Litestream | simpler, one file [9][10]; but one writer at a time [9], about 1 s asynchronous loss window [10], no row-level security | cheapest to run | Rejected |
| C. PostgreSQL on a separate host | none | one more machine and a network hop | Rejected for R1; move it when the CPU budget says so |

**2.3 Tenancy (D5)**

| Option | Evidence | Cost | Verdict |
|---|---|---|---|
| A. Pooled: shared tables keyed by household id, enforced by application checks and PostgreSQL RLS | RLS: ENABLE and FORCE, non-owner role without BYPASSRLS, `SET LOCAL` per transaction [8] (web); pool is the cheapest, with the highest blast radius [18] | cheapest to run; leakage risk handled by the second enforcement | **Chosen** |
| B. Database per tenant | unmanageable at tens of thousands of households [18] | highest | Rejected |
| C. Table or schema per tenant | table-per-tenant is an antipattern; schema-per-tenant has the same migration problem [18] | high | Rejected |

**2.4 Location storage (D3)**

| Option | Evidence | Cost | Verdict |
|---|---|---|---|
| A. Hot monthly partitions in PostgreSQL, then compressed files on the storage host | disk and vacuum cost on a small box [8]; UR-8 | bounded hot disk | **Chosen** |
| B. Everything in PostgreSQL forever | [8] | disk and vacuum grow without bound | Rejected |
| C. A time-series database | none; "one more system to run" | one more system | Rejected |

**2.5 Images and documents (D4):** files on the storage host with metadata in PostgreSQL (chosen) against blobs in PostgreSQL (rejected: they inflate base backups and WAL [8]).

**2.6 Background work (D6):** tokio tasks plus a PostgreSQL job table in one process (chosen) against a separate queue broker (one more system) and cron outside the binary (no shared deadlines, metrics or shutdown); both rejected (`archive\.harness\P32-STATE.md:73`).

**2.7 Mobile protocol (D9):** HTTPS plus JSON (chosen) against gRPC (phone toolchain weight, proxy friction) and GraphQL (unbounded query cost on a small box [15]); both rejected.

**2.8 Live relay (D10):** WebSocket for the owner with a per-car latest-value channel (chosen) against polling (battery and request load) and a third-party realtime service (A7); both rejected.

**2.9 Disaster recovery (D8):** backup-and-restore with the host rebuilt from scripts [16] (chosen) against warm standby or a streaming replica (cost; kept as the first upgrade); replication is never a backup [7].

## 3. Decision

The decisions are copied from `archive\.harness\P32-STATE.md:9-142` and not altered. Each states what it is and where the learning record supports it.

**D1. Server set.** One application host (one small Linux VM running one Rust binary on tokio and axum, with PostgreSQL on the same machine) and one storage host (a cheap large-disk machine holding backups, the WAL archive, archived location data and images, UR-8), at two different providers or locations. Scale-out path: deployment stamps [18].

**D2. PostgreSQL, not SQLite.** [8][9][10].

**D3. Location.** Amended by ruling OR-7 (AD-8 in ADR-009, P36's conflict 3; 2026-12-05 20:30-20:32): the wire unit is ADR-002 D5's sealed chunk (about 5 minutes or 300 samples), uploaded in one batch every 30-60 s while on duty; the PostgreSQL adapter (`md-store-pg`) may store a chunk as rows or as a blob, a storage choice inside that adapter only. Where the text below says pings go in as rows with client-batched uploads, read it as that storage choice: the partitioned table, with multi-row inserts in one transaction, is one option for it. Partitions older than the hot window (proposal: 3 months, a minor proposal under UR-11) are exported as compressed files to the storage host, indexed by household, car, driver and month, then detached and dropped. Old trips are restored or scanned from the archived file on demand. Watch XID age and autovacuum on the ping table [8].

**D4. Images and documents.** Receipts (UR-18), NIC, licence, onboarding photos and selfie (UR-20) and face-check photos (UR-4) are content-addressed files on the storage host, compressed on the client and size-limited at the edge [5]. The database row holds household, kind, hash, size, created time and a deletion deadline. A deletion job enforces UR-4 and logs each deletion.

**D5. Tenancy.** Pooled; one database; every tenant table has ENABLE and FORCE ROW LEVEL SECURITY; the application connects as a non-owner role without BYPASSRLS; the tenant id is set per transaction (`SET LOCAL`) from the authenticated session; policies use only the row's own columns (sub-select policies race [8]) with USING and WITH CHECK. The household (owner) is the tenant; a driver belongs to one or more households through an employment row (UR-21, owner first). Known costs: unique and foreign-key checks bypass RLS, so tenant-scoped unique keys include the household id [8]; restoring one household is a side restore plus selective copy [18]; per-tenant metering of request counts and storage bytes to find noisy neighbours [18]. Backups run with `row_security=off` under a backup role [8].

**D6. Jobs.** One process; background work as tokio tasks plus a PostgreSQL job table: the watchdog (UR-23), traffic fetch (UR-24), the daily revoked-keys fetch (UR-15), deletion deadlines (UR-4), location archiving (D3), the fuel-price list job (FUEL-018; added by the orchestrator's ruling on O-4) and restore tests (D8). Jobs are staged in the same transaction as the change that causes them and drained after commit [14]. Periodic jobs use deterministic jitter [15], timeouts and bounded retries. Blocking or CPU work goes to `spawn_blocking` or a dedicated thread [2].

**D7. Watchdog (UR-23).** Event-driven on ingest (each location batch, flag, payment record and face-check result is evaluated in a follow-up job, not inline in the handler) plus a bounded periodic sweep every few minutes for absence-type conditions. Notifications are ranked by severity, deduplicated per condition and rate-limited per owner. Delivery uses the notification path of ADR-005. The sweep is one indexed query per interval and load shedding drops sweep work before interactive requests [6 ch. 21].

**D8. Backups and recovery.** Continuous WAL archiving to the storage host with `archive_timeout` about 60 s (RPO about 1 minute; the archive command returns 0 only after a durable write and refuses to overwrite [8]); `pg_basebackup` weekly; nightly `pg_dump -Fc`; config files backed up separately [8]. The files on the storage host (images, documents, archived location data) are backed up as well as the database (added by the orchestrator's ruling on O-5). Tiered retention (proposal): WAL and base backups 30 days, nightly dumps 90 days, monthly dumps 1 year [7]. Soft deletion with a delay (proposal: 30 days) for non-record data only; records are never deleted (WF-01, PAY-003) and corrections are new events (ADR-002 D2) (changed by the orchestrator's ruling on C6) [7]. DR is backup-and-restore with the host rebuilt from scripts [16]; RTO target hours (proposal: 4 h). A weekly automated restore of the latest backup to a scratch instance on the storage host runs integrity checks and emits a heartbeat; a missed heartbeat alerts [7]. No standby in R1.

**D9. Protocol.** HTTPS plus JSON under one path version `/v1`; changes within it are additive only [12]; an app-version header and a minimum-version response. Every mutating request carries an `Idempotency-Key`, stored per household with params, recovery point and response and reaped after 72 h [14]. Edits of shared records use ETag plus If-Match (412) [20]. Errors use `application/problem+json` with stable type URIs [20][12]. Clients retry with exponential backoff and jitter, only on 503 or unavailable, honouring Retry-After [12][13][15][20]. Clients upload location and sensor data as sealed chunks (ADR-002 D5), several in one batch every 30-60 s while on duty (amended by ruling OR-7, AD-8 in ADR-009); the sensor data is P38's signed `DrivingEvent` and `TripDrivingSummary` records (ADR-008 D1), not raw samples (UR-22).

**D10. Live relay (UR-25).** WebSocket for the owner; batched HTTPS or WebSocket for the driver. One in-memory latest-value channel per car (tokio `watch`, no history [1]), fanned out to the owner's WebSocket; on reconnect the owner gets the current value; no resume or acknowledgements [19]. Ping/pong keepalive, client reconnect with a random 0-5 s delay then exponential backoff [19], a cap on connections per household, frame size limits [19]. Origin is not trusted for mobile clients; authentication is in the handshake [19]. Single node only; with stamps, the relay stays inside the stamp that owns the household. A find is not limited to duty time (orchestrator's ruling on C7).

**D11. Traffic alerts (UR-24).** The server fetches public sources on a schedule with jitter, timeouts and a cache; incidents are matched to a car's planned or habitual routes; alerts go through the watchdog ranking (D7). A source outage is a soft dependency [15].

**D12. Edge, process and release.** A reverse proxy terminates TLS in front of axum. The `ServiceBuilder` stack, outermost first: trace, request-id, catch-panic, `HandleErrorLayer`, timeout, body limit, concurrency limit with load shed (503 plus Retry-After) [3][5][15]; axum ignores `poll_ready`, so shedding is explicit [3]. Health is liveness plus a local check; dependency checks only alert [15]. Graceful shutdown on SIGTERM with `CancellationToken`, then `TaskTracker`, with a bounded drain [1][17]; WebSocket clients get close code 1001 [19]. Hermetic builds (pinned toolchain, `--locked`) with the build id in the binary [7]. Deploy by replacing the binary and restarting under the service manager; rollback starts the previous binary. Migrations run as one-off processes shipped with the release, backward compatible with the previous binary (expand, then contract) [17][18]. Format or protocol changes go in two phases with a bake period [15]. PostgreSQL minor upgrade swaps binaries; major upgrade uses `pg_upgrade --check`, then `--clone` or `--copy` in a maintenance window, never `--link` without a fresh backup [8].

**D13. Monitoring and SLO.** Four golden signals per route, including error latency, as bucketed histograms [6]. Page only on symptoms: error rate, p99 latency, disk fullness forecast, WAL archive lag, restore-heartbeat miss, backup age, XID age [6][8]. A black-box probe from the storage host [6]. Structured logs to stdout [17]. SLO proposal (UR-11): 99.5 % monthly availability for the API, with the error budget gating releases [6].

**D14. Capacity.** Stated in CPU and disk on the one host, not queries per second [6]. One load test to the breaking point and far beyond before launch, checking that goodput stays flat at 2-10x load using the edge shedding [15][6]; this is a build-phase test, not an experiment now. Amended by ruling OR-7: the upload unit is the sealed chunk, sent in one batch per 30-60 s (AD-8 in ADR-009); the request-rate figure below is unchanged because it counts batches, not chunks. Planning figure only (estimate, to be measured): 20,000 active drivers, one batched upload per 30-60 s, about 330-670 requests per second with multi-row inserts. The arithmetic checks: 20,000 / 60 = 333 and 20,000 / 30 = 667.

## 4. Consequences

- One host is a single point of failure; the 99.5 % SLO and the 4 h RTO accept that for R1 (`archive\.harness\P32-STATE.md:183`).
- Monthly cost is two small machines; no third-party cloud API is called except the one UR-15 allows (SRV-19) and the public traffic sources UR-24 allows (SRV-18).
- The server holds records and files for every household, not only a relay. That follows UR-8, UR-9 and UR-18, and sits against paper text listed in section 10.
- The household id is in every tenant key and every policy; every new table must carry it (SRV-02, SRV-03).
- Latest-value relay semantics mean a reconnecting owner sees the current fix, never the missed path [19].
- A host rebuilt from scripts needs the scripts under version control and a tested restore (SRV-08, SRV-09).
- Capacity numbers are estimates until the load test (SRV-22).

## 5. Requirements in this ADR (R1 unless marked)

Each SRV row is traced to the decision that creates it, the ruling or answer behind it, and the design papers' appendix A ids that bear on it (searched by id; `none` means no appendix A row states it, so the trace is to a ruling or to inference).

| Id | Requirement | Decision | Rulings and answers | Appendix A ids |
|---|---|---|---|---|
| SRV-01 | One application host (Rust binary plus PostgreSQL) and one storage host at a different provider or location. | D1 | A7, UR-8 | PRV-023 (host in Pakistan, `PRIVACY.md:278`); INT-02 and D-2 (a small relay exists, `INTEGRITY.md:248`); PRV-027, PAY-025 (server archive, later) |
| SRV-02 | Every tenant table carries household id under RLS ENABLE and FORCE; non-owner role without BYPASSRLS; tenant set per transaction. | D5 | UR-21 | PRV-001, PRV-002 (`PRIVACY.md:256-257`) |
| SRV-03 | Tenant-scoped unique keys include household id. | D5 | none | PRV-001 |
| SRV-04 | Location pings in monthly partitions with batched inserts; partitions older than the hot window are archived compressed to the storage host and dropped. | D3 | UR-8, UR-22 | MOV-036, MOV-037, MOV-006, MOV-035 (live position not stored by the relay); PRV-015, PRV-016 (see C1, C2) |
| SRV-05 | Images and documents stored content-addressed on the storage host, with metadata and a deletion deadline in PostgreSQL. | D4 | UR-18, UR-20 | FACE-12, FUEL-017, PRV-020 (see C4) |
| SRV-06 | Face-check photos deleted 30 days after the flag closes, each deletion logged. | D4 | UR-4 | FACE-12; PRV-015; WF-32 (see C5) |
| SRV-07 | Continuous WAL archiving (about 60 s), weekly base backup, nightly logical dump, tiered retention. | D8 | UR-8 | none; protects WF-01, PAY-003, INT-29 (records never edited) |
| SRV-08 | A weekly automated restore test with a heartbeat alert. | D8 | none | none |
| SRV-09 | The host can be rebuilt from scripts; RTO of 4 h and RPO of 1 minute (proposals). | D8 | UR-11 | none |
| SRV-10 | Soft deletion with a delay for non-record data only; records are never deleted and corrections are new events (changed by the orchestrator's ruling on C6). | D8 | UR-11 | WF-01, PAY-003 (see C6) |
| SRV-11 | `/v1` HTTPS JSON API, additive-only, app-version header and minimum-version response. | D9 | none | MOV-037, FUEL-029 (late and offline sync) |
| SRV-12 | Idempotency-Key on every mutating request, stored per household, reaped after 72 h. | D9 | UR-18, UR-19 | PAY-008, PAY-012, PAY-017 (idempotency key forwarded), FUEL-029 |
| SRV-13 | ETag and If-Match on edits of shared records; problem+json errors. | D9 | none | none (inferred from [20]) |
| SRV-14 | Load shedding with 503 and Retry-After; timeout, body limit and concurrency limit at the edge. | D12 | X2 | none |
| SRV-15 | Background jobs staged transactionally and run with deterministic jitter, timeouts and bounded retries. | D6 | UR-4, UR-15, UR-23, UR-24 | PRV-015 (deletion automatic and tested) |
| SRV-16 | Watchdog: event-driven plus a periodic sweep, ranked, deduplicated and rate-limited per owner. | D7 | UR-23 | WF-33, PAY-012, MOV-033, FUEL-009; INT-12 (flag engine on the relay) |
| SRV-17 | Find-my-driver relay: latest-value channel per car over WebSocket, with keepalive and reconnect backoff. | D10 | UR-25 | MOV-035; MOV-002 and PRV-007 (see C7; a find is not limited to duty time) |
| SRV-18 | Traffic sources fetched on a schedule as a soft dependency. | D11 | UR-24 | none (route data is ADR-003's) |
| SRV-19 | Daily fetch of Google's public revoked-keys list. | D6 | UR-15 | INT-03, INT-02 (`INTEGRITY.md:182-183`) |
| SRV-20 | Golden-signal metrics, symptom alerts, a black-box probe, structured logs to stdout. | D13 | UR-11 | none |
| SRV-21 | Graceful shutdown with a bounded drain; two-phase format changes; expand/contract migrations. | D12 | none | none |
| SRV-22 | A load test to the breaking point before launch. | D14 | none | R-13 (relay verification cost unmeasured, `INTEGRITY.md:268`) |
| SRV-23 | (later) A streaming replica or warm standby. | D8 | none | none |
| SRV-24 | (later) Deployment stamps with a tenant-to-deployment map. | D1 | none | none |
| SRV-25 | (later) Payment gateway (UR-18), in-app calling and chat (UR-26) and professional-network profiles (UR-27) need no server change now beyond module room. | D1 | UR-18, UR-26, UR-27 | none |
| SRV-26 | The server verifies device attestation: Android key-attestation chains against Google's roots with a fresh challenge and the daily-fetched revocation list (SRV-19), and iOS App Attest; the result is stored with the device record. | D6 (added by the orchestrator's ruling on O-1) | UR-15 | INT-02, INT-03; ADR-007 (IDK-04) |
| SRV-27 | The server appends every signed record to a per-household append-only Merkle log, signs tree heads with a server signing key, and accepts a device's head only with a valid consistency proof. | D5, D8 (added by the orchestrator's ruling on O-1) | UR-18 | INT-07, INT-06; ADR-007 D4; ADR-002 D4 |
| SRV-28 | The server signs time anchors over the chain-head hash with server time and radius, at shift start and end and whenever a device is online. | D7 (added by the orchestrator's ruling on O-1) | none | INT-09, INT-26 |
| SRV-29 | The flag engine of the Rust core runs on the server as well as in the employer app, never as verdicts from the driver's phone (the driver's phone produces signed evidence only). On the server it is limited as AD-8 in ADR-009 says: evidence phones cannot see, plus the check of signed evidence (narrowed by rulings OR-1 and OR-7, 2026-12-05 20:30-20:32). | D7 (added by the orchestrator's ruling on O-1) | UR-10 | INT-12 |
| SRV-30 | (later) Room is kept for a league relay (weekly handle, league value and eligibility flag; no personal data). | D1 (added by the orchestrator's ruling on O-3) | no-league-in-R1 ruling (UR-1..8) | RWD-17 |
| SRV-31 | A job under D6 keeps the official notified fuel-price list current for the phones' price check. | D6 (added by the orchestrator's ruling on O-4) | A7 | FUEL-018 |
| SRV-32 | The server keeps household records and files long term, except face-check photos (UR-4); backups cover the database and the files. | D4, D8 (added by the orchestrator's ruling on O-5) | UR-8, UR-4 | PAY-025, PRV-027 (no longer "later" for the server copy) |

## 6. Requirements served: design-paper ids this ADR carries or touches

Served: MOV-006, MOV-035, MOV-036, MOV-037; FACE-12; FUEL-017, FUEL-029; PAY-008, PAY-012, PAY-017; WF-33; INT-02, INT-03, INT-07, INT-09, INT-12 (SRV-26 to SRV-29); FUEL-018 (SRV-31); RWD-17 (room, SRV-30); PRV-001, PRV-002, PRV-015, PRV-016. Touched but only partly served or contradicted: see section 10 (MOV-002, WF-01, WF-32, PAY-003, PAY-025, PRV-007, PRV-023, INT-02, INT-07, INT-09, INT-12, RWD-17).

## 7. Dependencies on other ADRs (assumptions; none is written yet)

- **ADR-002 local-first data (P30), `archive\.harness\P30-STATE.md`:** assumes the server is a relay plus a durable archive with one append-only log per household and idempotent uploads by (device id, sequence) (`:47-49`); this ADR adds `Idempotency-Key` on top (D9). Assumes P30's sealed location chunks (`:57-66`) can be what the phones upload; if not, SRV-04's batch form decides. See C2 and R-16 (P09 sets one form; until then ADR-002's sealed 5-minute chunk is the upload and archive unit, orchestrator's ruling).
- **ADR-005 notifications (P33), `archive\.harness\P33-STATE.md:135`:** assumes delivery, classes, ranking, coalescing, caps and channels belong to ADR-005 and that P32's watchdog is its router; P32 owns the router's runtime. If ADR-005 changes the router, D7 and SRV-16 change.
- **ADR-007 identity and keys (P35), `archive\.harness\P35-STATE.md:17, 35, 49, 98`:** assumes the authenticated session that sets the RLS tenant id (D5); the server's attestation check, per-household Merkle log with an Ed25519 server key, and daily revocation fetch are said to be hosted by "the server ADR" (this one). See O-1; SRV-26 to SRV-29 carry them (orchestrator's ruling).
- **ADR-003 offline maps (P31), `archive\.harness\P31-STATE.md:63`:** uses this ADR's relay for the driver's live fix during a find session.
- **P38 (sensor method, UR-22):** its upload size can change D3 and D14.
- **ADR-006 money movement (P34) and P36 module architecture:** the server's modules and rails; no server change assumed beyond module room (SRV-25).

## 8. Open risks (device claims are open risks, never conclusions: `docs\orchestration\ORCHESTRATION.md:159`)

Carried from `archive\.harness\P32-STATE.md:172-184`, plus the writer's findings:

- **R-1 Capacity unmeasured.** No figure for one host's goodput; D14 is an estimate (inferred). Settled by: the build-phase load test (SRV-22).
- **R-2 Hosting choice** (learning gap): providers, prices, latency to Pakistan, VPS against dedicated, data location. Constraint: PRV-023 says any relay or server is hosted in Pakistan.
  Ruling (orchestrator, 2026-12-05, on the user's delegation): hosting location stays open; P09 lists the options and the user chooses (O-2).
- **R-3 Host operations** (learning gap): service-manager hardening, reverse proxy and TLS choice, OS patching.
- **R-4 Monitoring tooling** (learning gap): the USE method, Prometheus practice and the `tracing` crate were not read; D13 rests on SRE principles.
- **R-5 Connection pooling** (learning gap): PgBouncer pool modes and `SET LOCAL` RLS under transaction pooling were not read; R1 uses the in-process pool only.
- **R-6 Traffic sources** for UR-24 in Pakistan's cities were not studied.
- **R-7 Sensor data volume** (UR-22) depends on P38; D3 and D14 may change.
- **R-8 Notification delivery** belongs to ADR-005; D7 assumes it exists.
- **R-9 Single host:** a single point of failure; the SLO and RTO accept it.
- **R-10 PostgreSQL settings** (`recovery_target_*`, autovacuum thresholds) were not read ([8] marks them; record Gaps `:71`).
- **R-11 Device claims.** How many phones upload at once, battery and network cost of batching, and WebSocket survival on Android background limits are device behaviour: none is verified here; they are for the field test. D9's batch cadence (30-60 s) is itself unmeasured on phones.
- **R-12 Legal.** Hosting in Pakistan (PRV-023), storing NIC and licence images (PRV-020 says no CNIC unless a named workflow needs it), keeping location long term, and face-check photos on a server are legal risks whose certainty is low: Pakistan's law was not studied by P32 (`FACE-CHECKS.md:157` records the same gap for biometrics). Settled by: the privacy and law paper's open legal risks and a lawyer; not by this ADR.
- **R-13 Backup scope of files (settled by the orchestrator's ruling on O-5).** Backups cover the database and the files (D8, SRV-32). Residual, for the build and inferred: a backup copy of a face-check photo must not outlive the UR-4 deadline by the backup retention; how the copy follows the deletion is not decided here.
- **R-14 Retention of server-held records (settled by the orchestrator's ruling on O-5).** The server keeps records and files long term, except face-check photos (UR-4) (SRV-32). P32 gives no period; the figure on file is P30's 2 years on the server with a 2-3 year goal (`archive\.harness\P30-STATE.md:76`). Assumes it; if not: a retention row is added here.
- **R-15 Sizing basis.** D14 counts 20,000 active drivers; A7 counts 10,000-30,000 users in all, owners included (`product-timeline.md:83`). Assumes drivers are at most the user count; if not: the figure is conservative, not wrong (inferred).
- **R-16 One location-upload form (orchestrator's ruling on C2).** ADR-002 D5's sealed chunk (about 5 minutes or 300 samples) and this ADR's D3 batch rows (D14: one upload per 30-60 s) differ. P09 (architecture) sets one form across ADR-002 and ADR-004. Until then ADR-002's sealed 5-minute chunk is the upload and archive unit and the live position goes over D10's channel; D3's partitions, D9's batch cadence and D14's request-rate figure are provisional. **P09 task (superseded by OR-7: AD-8 fixed the form):** fix the single location-upload form and amend D3, D9 and D14 to match.

## 9. Check against the step-2 brief and the user's answers

Read: `archive\docs\plan\briefs\P32-step2.md:1-76` and `docs\plan\product-timeline.md:15-94`. Findings:

- **A1:** no server effect. **A2** (iPhone employer app): the relay and the API are plain HTTPS and WebSocket, usable from either platform (inferred). **A3, A4, A8, A9, A12:** no server decision depends on them except that A9 photos reach the server through UR-4 and UR-20 (see C4).
- **A5** ("the app holds and pays money") is narrowed by UR-14 and UR-18 (no gateway in R1, app records payments); SRV-25 matches the rulings.
- **A6** (opt-in anonymous league) is overridden by the no-league-in-R1 ruling; SRV-30 keeps room for the league relay (orchestrator's ruling on O-3).
- **A7** (data on phones; no big servers; no third-party cloud APIs; skip push if possible): D1 is two small machines; SRV-19 and SRV-18 are the two outside fetches, allowed by UR-15 and UR-24; D10 uses no push.
- **A10** (90-day trails, 2-year records, 2-3 year server goal): UR-8 overrides it for location only; D3's 3-month hot window is a minor proposal (UR-11).
- **X1** (no UI): satisfied; X2: sections 2 and 4; **X3:** section 11.
- **Brief §3** names domain maps and the P12/P13 reviews as inputs; P12's review is `archive\docs\product\reviews\P12-design-review-all.md`. The writer did not read it (UR-12: no review sessions; the writer's trace is by appendix id).
- **Brief §4 form** is followed: Status, Context, Options (at least three, with evidence by record number), Decision, Consequences, Requirements served, Dependencies, Open risks, Proposals, journal.
- **UR numbering note:** the list `UR-1..8` in `.harness\ORCHESTRATOR-STATE.md:18` has seven clauses for eight ids, so a clause's id cannot be fixed by counting. This ADR cites only UR-4 (face photos) and UR-8 (location) and names the others by content. **Ruled OR-11 (2026-12-05 20:30-20:32):** UR numbers are cited by DEFINITION section 1.2 only; its UR-3 is the deduction floor and its UR-4 is the 30-day face-photo deletion, so every "UR-3" for face photos in this file was corrected to UR-4.

## 10. Conflicts found (decisions left unchanged; the orchestrator's rulings follow each item)

Two kinds: **conflicts** (a source says the opposite) and **omissions** (a source asks for something no SRV row carries). Both were listed for the orchestrator, who ruled on each on 2026-12-05 on the user's delegation; each item ends with its ruling, and an edit a ruling caused is marked in the body.

**Conflicts** (7):

- **C1. Location on the server.** `docs\product\design\LOCATION-PRESENCE.md:253`: "The product server stores none of these in R1 (A7); the 2-3-year server goal of A10 is later and belongs to P09." Also `:225` MOV-036 "stored compactly on the driver's phone for 90 days and fetched by the employer on demand", `:242` ping retention "90 days", and `docs\product\design\PRIVACY.md:270` PRV-015 "trails at 90 days". D3 and SRV-04 put pings on the server long term. Follow UR-8 (it outranks the papers); the papers need an amendment.
  Ruling (orchestrator, 2026-12-05, on the user's delegation): the ADR stands. UR-4, UR-8, UR-9, UR-18, UR-20 and UR-25 are later than those lines and supersede them.
- **C2. Cadence and form of the location upload.** `archive\.harness\P30-STATE.md:66` (ADR-002 D5): "Sealed chunks upload to cheap object storage on our server (UR-8)", one chunk per "about 5 min or 300 samples" (`:58`). D3 stores pings as rows in monthly PostgreSQL partitions and D14 assumes "one batched upload per 30-60 s". Two forms and a 5-10x difference in request rate for the same data. Not settled here; ADR-002 and this ADR must agree before build. (Writer's count: 20,000 drivers at 300 s would be about 67 requests per second, inferred.)
  Ruling (orchestrator, 2026-12-05, on the user's delegation): P09 (architecture) sets one location-upload form across ADR-002 and ADR-004. Until then ADR-002's sealed 5-minute chunk is the upload and archive unit, and the live position goes over D10's channel. Carried as open risk R-16 and a P09 task. **Ruled OR-7 (2026-12-05 20:30-20:32):** P36 ruled the form (AD-8, conflict 3): the sealed chunk is the wire unit, uploaded in one batch every 30-60 s while on duty; D3, D9 and D14 amended.
- **C3. Per-household encryption keys.** `docs\product\design\PRIVACY.md:256` PRV-001: "Each household is an isolated data domain with its own encryption keys, and no read crosses households." D5 is a pooled database under RLS with no per-household keys; `archive\.harness\P35-STATE.md:60` gives "volume encryption, plus per-object encryption ... under server-held keys". Isolation by RLS holds; "own encryption keys" does not.
  Ruling (orchestrator, 2026-12-05, on the user's delegation): D5 stands. Per-household keys are not in R1 (PRV-001 is superseded by UR-9); encryption at rest stays.
- **C4. Images leaving the phone.** `docs\product\design\FACE-CHECKS.md:47`: "Images and templates never leave the phone; the one exception is the evidence photo (§2.7)"; `:287` (LT-1) lists upload as a conflict "Needs a decision: P08 or the user". `docs\product\design\FUEL-MILEAGE.md:301` FUEL-017: "photos are downscaled, kept on the employer phone and dropped from the driver phone after sync". D4 stores receipts, onboarding photos and face-check photos on the storage host. UR-4, UR-18 and UR-20 support server storage; the papers' text does not.
  Ruling (orchestrator, 2026-12-05, on the user's delegation): the ADR stands. UR-4, UR-8, UR-9, UR-18, UR-20 and UR-25 are later than those lines and supersede them.
- **C5. Evidence cannot be deleted.** `docs\product\design\WORKFLOW.md:141` WF-32: "Evidence cited by a flag cannot be deleted by either party." D4 and SRV-06 delete face-check photos 30 days after the flag closes (UR-4). UR-4 outranks; WF-32 names "P28 retention" as its dependency.
  Ruling (orchestrator, 2026-12-05, on the user's delegation): UR-4 wins for face-check photos. WF-32 holds for all other evidence.
- **C6. Append-only records against soft deletion.** `docs\product\design\WORKFLOW.md:110` WF-01: "no event is updated or deleted after it is written"; `docs\product\design\PAY-LEDGER.md:163` PAY-003: "Posted entries are never edited or deleted". D8 and SRV-10 add "soft deletion with a delay ... for user-facing records". The decision record does not say which records; if it means event rows, it contradicts WF-01 and PAY-003. Assumes the rule covers files and non-event rows only; if not: SRV-10 is removed for event tables.
  Ruling (orchestrator, 2026-12-05, on the user's delegation): fix. Records are never deleted (WF-01, PAY-003); corrections are new events (ADR-002 D2). SRV-10's soft deletion is limited to non-record data. Edited: D8 and SRV-10.
- **C7. Find-my-driver against "no locate now".** `docs\product\design\LOCATION-PRESENCE.md:191` MOV-002: "No location is collected while off duty, and no "locate now" function exists." and `PRIVACY.md:262` PRV-007: "Location is captured only between shift start and shift end." D10 and SRV-17 (UR-25) have the driver app send a fix every few seconds "during an active find"; D10 does not limit a find to on-duty time. UR-25 and UR-9 outrank the papers. Assumes a find runs on duty only; if not: MOV-002 and PRV-007 are amended by the user's ruling.
  Ruling (orchestrator, 2026-12-05, on the user's delegation): the ADR stands. UR-4, UR-8, UR-9, UR-18, UR-20 and UR-25 are later than those lines and supersede them. Find my driver is not limited to duty time (the assumption in the last sentence above is withdrawn; D10 edited).

**Omissions** (5, not contradictions):

- **O-1. Relay functions the integrity paper and ADR-007 put on the server.** `docs\product\design\INTEGRITY.md:182,187,189,192` (INT-02 attestation verifier, INT-07 head witness, INT-09 time anchors signed by the relay, INT-12 flag engine) and `archive\.harness\P35-STATE.md:98`: "The server ADR hosts the log, the attestation check and the daily revocation fetch." The SRV set has only the revocation fetch (SRV-19). No SRV row for the attestation verifier, the per-household Merkle log or signed tree heads, a server signing key and its storage, or the time anchor. `INTEGRITY.md:229` also says "The relay never holds records, only heads, anchors and attestation results", against ADR-002's per-household log.
  Ruling (orchestrator, 2026-12-05, on the user's delegation): fix. SRV-26 to SRV-29 added for the attestation verifier, the signed per-household log with the server signing key, the time anchor and the flag engine (INT-02, INT-07, INT-09, INT-12; ADR-007). **Ruled OR-1 and OR-7:** the server's flag engine (SRV-29, A4:153-156) is narrowed as AD-8 in ADR-009 says; the driver's phone makes evidence, not verdicts. **Ruled OR-12:** selfies, face-check photos and onboarding documents stay on our server (D4); the integrity crate does not own those files.
- **O-2. Hosting in Pakistan.** `docs\product\design\PRIVACY.md:278` PRV-023: "Any relay or server is hosted in Pakistan"; `archive\docs\plan\briefs\P32-step2.md:28`: "hosting near the launch country". D1 says "two different providers or locations" and names no country (R-2).
  Ruling (orchestrator, 2026-12-05, on the user's delegation): hosting location stays open. P09 lists the options, and the user chooses (R-2).
- **O-3. Room for the league relay.** `docs\product\design\REWARDS.md:185` RWD-17 (later): a weekly relay of handle and league value. The no-league-in-R1 ruling says "keep room"; SRV-25 lists the payment gateway, in-app call and chat, and profiles, but not the league.
  Ruling (orchestrator, 2026-12-05, on the user's delegation): fix. SRV-30 keeps room for the league relay (RWD-17).
- **O-4. Fuel price list.** `docs\product\design\FUEL-MILEAGE.md:302` FUEL-018: an official notified fuel-price list "that the employer or an operator updates"; no D6 job or table is named for it.
  Ruling (orchestrator, 2026-12-05, on the user's delegation): fix. The fuel-price list job (FUEL-018) is added under D6 and as SRV-31.
- **O-5. Server retention** of household records (R-14) and file backup scope (R-13).
  Ruling (orchestrator, 2026-12-05, on the user's delegation): fix. The server keeps records and files long term, except face-check photos (UR-4). Backups cover the database and the files. Edited: D8, SRV-32, R-13, R-14.

## 11. Proposals (X3: ruled on by the orchestrator, 2026-12-05)

The decision record holds no proposal that changes a requirement or an answer. Minor proposals P32 made under UR-11 (each a decision for planners; listed for the orchestrator's visibility): hot window of 3 months (D3); retention of 30 days, 90 days and 1 year (D8); soft-deletion delay of 30 days (D8); RTO of 4 h (D8); SLO of 99.5 % (D13). For the orchestrator to carry, from section 10:

- **P-1.** Amend LOCATION-PRESENCE (MOV-036, ping retention), PRIVACY (PRV-015, PRV-001) and FACE-CHECKS and FUEL-MILEAGE (image upload) text to match UR-8, UR-4, UR-18 and UR-20. Needed by P08 and P09.
  Ruling (orchestrator, 2026-12-05, on the user's delegation): no. The ADRs and the definition supersede the papers; the papers stay as history.
- **P-2.** Have ADR-002 and ADR-004 agree one location upload form before build (C2).
  Ruling (orchestrator, 2026-12-05, on the user's delegation): yes, via P09 as under C2 (R-16).
- **P-3.** Add SRV rows for the server's attestation verifier, per-household Merkle log and signing key, and time anchor, or assign them to ADR-007 or the architecture (O-1).
  Ruling (orchestrator, 2026-12-05, on the user's delegation): yes, as O-1 (SRV-26 to SRV-29).

## 12. Journal (decisions / ruled out / corrections)

- Decisions D1-D14 taken by P32 before this file (`archive\.harness\P32-STATE.md`); this writer changed none. Later edits to D6, D8, D10 and the SRV table are the orchestrator's rulings of 2026-12-05, marked in place.
- Ruled out by P32, with reasons in section 2: managed cloud services, several app nodes, Kubernetes, SQLite plus Litestream, PostgreSQL on a separate host in R1, database, table or schema per tenant, everything-in-PostgreSQL location data, a time-series database, blobs in PostgreSQL, a queue broker, outside cron, gRPC, GraphQL, polling, third-party realtime, warm standby in R1.
- Corrections by this writer: none to decisions. Section 9 checks the two inputs P32 did not read; section 10 lists seven conflicts and five omissions; section 8 adds R-12 to R-15.
- Not done: no helper started, no file but this one written, no commit, no review (UR-12).
- Orchestrator's rulings applied 2026-12-05: C1, C4, C7 ADR stands; C2 open risk R-16 and a P09 task; C3 D5 stands; C5 UR-4 wins for face-check photos; C6, O-1, O-3, O-4, O-5 fixed (D6, D8, D10, SRV-10, SRV-26 to SRV-32, R-13, R-14); O-2 left open; P-1 no, P-2 and P-3 yes.
- 20:35 (clock): rulings OR-1, OR-7, OR-11, OR-12 applied (D3, D4, D6, D9, D14, SRV-06, SRV-15, SRV-29, SRV-32, R-13, R-14, C2, C5, O-1; UR-3 corrected to UR-4 throughout). R-16 left standing as the record of the open form until ADR-009 AD-8 is read as final.

DONE 2026-12-05 20:17:57 +05:00
