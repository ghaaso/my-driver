# P45-int-server: what the server side exposes today

Discovery only, read from code (verified-in-code unless marked). Paths relative to repo root. Extra files read beyond the brief's list: `crates\md-server\src\auth.rs`, `edge.rs`, `metrics.rs` (lines 150-168), `x_consent.rs`, `x_pay.rs`, `x_workflow.rs`, `x_fuel.rs`, `x_location.rs`, `crates\md-store-pg\src\rls.rs` and `pool.rs` (symbol ranges), `ops\README.md`, `ops\host\rebuild.sh`, `.harness\build-plan\md-x-server-archive.json` (one grep hit), the md-server tests named in section 8. `routes.rs` is 4136 lines; read in ranges 770-1360, 1405-1860, 2179-2325, 3560-3640, 3643-4136.

## 1. Entry points

- One binary: `md-server` (package `crates\md-server`, no `[[bin]]` table, so the bin is `src\main.rs`). `crates\md-server\Cargo.toml:1-5`. md-wire, md-relay, md-sync, md-push are libraries (`lib.rs` only, no `main.rs`).
- Start: `crates\md-server\src\main.rs:12-15` — `#[tokio::main] async fn main()`: `init_logging()?` (JSON logs to stdout, `edge.rs:130-132`), `ServerConfig::from_env()?`, `build_server(cfg).await?` (`main.rs:17`), bind `TcpListener` on `cfg.listen` (`main.rs:19`), serve via `edge::serve` with graceful shutdown on SIGTERM or Ctrl-C and `DRAIN` = 30 s (`main.rs:34-45`, `routes.rs:4135`). `main.rs:36` uses `tokio::signal::unix` (unix-only SIGTERM).
- Second listener: metrics, `GET /metrics` only, on `MD_METRICS_ADDR` (default `127.0.0.1:9464`, `routes.rs:3817-3818`), not in the public router (`main.rs:22`, `metrics.rs:158-168`). Must differ from `MD_LISTEN_ADDR` (`routes.rs:3821`).
- TLS: none in code. Plain `TcpListener` + `axum::serve` (`main.rs:19,45`; `edge.rs:104-109`). grep `tls|rustls` in `md-server\src` finds only `rustls::crypto::ring::default_provider().install_default()` for outbound clients (`feeds.rs:85`, `jobs.rs:253`, `routes.rs:683`). Outbound URLs must be `https` or loopback `http` (`routes.rs:3770-3783`). Inbound TLS is therefore left to a front proxy (inferred; no proxy config in repo).
- Config, all read from environment through `ServerConfig::from_lookup` (`routes.rs:3796-3916`; doc comment 3791-3795). Secrets by file path, 64 hex digits (`key_file`, 3760).

| Variable | Required | Default / rule | Line |
|---|---|---|---|
| `MD_DATABASE_URL` | yes | PostgreSQL URL | 3803 |
| `MD_SIGNING_KEY_FILE` | yes | file of 64 hex (Ed25519 seed) | 3804 |
| `MD_ARCHIVE_URL` | yes | https or loopback http | 3805-3806 |
| `MD_ARCHIVE_KEY_FILE` | yes | 64 hex; must differ from signing key | 3807-3813 |
| `MD_LISTEN_ADDR` | yes | `ip:port` (no default) | 3814-3816 |
| `MD_METRICS_ADDR` | no | `127.0.0.1:9464` | 3817 |
| `MD_MIN_APP_VERSION` | no | `0.0.0` | 3906 |
| `MD_DB_POOL` | no | 16; range 1-256 | 3824-3831 |
| `MD_REVOCATION_URL` | no | job off if unset | 3832 |
| `MD_FUEL_PRICES_URL`, `MD_TRAFFIC_URL` | no | each feed job off if unset | 3837-3843, 4111-4124 |
| `MD_ATTEST_ROOTS_FILE`, `MD_ATTEST_PACKAGE`, `MD_ATTEST_CERT_SHA256` | all or none | attestation off if none | 3844-3882 |
| `MD_FCM_URL`+`MD_FCM_PROJECT`+`MD_FCM_BEARER_FILE`; `MD_APNS_URL`+`MD_APNS_TOPIC`+`MD_APNS_BEARER_FILE` | all three or none | push off if none | 3883-3913 |

