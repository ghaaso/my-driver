# P32 decision record (small-footprint server; paper ADR-004-small-server.md)

Session f2859421, kind analyse

Written 2026-12-05 by the P32 learner in decision-record form (product-timeline §6.5.8). The window-ceiling hook refused all reads at 255 K, past its 250 K line, so **`docs\plan\briefs\P32-step2.md` §1-§2 and product-timeline §3.0 were NOT read**. The decisions rest on the learning record `docs\learning\P32-learning-record.md` (resource numbers [n] below) and on the orchestrator's step-2 message (rulings UR-1 to UR-27). Rulings outrank everything here. Requirement prefix `SRV-` is my choice: the §6.5.8 value list has no P32 entry.

## Decisions

**D1. Smallest server set for R1: one application host plus one storage host, at two different providers or locations.**
- The application host is one small Linux VM. It runs one Rust binary (tokio + axum) and PostgreSQL on the same machine.
- The storage host is a cheap large-disk machine. It holds backups, the WAL archive, archived location data and images (UR-8: "our own cheap-storage server").
- Rejected:
  - a managed cloud database or cloud object storage API: cost, and A7 "no third-party cloud APIs";
  - several app nodes behind a load balancer in R1: needs shared session/fan-out state, and the error budget does not need it yet [6 ch. 3];
  - Kubernetes: operational weight on a tiny team.
- Reason: one box keeps fan-out (D7), jobs (D6) and the database in-process or on-host. "Each task must protect itself" and shed load rather than scale out [6 ch. 21][15].
- Scale-out path, keep room: deployment stamps with a tenant-to-deployment map table, so households can move between stamps [18].
- Machine size is not chosen here. It needs a load test (no experiments now, decision 1).

**D2. Database: PostgreSQL, not SQLite.**
- Rejected: SQLite + Litestream [9][10]. It is simpler and one-file, but allows one writer at a time [9], has a ~1 s asynchronous loss window [10] and no row-level security.
- Reasons:
  - Continuous location uploads from many drivers (UR-7/UR-8), payments and confirmations give many concurrent writers. That is SQLite's own "use client/server" test [9].
  - PostgreSQL gives PITR [8], RLS for tenancy [8] and logical replication for upgrades [8].
- Rejected: PostgreSQL on a separate host in R1. It costs one more machine and a network hop. Keep room: move it when the CPU budget says so.

**D3. Location data: hot in PostgreSQL, cold on the storage host, kept long term (UR-8).**
- Location pings go into a time-partitioned table (one partition per month). Writes are batched: the client uploads batches, and the server uses multi-row inserts in one transaction.
- Partitions older than the hot window (proposal: 3 months, a minor proposal under UR-11) are exported as compressed files to the storage host, indexed by household/car/driver and month, then detached and dropped.
- Queries on old trips restore or scan the archived file on demand.
- Rejected:
  - everything in PostgreSQL forever: disk and vacuum cost on a small box [8];
  - a time-series database: one more system to run.
- Watch XID age and autovacuum on the ping table: it is the write-heaviest table [8].

**D4. Images and documents: files on the storage host, metadata in PostgreSQL.**
- Covers receipts (UR-18), NIC, licence, onboarding photos and selfie (UR-20), and face-check photos (UR-3).
- Each file is content-addressed (hash-named), compressed on the client before upload and size-limited at the edge (body limit [5]). Uploads use an idempotency key (D9).
- The DB row holds owner household, kind, hash, size, created time and a deletion deadline.
- A deletion job enforces UR-3 (face-check photos deleted 30 days after the flag closes) and logs each deletion.
- Rejected: blobs in PostgreSQL. They inflate base backups and WAL [8].

**D5. Tenancy: pooled, one database with shared tables keyed by household id, enforced twice.**
- First, application checks.
- Second, PostgreSQL RLS:
  - every tenant table has ENABLE and FORCE ROW LEVEL SECURITY;
  - the app connects as a non-owner role without BYPASSRLS;
  - the tenant id is set per transaction (`SET LOCAL`) from the authenticated session;
  - policies use only the row's own columns (sub-select policies race [8]);
  - USING plus WITH CHECK [8].