- Not env-configurable: edge limits `EdgeConfig::default()` — timeout 15 s, body 8 MiB, 512 in flight, retry-after 1 s (`edge.rs:31-35`; `routes.rs:3914`).
- No CLI flags and no config file besides the key files (no `clap`/`args` in `main.rs`).
- Background jobs started by `build_server`: token purge, flag sweep, media sweep, relay expiry, optional revocation refresh, optional fuel and traffic feeds (`routes.rs:4097-4124`).

## 2. Routes

Route list as authored in `crates\md-wire\src\routes.rs:62-175` (29 entries) vs router in `crates\md-server\src\routes.rs:1106-1138`. All paths are under `/v1` except `/healthz` and `/metrics`. Auth column: "bearer" = `Authorization: Bearer <access token>`, then `resolve_caller` (token must belong to the household of the session, `routes.rs:1089-1103`). Mutating = any non-GET requires header `Idempotency-Key` 1-128 printable ASCII chars, else 400 (`routes.rs:1075-1086`). `{household_id}`, `{device_id}`, `{car_id}`, `{content_id}`: lower-case hex (32 for ids, 64 for content).

| Method | Path | Request | Response | Auth / role | Handler |
|---|---|---|---|---|---|
| GET | `/healthz` | none | text `ok` | none, outside limits | `edge.rs:104` |
| GET | `/metrics` (separate port) | none | Prometheus text | none, loopback default | `metrics.rs:158-168` |
| GET | `/v1/min-version` | none | `MinVersionResponse` | none (public) | `routes.rs:1070` |
| POST | `/v1/enrol/owner` | `EnrolOwnerRequest` | `SessionTokens` | none (passkey+nonce proof) | `routes.rs:1661` |
| POST | `/v1/enrol/driver` | `EnrolDriverRequest` | `SessionTokens` | none (invite code) | `routes.rs:1731` |
| POST | `/v1/auth/nonce` | empty | `NonceResponse` | none | `routes.rs:1778` |
| POST | `/v1/auth/refresh` | `RefreshRequest` + refresh token as Bearer | `SessionTokens` | refresh token + device signature | `routes.rs:1785` |
| POST | `/v1/households/{h}/invites` | empty | `InviteResponse` | bearer, owner | `routes.rs:1822` |
| POST | `/v1/households/{h}/records` | `UploadRequest` | `UploadResponse` | bearer, own household, device uploads only its own chain (any role) | `routes.rs:898` |
| GET | `/v1/households/{h}/records?cursor=&seen_head=` | none | `PullResponse` | bearer, owner only | `routes.rs:935` |
| GET | `/v1/households/{h}/tree-head` | none | `TreeHeadDto` | bearer, owner | `routes.rs:961` |
| GET | `/v1/households/{h}/sync-status` | none | `SyncStatusResponse` | bearer, owner | `routes.rs:968` |
| POST | `/v1/households/{h}/chunks` | `ChunkUploadRequest` | `ChunkUploadResponse` | bearer, driver | `routes.rs:981` |
| GET | `/v1/households/{h}/outbox` | none | `OutboxResponse` | bearer, any role, own outbox | `routes.rs:1002` |
| POST | `/v1/households/{h}/outbox/ack` | `AckRequest` | `{}` | bearer, any role | `routes.rs:1008` |
| PUT | `/v1/devices/{d}/push-token` | `PushTokenRequest` | `{}` | bearer, own device | `routes.rs:1015` |
| DELETE | `/v1/devices/{d}` | `RevokeDeviceRequest` | `{}` | bearer, owner | `routes.rs:1029` |
| GET | `/v1/households/{h}/cars/{c}/fix` | none | `FixDto` (404 if none) | bearer, owner | `routes.rs:1054` |
| POST | `.../cars/{c}/fix` | `FixDto` | `{}` | bearer, driver | `routes.rs:1276` |
| POST | `.../cars/{c}/duty` | `DutyRequest` | `{}` | bearer, driver | `routes.rs:1291` |
| POST | `.../cars/{c}/find` | none | `{}` | bearer, owner | `routes.rs:1302` |
| POST | `.../cars/{c}/find/close` | none | `{}` | bearer, owner | `routes.rs:1310` |
| GET (WebSocket) | `.../cars/{c}/live` | upgrade | text frames: `FixDto` JSON or `null` | bearer, owner; 429 over per-household cap; `Origin` not checked | `routes.rs:1320-1336` (frames 1339-1342) |
| POST | `/v1/households/{h}/waivers` | `WaiverRequest` | `{}` | bearer, owner | `routes.rs:2266` |
| POST | `/v1/households/{h}/anchors` | `AnchorRequest` | `AnchorResponse` | bearer, own household | `routes.rs:2291` |
| GET | `/v1/fuel-prices` | none | `FuelPricesResponse` (404 until fetched) | bearer, any | `routes.rs:1066` |
| POST | `/v1/households/{h}/media` | `MediaUploadRequest` | `MediaUploadResponse` | bearer, owner or driver | `routes.rs:3583` |
| GET | `/v1/households/{h}/media/{content_id}` | none | `MediaResponse` | bearer, owner or driver | `routes.rs:3599` |
| GET | `/v1/households/{h}/pay-book` | none | `{"records":[base64 envelope]}`; 409 `pay-book-chain-broken` | bearer, owner or driver | `x_pay.rs:108` |
| GET | `/v1/households/{h}/fuel-stations` | none | `{"stations":[{place,name,lat_e7,lon_e7,radius_m}]}` | bearer, any role of household | `x_fuel.rs:119` |
| GET | `/v1/households/{h}/workflow` | none | owner: `WorkflowView`; driver: `{"records":[base64]}`; other role 403 | bearer | `x_workflow.rs:~170` (fn `workflow`) |
| GET | `/v1/households/{h}/consent-flags` | none | `{"flags":[{record,driver,purpose,at_ms,capture_until_duty_end}]}` | bearer, owner | `x_consent.rs:52` |
| GET | `/v1/households/{h}/exports/driver` | none | `{json,csv,summary}` | bearer, driver (own records) | `x_consent.rs:70` |
| GET | `/v1/households/{h}/exports/household` | none | `{json,csv,summary}` | bearer, owner | `x_consent.rs:78` |
| GET | `/v1/households/{h}/breaches` | none | `{"breaches":[{detected_at_ms,notify_by_ms,notified_at_ms,notified_in_time,overdue}]}` | bearer, owner | `x_consent.rs:86` |

Notes:
- The seven routes after `media` in the table (pay-book, fuel-stations, workflow, 4 consent routes) are registered at `routes.rs:1124-1127` and `x_consent.rs:112-117`; they are NOT in `md-wire\src\routes.rs` `ROUTES` (which lists 29 entries, none of these) — a fact, the two lists differ.
- Router layering for `authed`: `require_bearer` -> `resolve_caller` -> `require_idempotency_key` -> `idem::replay` (`routes.rs:1128-1131`). The relay (`live`) routes have the same bearer/caller/idempotency layers but no replay store (`routes.rs:1241-1254`, doc 1140-1144).
- Role names in the directory: `owner`, `delegate`, `driver` (`routes.rs:564-566`). A delegate has no route access except `outbox`, `outbox/ack`, `push-token`, `anchors`, `fuel-prices`, `fuel-stations`, `workflow` (403 inside), i.e. only own-household checks.
- Edge stack wraps everything (metrics, trace, `x-request-id`, catch-panic, 15 s timeout, 8 MiB body limit, global concurrency 512 with load shed 503 + `Retry-After`): `edge.rs:80-102`. Per-route body caps: `live` 512 B (`routes.rs:1183`), media `codec::MAX_BODY_BYTES` 8 MiB (`1119`).

## 3. Wire format