- The household (owner) is the tenant. A driver belongs to one or more households through an employment row (UR-21 owner first).
- Rejected:
  - database-per-tenant: tens of thousands of households is unmanageable [18];
  - table-per-tenant: an antipattern [18];
  - schema-per-tenant: the same migration problem at scale [18].
- Known costs:
  - unique and foreign-key checks bypass RLS (covert channel), so tenant-scoped unique keys must include the household id [8];
  - restoring one household means a side restore plus selective copy [18];
  - per-tenant metering of request counts and storage bytes, logged with the tenant id, to find noisy neighbours [18].
- Backups run with `row_security=off` under a backup role, so no rows are silently omitted [8].

**D6. One process, background work as tokio tasks plus a PostgreSQL job table.**
- Jobs:
  - the watchdog (UR-23);
  - traffic fetch (UR-24);
  - the daily revoked-keys list fetch (UR-15);
  - deletion deadlines (UR-3);
  - location archiving (D3);
  - restore tests (D8).
- Jobs are staged in the same transaction as the change that causes them, and drained after commit [14].
- Periodic jobs use deterministic jitter per job, not random [15], with timeouts and bounded retries.
- Blocking or CPU work (image checks, archive compression) goes to `spawn_blocking` or a dedicated thread, never the async workers [2].
- Rejected: a separate queue broker (another system to run), and cron outside the binary (no shared deadlines, metrics or shutdown).