- JSON everywhere (serde); content type `application/json` for success, `application/problem+json` for errors. Header: `crates\md-wire\src\dto.rs:1-4` — "JSON request and response bodies ... Ids are lower-case hex strings, binary values are standard base64, money is integer minor units ... No struct denies unknown fields: `/v1` changes are additive." No CBOR or protobuf on the HTTP surface, except each record inside is canonical CBOR in base64 (`dto.rs:108`, `codec.rs:182-198`: `record_from_wire` refuses a non-canonical re-encoding).
- Versioning: path prefix `/v1`; `App-Version` header name defined (`md-wire\src\routes.rs:34`) but grep `App-Version|APP_VERSION_HEADER` in `crates\md-server\src` finds nothing: the server does not read it. `GET /v1/min-version` returns `{"min_app_version": "<MD_MIN_APP_VERSION>"}` (`routes.rs:1070-1072`).
- Limits (`codec.rs:19-28`): body 8 MiB, JSON depth 32, record 64 KiB decoded, 1000 records per page/upload, signature 128 bytes.
- Error body (what the server really emits): `{"type":"urn:my-driver:problem:<slug>","title":...,"status":N}` (`edge.rs:45-53`). `md-wire\src\problem.rs:10-19` defines a `Problem` with `detail` and `instance` too and `type` `about:blank`; the server's `problem()` does not send `detail`/`instance` (two shapes in the code). 401 carries `WWW-Authenticate: Bearer` (`auth.rs:126`).
- Key DTOs (`dto.rs`):
  - `UploadRequest {device_id: hex32, first_seq: u64 (>=1), records: [base64 CBOR envelope], seen_head?: TreeHeadDto}` (`dto.rs:116-122`; contiguity rule `codec.rs:213-231`: records must be of that device and consecutive from `first_seq`).
  - `UploadResponse {accepted: u32, next_seq: u64, tree_head: TreeHeadDto, consistency_proof?: [hex64]}` (`dto.rs:130-136`).
  - Pull: `GET .../records?cursor=<u64 text>&seen_head=<URL-encoded TreeHeadDto JSON>` (`routes.rs:928-933`); `PullResponse {records: [base64 CBOR], next_cursor: string, more: bool, tree_head?, consistency_proof?}` (`dto.rs:146-154`). Cursor is a plain integer, `0` when absent (`routes.rs:938-941`); `next_cursor` is `page.last.to_string()` (`routes.rs:958`).
  - `TreeHeadDto {size: u64, root: hex, signature: base64}` (`dto.rs:158-162`).
  - `SyncStatusResponse {devices: [{device_id, last_upload_ms?: i64}]}` (`dto.rs:166-175`).
  - `OutboxResponse {notices: [{seq: u64, tier: string, body: string}]}`, `AckRequest {up_to_seq}` (`dto.rs:194-210`).
  - `SessionTokens {access_token, refresh_token, expires_in_s: u32, household_id: hex32}` (`dto.rs:77-82`).
  - `FixDto {lat_microdeg: i32, lon_microdeg: i32, accuracy_m: u32, at_ms: i64}` (`dto.rs:233-238`).
  - `MediaUploadRequest {kind: selfie|document|fuel_photo|face_check_photo, bytes: base64 (<=5 MiB), record_device_id?, record_seq?}`; `MediaResponse {kind, bytes}` (`dto.rs:299-319`).
  - `FuelPricesResponse {fetched_at_ms, prices:[{fuel_type, effective_from_ms, per_litre_paise}]}` (`dto.rs:281-292`).
  - `WaiverRequest {instance_id, step?: u32, reason}`; `AnchorRequest {chain_head: base64 32B}`; `AnchorResponse {chain_head, server_time_ms, radius_ms, signature}` (`dto.rs:257-276`).
  - `WorkflowView {templates:[{template,version,title,steps}], answers:[{instance,step,kind,value}], finished:[{instance,status}], errands:[{errand,state,reason?}], skipped}` (`x_workflow.rs:29-62`; `Serialize` only, not in md-wire).
- Upload extra refusals beyond shape: 409 `errand-transition-refused`, 409 `final-pay-mismatch`, 409 `witness-split-view` (`routes.rs:881-882,832`).
- md-sync (`crates\md-sync\src\message.rs:1-40`) has a different binary `Upload` message (`device_id u128 BE | seq u64 BE | len u32 | payload`, max 64 KiB) used by md-core, not by md-server (md-server `Cargo.toml` has no md-sync dependency; md-sync is depended on by md-core, `crates\md-core\Cargo.toml:14`).

## 4. Sign-in and auth

- Token model: random 32-byte URL-safe base64 access token (TTL 900 s, `routes.rs:1442`) and refresh token (30 days, `routes.rs:1443`); only SHA-256 hashes are stored (`auth.rs:38-40`, `routes.rs:1636-1646`). Bearer header only; no cookies, no sessions in a cookie sense (grep `cookie` in `md-server\src` finds none).
- Per request: `require_bearer` looks up the token (fixed tokens, in-memory issued tokens, then the stored token row after a restart), constant-time compare (`auth.rs:80-130`), 401 `unauthorized` otherwise. Then `resolve_caller` maps token -> `Caller{household, device, role}` from PostgreSQL and insists the household equals the session's (`routes.rs:1089-1103`, `PgDirectory::caller_at` `routes.rs:577-589`). Handlers then compare path household with the caller's (`own_household`, `routes.rs:774-777`) and role (`owner_household` 780-783, per-handler checks).
- Owner enrolment `POST /v1/enrol/owner` (`routes.rs:1661-1700`): client first calls `POST /v1/auth/nonce` (`1778`; nonce single-use, 5 min, cap 10 000, `1444-1446`). Body: `device_id` hex32, `device_public_key` (base64 SEC1 P-256), `passkey_credential` (JSON text `{credential_id, public_key, recovery_codes[], nonce, assertion}`; assertion = passkey signature over raw nonce, checked by `md_identity::passkey::OwnerAccount`), optional `attestation` JSON `{nonce, chain[]}` (`dto.rs:44-59`). Server creates a random household id, enrols the device as `owner`, stores the passkey, returns tokens. No existing household is required: any caller with a valid passkey assertion creates a new household (inferred from `routes.rs:1677`).
- Driver enrolment `POST /v1/enrol/driver` (`routes.rs:1731-1776`): `invite_code` = QR text `mdinv1.<household hex>.<code>`; invite made by owner via `POST .../invites` (`1822-1834`; 10-minute life, one live invite per household, 5 wrong tries; `1451`, `1702-1711`).
- Attestation is evidence only, never a gate (`routes.rs:1473`, `1545-1571`); a failed driver attestation queues an owner notice (`1715-1729`).
- Refresh `POST /v1/auth/refresh` (`routes.rs:1785-1819`): body `{device_id, nonce, signature}` with the refresh token as Bearer; signature is the device key's P-256 signature over the raw nonce; refresh token is single use; all refusals are one 401 `refresh-refused`.
- Records are signed by the device key (P-256 on envelopes; `Envelope::verify`); server signs tree heads and anchors with Ed25519 (`signing.rs`, `routes.rs:4047,4054`). A browser UI with no device key has no way in today except a token obtained through enrolment; there is no password, OAuth or delegate-login route (grep: no such route).
- A WebSocket authenticates with the same `Authorization: Bearer` header at handshake (`routes.rs:1318-1319`, test `x_server_relay.rs:151-155`); browsers cannot set that header on `WebSocket` (inferred, not in code); there is no query-token alternative in the router.

## 5. Data a client can read back

- Household data reads: (a) the raw log: `GET .../records` returns base64 canonical-CBOR envelopes in sequence order with a cursor, owner only (`routes.rs:935-959`); payloads are CBOR inside the envelope, so a client must decode CBOR and know record tags (`md-records`). (b) A few server-built projections already exist as JSON:
  - `workflow` (owner: templates, answers, finished, errands; `x_workflow.rs`),
  - `consent-flags`, `breaches`, `exports/household` (JSON/CSV/summary text) (`x_consent.rs`),
  - `fuel-stations` (`x_fuel.rs`),
  - `pay-book` (records only, base64 envelopes, not a view) (`x_pay.rs:108-135`),
  - `sync-status` (last upload time per device), `tree-head`, `outbox` notices (tier + body text), `cars/{c}/fix` and WebSocket `live`, `fuel-prices`, media bytes by content id.