**D7. Watchdog (UR-23): event-driven on ingest, plus a bounded periodic sweep.**
- Each incoming fact (location batch, flag, payment record, face-check result) is evaluated against the owner's rules in the request path's follow-up job, not inline in the handler.
- A sweep every few minutes catches absence-type conditions, such as no location for N minutes.
- Notifications are ranked by severity, deduplicated per condition and rate-limited per owner, so the owner is not flooded (UR-23).
- Delivery goes through the notification path of ADR-005 (P33's decision, not mine).
- Cost on a small box: proportional to ingest. The sweep is one indexed query per interval. It must stay inside its own concurrency budget, and load shedding drops sweep work before interactive requests [6 ch. 21 criticality].

**D8. Backups and disaster recovery: PITR plus logical dumps on the storage host, restore tested automatically.**
- Continuous WAL archiving to the storage host. `archive_timeout` is about 60 s, which gives RPO ≈ 1 minute. The archive command returns 0 only after a durable write and refuses to overwrite [8].
- `pg_basebackup` weekly, with incrementals optional later [8].
- A nightly `pg_dump -Fc` for cross-version and partial or per-tenant restores [8].
- Config files are backed up separately [8].
- Tiered retention (proposal): WAL and base backups 30 days, nightly dumps 90 days, monthly dumps 1 year [7].
- Soft deletion with a delay (proposal: 30 days) for user-facing records [7].
- The DR strategy is backup-and-restore with the host rebuilt from scripts (infrastructure as code) [16]. RTO target is hours (proposal: 4 h); RPO is about 1 min.
- A weekly automated restore of the latest backup to a scratch instance on the storage host runs integrity checks and emits a heartbeat; a missed heartbeat alerts [7].
- Rejected for R1: warm standby or a streaming replica (cost). Keep room for it: a replica is the first upgrade when the budget allows [16].
- Replication alone is never treated as a backup [7].

**D9. Protocol for mobile clients: HTTPS + JSON, additive evolution, idempotent writes.**
- One path version `/v1`. Changes within it are additive only (AIP-180 list) [12].
- Clients send an app-version header. The server supports the oldest app version still in use, and a minimum-version response tells too-old apps to update.
- Every mutating request carries an `Idempotency-Key`. Keys are stored per household with params, recovery point and response, and reaped after 72 h [14]. This covers payment records, receipts and confirmations (UR-18, UR-19).
- Edits of shared records use ETag + If-Match (412 on conflict) [20].
- Errors use `application/problem+json` with stable type URIs and a machine reason [20][12].
- Retry policy for clients: exponential backoff with jitter, retry only 503 or unavailable, and honour Retry-After [12][13][15][20].
- Clients upload location and sensor data in batches (UR-22 data volume follows P38's method).
- Rejected:
  - gRPC: phone toolchain weight and proxy friction;
  - GraphQL: unbounded query cost on a small box [15 "bounded work"].

**D10. Live "find my driver" relay (UR-25): WebSocket for the owner, batched HTTPS or WebSocket for the driver.**
- During an active find, the driver app sends position every few seconds.
- The server keeps one in-memory latest-value channel per car (tokio `watch`: no history, only the latest value [1]), fanned out to the owner's WebSocket.
- On reconnect the owner gets the current value. The protocol gives no resume or acks, so latest-value semantics are the design [19].
- Ping/pong keepalive, client reconnect with a random 0-5 s delay then exponential backoff [19], a cap on connections per household, and frame size limits [19].
- Origin is not trusted for mobile clients; authentication is in the handshake [19].
- Single node only. If stamps are added, the relay stays inside the stamp that owns the household.
- Rejected: polling (battery and request load), and a third-party realtime service (A7).

**D11. Traffic alerts (UR-24): the server fetches public sources on a schedule.**
- Fetches are jittered, with timeouts and a cache.
- Incidents are matched to a car's planned or habitual routes, and alerts go through the watchdog ranking (D7).
- A source outage is a soft dependency: alerts degrade, nothing else fails [15 health checks].
- Which public sources exist for Pakistan's cities was not studied (open risk).

**D12. Edge, process and release.**
- A reverse proxy terminates TLS in front of axum.
- The axum ServiceBuilder stack, outermost first: trace, request-id, catch-panic, HandleErrorLayer, timeout, body limit, concurrency limit with load shed (503 + Retry-After) [3][5][15]. axum ignores `poll_ready`, so shedding is explicit [3].
- Health: liveness, plus a local check (DB reachable, disk writable). Dependency checks only alert and never remove the host [15].
- Graceful shutdown on SIGTERM: CancellationToken, then TaskTracker, with a bounded drain [1][17]. WebSocket clients are closed with code 1001 [19].
- Builds are hermetic (pinned toolchain, `--locked`), with the build id embedded in the binary [7].
- Deploy by replacing the binary and restarting under the service manager. Rollback means starting the previous binary.
- DB migrations run as one-off processes shipped with the release, backward compatible with the previous binary (expand, then contract) [17][18].
- Format or protocol changes go in two phases (prepare, then activate) with a bake period [15].
- PostgreSQL minor upgrade: swap binaries. Major upgrade: `pg_upgrade --check`, then `--clone` or `--copy` in a maintenance window, never `--link` without a fresh backup [8].

**D13. Monitoring and SLO.**
- Measure the four golden signals per route, including error latency, as bucketed histograms [6].
- Page only on symptoms. Alert on: error rate, p99 latency, disk fullness forecast, WAL archive lag, restore-heartbeat miss, backup age, XID age [6][8].
- A black-box probe from the storage host [6].
- Logs go to stdout as structured events [17].
- SLO proposal (UR-11): 99.5 % monthly availability for the API, with error budget gating releases [6]. This fits one host without a standby.

**D14. Capacity planning: resource-based, by load test, before launch.**
- Capacity is stated in CPU and disk on the one host, not QPS [6].
- Before launch, one load test to the breaking point "and far beyond" checks that goodput stays flat under 2-10x load, using the edge shedding [15][6]. This is a build-phase test, not an experiment now.
- Planning figure only (an estimate): 20,000 active drivers × one batched upload per 30-60 s is about 330-670 requests/s with multi-row inserts. This is to be measured.

## Requirements in outline (R1 unless marked)

- SRV-01 One application host (Rust binary + PostgreSQL) and one storage host at a different provider or location.
- SRV-02 Every tenant table carries household id under RLS ENABLE + FORCE; the app role is non-owner without BYPASSRLS; the tenant is set per transaction.
- SRV-03 Tenant-scoped unique keys include household id.
- SRV-04 Location pings go into monthly partitions with batched inserts; partitions older than the hot window are archived compressed to the storage host and dropped.
- SRV-05 Images and documents are stored content-addressed on the storage host, with metadata and a deletion deadline in PostgreSQL.
- SRV-06 Face-check photos are deleted 30 days after the flag closes, and each deletion is logged (UR-3).
- SRV-07 Continuous WAL archiving (≈60 s), weekly base backup, nightly logical dump, tiered retention.
- SRV-08 A weekly automated restore test with a heartbeat alert.
- SRV-09 The host can be rebuilt from scripts; RTO ≤ 4 h and RPO ≤ 1 min (proposals).
- SRV-10 Soft deletion with a delay for user-facing records.
- SRV-11 `/v1` HTTPS JSON API with additive-only changes and an app-version header with a minimum-version response.
- SRV-12 Idempotency-Key on every mutating request, stored per household and reaped after 72 h.
- SRV-13 ETag/If-Match on edits of shared records; problem+json errors.
- SRV-14 Load shedding with 503 + Retry-After; timeout, body limit and concurrency limit at the edge.
- SRV-15 Background jobs are staged transactionally and run with deterministic jitter, timeouts and bounded retries.
- SRV-16 Watchdog: event-driven plus a periodic sweep, ranked, deduplicated and rate-limited per owner.
- SRV-17 Find-my-driver relay as a latest-value channel per car over WebSocket, with keepalive and reconnect backoff.
- SRV-18 Traffic sources fetched on a schedule as a soft dependency.
- SRV-19 Daily fetch of Google's public revoked-keys list (UR-15).
- SRV-20 Golden-signal metrics, symptom alerts, a black-box probe, and structured logs to stdout.
- SRV-21 Graceful shutdown with a bounded drain; two-phase format changes; expand/contract migrations.
- SRV-22 A load test to the breaking point before launch.
- SRV-23 (later) A streaming replica / warm standby.
- SRV-24 (later) Deployment stamps with a tenant-to-deployment map.
- SRV-25 (later) A payment gateway (UR-18), in-app calling and chat (UR-26), and the professional-network profiles (UR-27) need no server change now beyond module room.

## Open risks

- **Step-2 inputs unread.** P32-step2.md §1-§2 and product-timeline §3.0 were refused by the window hook. A decision may miss a constraint stated there. The successor must check every decision against them and report any fault in its closing message.
- **Hosting choice (learning gap).** Providers, prices, Pakistan latency, VPS vs dedicated, data location: not studied.
- **Host operations (learning gap).** Service-manager hardening, reverse-proxy/TLS choice, OS patching: not studied.
- **Monitoring tooling (learning gap).** USE method, Prometheus practice and the `tracing` crate were not read; D13 rests on SRE principles only.
- **Connection pooling (learning gap).** PgBouncer pool modes and the interaction of `SET LOCAL` RLS with transaction pooling were not read. R1 uses the in-process pool only.
- **Capacity unmeasured.** No figure for one host's goodput; D14's numbers are estimates.
- **Traffic data sources for UR-24** were not studied.
- **Sensor data volume (UR-22)** depends on P38's method; its upload size may change D3 and D14.
- **Notification delivery** belongs to ADR-005 (P33). D7 assumes it exists.
- **Single host.** The application host is a single point of failure. The SLO of 99.5 % and RTO of 4 h accept this for R1.
- **Exact PostgreSQL settings** (`recovery_target_*`, autovacuum thresholds) were not read [record Gaps].

## Next step

A successor writes `ADR-004-small-server.md` from this file and changes no decision.