- Flags: there is no route that lists flags. Server flag pass results go to owner devices as outbox notices (`routes.rs` doc 2312-2322: "Results are notices to owner devices only: never a record in the household log"); `consent-flags` is a different thing (monitoring withdrawals).
- Ledger, attendance, evidence, feeds, shift plans, face checks: no read route of their own; evidence is read server-side for flags (`routes.rs:2970-3125`) and not served. Traffic feed: a job writes to `api.feeds` (`feeds.rs`); no traffic read route exists in `routes.rs:1109-1127`.
- No route is a screen view. Apart from `workflow` and the consent set, responses are records for a phone to apply (the pull is "the household log after a cursor") or small status objects. Aggregated owner screens (today board, attendance, fuel, ledger) have no server-built JSON today (absence checked in the route table, section 2).

## 6. CORS, static files, browser-facing features

- grep (`cors|Cors|ServeDir|Access-Control|static|html|cookie|Origin`, case-insensitive) over `crates\md-server\src\*.rs`: no CORS layer, no `tower_http::cors`, no `ServeDir`/static serving, no HTML, no `Access-Control-*` header, no cookie. `tower-http` is used only for catch-panic, limit, request-id, trace (`edge.rs:19-24`). Only hit on origin: "`Origin` is not looked at" at `routes.rs:1319`. (Other grep hits were Rust `'static`.)
- Consequence (inferred): a page served from a different origin than the API would be blocked by browser CORS preflight; `Idempotency-Key` and `Authorization` are non-simple headers. The server answers no `OPTIONS` (no handler or layer for it found).
- No TLS, no HTTP/2 setup beyond axum defaults, no gzip layer.

## 7. Storage and runtime needs

- PostgreSQL via `md-store-pg` (`deadpool-postgres`, `NoTls`): `crates\md-store-pg\src\pool.rs:26-31`. md-server depends on `md-store-pg`, not `md-store-sqlite` (`Cargo.toml:37`; grep: no sqlite in md-server `Cargo.toml`). SQLite schema table exists only as a version list for phone files (`crates\md-wire\src\sqlite_schema.rs`).
- Migrations: Rust consts, run at start: `md_store_pg::rls::migrate` (`rls.rs:244-260`, `MIGRATIONS` from number 1000, table `md_schema_migrations`, advisory lock 7001000), then `idem::migrate_edge` (`routes.rs:2001`), then `media::migrate_media` (`routes.rs:3333`) (`routes.rs:4025-4027`). Number ranges: md-store-pg 1000-1999 (18 used), md-server-edge 2000-2999 (5), md-relay 3000.. (0), md-push 4000.. (0), md-archive 5000.. (1) (`crates\md-wire\src\pg_migrations.rs:28-57`). There is no `migrations\` directory; SQL is in source.
- Row level security: queries run `SET LOCAL ROLE md_app` with `app.household_id` set per transaction (`rls.rs:20-23,231,268-269`); startup refuses an app role that is a superuser or has BYPASSRLS (`routes.rs:3958-3980`, called at 4028). The migration creates `md_app` as NOLOGIN (`rls.rs:44-46`); the connecting database role must be the table owner (`ops\host\rebuild.sh:5` comment, "the migrations run when md-server starts, as the table owner (MD_OWNER_ROLE)").
- Archive: encrypted object store over HTTP (`md_archive::objects::HttpBackend`, `routes.rs:4032-4038`), per-household keys derived from the master key file (`routes.rs:3919-3931`). Server needs an HTTP archive endpoint reachable at `MD_ARCHIVE_URL` at start only for building the client (tests use `http://127.0.0.1:9`, `x_server_main.rs:50`).
- Environment file: the template written by `ops\host\rebuild.sh:61-84` (names only; required five + optional list). The file `.harness\md-driver-pg.env` named in the brief and in `.harness\build-plan\*.json` does not exist in the repo checkout (`ls .harness` shows no `.env` file; git-untracked/not present) — tests read `MD_PG_URL` from the process environment (`x_server_signin.rs:32-34`).
- Ops scripts by path: `ops\README.md`, `ops\host\rebuild.sh`, `ops\postgres\archive.conf`, `ops\backup\` (base-backup.sh, nightly-dump.sh, prune.sh, archive-files.sh), `ops\restore\` (restore.sh, weekly-drill.sh), `ops\monitoring\probe.sh` (polls `GET /v1/min-version`) and `alerts.yml`, `ops\lib\nopass.sh`. Test of the scripts: `crates\md-server\tests\it\x_ops_scripts.rs`.

## 8. Tests that run the server end to end

Test crate: `crates\md-server\tests\it\main.rs` (one `mod` per file, 25 files). Most tests drive the axum `Router` in-process with `tower::ServiceExt::oneshot`; a few bind a real socket. PostgreSQL tests are `#[ignore = "needs MD_PG_URL"]`, run with `-- --include-ignored`, DB URL from env `MD_PG_URL`.

| Pattern | Where | How it starts |
|---|---|---|
| Full app from env-like config, in-process requests | `tests\it\x_server_main.rs:118-153` (`server_main_inv_001`) | `build_server(ServerConfig::from_lookup(&map))` with 5 required vars in a `HashMap` (`x_server_main.rs:41-57`: temp key files, archive `http://127.0.0.1:9`, listen `127.0.0.1:0`), then `server.app.clone().oneshot(Request)`; token issued with `PgDirectory::issue_token`, device enrolled with `store.enrol_device`; ends `server.stop_jobs()` |
| Same, load test | `tests\it\x_load.rs:225-245` | `build_server` then workers |
| Router with sign-in, fake clock | `tests\it\x_server_signin.rs:71-93` (`boot`) | `connect(&url,8)`, `migrate`, `Api::with_state(...)`, `Sessions::default().with_sign_in(...)`, `router(api, sessions)`; calls via `oneshot` (`x_server_signin.rs:95-104`) |
| Real TCP + WebSocket | `tests\it\x_server_relay.rs:112-155` | `TcpListener::bind("127.0.0.1:0")`, `tokio::spawn(axum::serve(listener, app))`, client `tokio_tungstenite::connect_async` with a Bearer header |
| Real TCP, edge stack | `tests\it\x_server_harden.rs:422-424`; `tests\it\x_server_metrics.rs:191-193`; `tests\it\server_edge.rs:254-257` (serve + cancel token) | same bind + spawn |
| Fake upstream HTTP stubs | `x_server_archive.rs:196,291`; `x_server_feeds.rs:155-158` | local `axum::serve` stubs for archive, push, feed |

No test runs the compiled `md-server` binary as a child process and talks to it over a socket (grep: `build_server(` and `axum::serve(` only; no `Command`/`spawn` of the binary in the files checked). Endpoint-by-endpoint tests exist per area (`server_api.rs`, `x_server_*.rs`, `x_core_*.rs`).

## 9. Unfinished markers

- `todo!`, `unimplemented!`, `TODO`, `FIXME`: none in `crates\md-server\src`, `md-wire\src`, `md-relay\src`, `md-sync\src`, `md-push\src` (grep run over all five).
- Documented shortcuts (comment `shortcut:`):
  - `auth.rs:23` timing leak on length; `auth.rs:49` linear scan of issued tokens.
  - `jobs.rs:127` job done-state in memory only.
  - `routes.rs:613` revoked device keeps role (no revocation time stored); `2646` full-log walk per flag pass; `2709` flag watchdog state in memory, forgotten on restart; `3102` one notice for the first driver device only.
  - `x_location.rs:99` a driver device that never uploaded gets no notice.
  - `md-sync\src\retry.rs:5` retry has no jitter.
  - `md-push\src\fcm.rs:4` "bearer tokens ... are minted by the caller ... real HTTP/2 transport is the caller's `HttpTransport`; upgrade when the server wires push" (the server does wire an FCM/APNs endpoint with bearer read from a file, `routes.rs:3991-4002`).
- Not present (absences, not markers): no owner-screen view routes (section 5), no CORS/static (section 6), no TLS (section 1), `App-Version` header unused (section 3), `.harness\md-driver-pg.env` missing (section 7).

DONE 2026-12-08 22:28
