# P45b-server: server-side facts (discovery only; all verified-in-code unless marked)

## 1. Storage service at MD_ARCHIVE_URL

Client: `HttpBackend`, `crates/md-archive/src/objects.rs:254-343`. Wire contract doc-comment `objects.rs:250-253`: "`PUT|GET|DELETE {base}/objects/{household hex}/{id hex}` with the sealed bytes as the body and the plain metadata in `x-kind`, `x-created` and `x-delete-after` (milliseconds, absent when none); `GET {base}/expired?now=<ms>` answers one `{household hex} {id hex} {kind}` line per object; an unknown object is a 404."

Requests (all HTTP/1.1 via reqwest; no auth header, no signing, no bearer anywhere in HttpBackend):
- URL: `objects.rs:284` — `format!("{}/objects/{:032x}/{}", self.base, household.as_u128(), hex(&id.0))` (household = 32 lowercase hex digits; id = 64 lowercase hex = SHA-256; base has trailing `/` trimmed, `objects.rs:280`).
- PUT `objects.rs:289-300`: body = sealed bytes; headers `x-kind` (u8 code as number, `objects.rs:293`), `x-created` (unix ms, `:294`), `x-delete-after` (unix ms, only if set, `:295-297`). Success = any 2xx (`:299` `resp.status().is_success()`); anything else or a transport error = `BackendError::Unavailable`. No retry in the client.
- GET one object `objects.rs:302-316`: 404 = missing (`Ok(None)`, `:304-306`); other non-2xx = Unavailable (`:307-309`); on 2xx the RESPONSE must carry `x-kind` (code known to `ObjectKind::from_code`), `x-created` (required), optional `x-delete-after`, else `BadResponse` (`:310-313`); body = sealed bytes.
- GET `/expired?now=<ms>` `objects.rs:318-336`: 2xx text; one line per object `<household hex> <id hex 64> <kind number>` separated by single spaces (`:328-331`); blank lines skipped; any bad line = `BadResponse`. Non-2xx = Unavailable.
- DELETE `objects.rs:338-342`: 2xx or 404 = done ("Deleting what is already gone is done"), else Unavailable.
- Content addressing: `objects.rs:23` — `Self(Sha256::digest(bytes).into())`; `Archive::put` refuses if `ObjectId::of(bytes) != id` (`objects.rs:174`). Hash is over the plaintext for put (`:174`), but the chunk path names by hash of the sealed bytes: `routes.rs:156-157` — "Content-addressed: the name is the hash of the bytes" `let id = ObjectId::of(sealed);`.
- Archive::put flow (`objects.rs:166-193`): GET first (`:182`); if present and decrypts to same bytes = ack, else Conflict; then PUT, then GET back and compare (`:188-192`, `Unconfirmed` if differs). So the service must return exactly the stored sealed bytes and the same three metadata values it was given.
- Sealing: server encrypts before sending; storage sees only sealed bytes. Per-household key derived from `MD_ARCHIVE_KEY_FILE` master: `routes.rs:3919-3931` — "SHA-256 over a domain tag, the master and the household. The master never leaves the server; the storage host sees only sealed bytes." So MD_ARCHIVE_KEY_FILE is NOT auth and NOT signing of requests; it is the encryption master (key derivation), 64 hex, must differ from signing key (`routes.rs:3807-3813`).
- MD_ARCHIVE_URL validation: required, `check_url` (`routes.rs:3805-3806`); per HOME-HOSTING.md:59 https, or http only for loopback host (`routes.rs:3769-3783`).
- Client is built at start but opens no connection: `objects.rs:275-281`; wired `routes.rs:4032-4038` (`HttpBackend::new(archive_url)`, `Archive::new(backend, DerivedKeys(archive_master), ServerClock(..))`), `.with_archive(archive)` and media `routes.rs:4091`.
- Callers of the backend: `routes.rs:156-170` (chunk `store`: Conflict -> 409 `chunk-conflict`; any other archive error -> `UNAVAILABLE`), `routes.rs:3216-3250` (media put / get / delete: Conflict -> `KIND_CONFLICT`; other errors -> `UNAVAILABLE`; delete via `self.backend().delete`, comment "this retention rule's one removal (RL-17)"). `expired()`: no caller found in `routes.rs` (grep "expired" shows only unrelated hits at lines 85, 1511, 2162); nothing wired in server for it (verified by grep only in routes.rs, not other md-server files).
- Status treated as retry: none in client. Server turns any backend failure into 503: `routes.rs:744` — `const UNAVAILABLE: ApiError = ApiError(StatusCode::SERVICE_UNAVAILABLE, "unavailable", "Storage is unavailable, retry later");`

Routes that answer 503 when the storage service is down/absent:
- `POST /v1/households/{household_id}/chunks` — `routes.rs:1113`; handler stores via `api.archive.store` (`routes.rs:998`) -> `UNAVAILABLE` (`:163-164`).
- `POST /v1/households/{household_id}/media` — `routes.rs:1119` (put, `:3226-3227`).
- `GET /v1/households/{household_id}/media/{content_id}` — `routes.rs:1120` (get, `:3236-3237`).
- Media deletion job (`media::spawn_sweep`, `routes.rs:4099`, every 24 h `:3163`) also gets UNAVAILABLE on delete (`:3246-3247`); server still starts (HOME-HOSTING.md:10).
- Not storage-dependent: the other 503s are `edge.rs:75` (overload) and sign-in `routes.rs:1455`, anchors `routes.rs:2285, 2302` (edge/signer unset).

Test stubs of the service in the repo:
- `crates/md-archive/tests/it/x_archive.rs:50-140` — `fake_host()` + `serve()`: loopback TCP HTTP/1.1 stub storing `PUT` path -> (headers x-kind/x-created/x-delete-after, body); 200 on PUT/DELETE; GET `/objects/` 200 with the stored meta headers or 404; GET `/expired?now=` lines; else 400. Used by test `archive_inv_002` (`x_archive.rs:142`).
- Server tests point MD_ARCHIVE_URL at a dead address, no stub: `crates/md-server/tests/it/x_load.rs:229`, `x_server_main.rs:55`, `x_server_metrics.rs:125` — `"http://127.0.0.1:9"`.
- No real service in the repo (HOME-HOSTING.md:10, open point O1: "No storage-host service exists"; planned `md-storage-host` binary, `127.0.0.1:9000`, files under `/var/lib/md/storage`). Env template line `ops/host/rebuild.sh:67-68` has empty `MD_ARCHIVE_URL=` / `MD_ARCHIVE_KEY_FILE=`.

## 2. Load-test pattern `crates/md-server/tests/it/x_load.rs` (350 lines)

- Header `x_load.rs:1` — "Runs only with `MD_SLOW=1` and `MD_PG_URL` set (`-- --include-ignored`)." Gate fn `x_load.rs:41-49` (needs `MD_SLOW=1` and non-empty `MD_PG_URL`); `report()` panics with the reason if the gate is closed (`:288-291`). Three tests `load_inv_001..003` carry `#[ignore = "slow load test: needs MD_SLOW=1 and MD_PG_URL"]` (`:304, 315, 330`); `load_inv_004` (`:343`) is not ignored and tests the gate and counts the three ignores.
- Build the server (`run_load`, `x_load.rs:222-250`): `MD_DATABASE_URL`=`MD_PG_URL`, `MD_SIGNING_KEY_FILE` and `MD_ARCHIVE_KEY_FILE` = temp files each holding `random_hex(32)` (`key_file`, `:73-77`), `MD_ARCHIVE_URL=http://127.0.0.1:9`, `MD_LISTEN_ADDR=127.0.0.1:0`; `build_server(ServerConfig::from_lookup(...))` (`:226-231`). Driven in process through the axum Router with `tower::ServiceExt::oneshot` (no socket, `:2-3` doc, `:157`).
- Households/devices (`:233-243`): for `max = 8 * 12 = 96` workers: random household id and device id (`fresh()`, top bit set, `:67-71`), random p256 key (`random_key`), random 64-char hex token; `store.enrol_device(household, device, "owner", &verifying_key sec1)` over `PgStore::new(connect(&url, 4))`; `PgDirectory::issue_token(household, device, &token)`. One household + one device per worker.
- Each request (`Worker::next_request`, `:98-139`): signed `Envelope` (tag Records), prev-hash chain from GENESIS; `POST /v1/households/{hex}/records` with `authorization: Bearer <token>` and `Idempotency-Key: k-<seq>-<n>`, JSON `UploadRequest`.
- Measures (`Step`, `:142-160`): per step ok (HTTP 200), shed (429/503/408; seq reused), other (anything else), secs, process CPU seconds via `ps -o cputime=` (`:176-183`), DB bytes via `pg_database_size` (`:185-188`, bytes per upload).
- Steps: `PLANNING_WORKERS=8`, `MULTIPLES=[1,2,3,4,5,6,8,10,12]`, `STEP=8s` (`:32-34`), closed loop until deadline (`run_step`, `:190-220`). Report text (`render`, `:262-277`) has goodput, shed, other, cpu cores, capacity per 10,000 users and cost line; host assumptions `HOST_CORES 8`, `HOST_DISK_GB 500`, `HOST_USD_MONTH 80`, overridable via `MD_LOAD_HOST_CORES`, `MD_LOAD_HOST_DISK_GB`, `MD_LOAD_HOST_USD_MONTH` (`:271`).
- Asserts: inv_001 `:305-309` — 9 steps, workers rise, goodput>0 and secs>=8, `other == 0`; inv_002 `:316-327` — goodput from 2x to 10x: min >= 0.7*max, and 10x >= 0.7*2x; inv_003 `:331-340` — bytes_per_upload>0, report contains "CPU on the one host", "disk", "Cost per 10,000 users", no "qps", no "NaN".
- Run: ignored by default; `MD_SLOW=1 MD_PG_URL=<superuser url> cargo test -p md-server --test it -- --include-ignored load_inv` (command shape from header `:1` and HOME-HOSTING.md:166; the exact `--test` target name is inferred, not read). Needs `ps` on the host (Linux).

## 3. docs/ops/HOME-HOSTING.md (420 lines; ends `DONE 2026-12-08 22:32:54 +0500`)

Section 3 (`HOME-HOSTING.md:140-166`), test copy:
- Distro `mydriver-test`, disk `C:\wsl\mydriver-test`; production is `mydriver-prod`, `C:\wsl\mydriver-prod` (`:146-149`, also 2.1 `:38`). Imported from base tar `C:\wsl\mydriver-base.tar` (`:154`).
- Ports (test): PostgreSQL 15432 (`port = 15432` in `/etc/postgresql/17/main/conf.d/md-port.conf`), `MD_LISTEN_ADDR` 127.0.0.1:18080, `MD_METRICS_ADDR` 127.0.0.1:19464, storage service 19000 (`:150-153`). Prod: 5432, 8080, 9464, 9000. Own random keys regenerated at every reset; no cloudflared (or a quick tunnel only).
- Make (`:154`): `wsl --import mydriver-test C:\wsl\mydriver-test C:\wsl\mydriver-base.tar`, then test settings, then `rebuild.sh` with `MD_DB_NAME=mydriver_test` against port 15432 (steps R47-R48).
- Reset (`:156`): `wsl --terminate mydriver-test; wsl --unregister mydriver-test`, import again from the base tar, re-run the test settings script. "Never `wsl --shutdown`".
- Delete (`:158`): `wsl --unregister mydriver-test` and remove `C:\wsl\mydriver-test`.
- Tests (`:160-163`): `MD_PG_URL` = superuser URL, no query string, e.g. `postgres://postgres@127.0.0.1:15432/postgres` (passfile); `cargo test --workspace --offline --locked -- --include-ignored`; load test also needs `MD_SLOW=1`. Windows reaches server at `http://localhost:18080`; Android emulator `http://10.0.2.2:18080` (inferred); phone via quick tunnel.

Public hostnames: HOME-HOSTING.md uses one name, `api.<domain>` (`:195, 206, 211, 217`, R41-R46 `:384-389`: `https://api.<domain>/v1/min-version`, `/healthz`, `wss://api.<domain>/v1/households/<h>/cars/<car>/live`). The runbook never names `mydriver.cc`; the domain comes from `.harness/ORCHESTRATOR-STATE.md:25` ("ive bought mydriver.cc domain" (at Cloudflare): the permanent tunnel address) and `docs/plan/INTEGRATION-PLAN.md:15`. So by substitution `api.mydriver.cc`; no other hostname (storage, metrics) is routed through the tunnel: ingress is `api.<domain>` -> `http://127.0.0.1:8080`, then `http_status:404` (`:206-209`). Test copy: none, or `*.trycloudflare.com` quick tunnel (`:172-191`).

md-server env file: `/etc/md-server/md-server.env`, mode 0640 `root:md-server` (`:44`, written by `rebuild.sh:61-85`); keys `/etc/md-server/signing.key`, `archive.key`; env lines at `:118-123`. Test copy uses its own via `MD_ENV_FILE` (prod path set at `:107`).

Open points (`:398-418`), one line each:
- O1: no storage-host service exists; media/chunks 503 until a `md-storage-host` build unit exists.
- O2: whether WSL2 comes up at boot with nobody signed in (R37, R38, R46; fallback Hyper-V).
- O3: whether the Windows sign-in has a password a scheduled task can use (U7).
- O4: whether apps retry on Cloudflare's 530/1033 for a dead tunnel (not the 503 ADR-004 D9 names).
- O5: 15 s request timeout (`edge.rs:38`) against an 8 MiB upload over slow upload link.
- O6: ISP upload speed, data caps, outbound UDP 7844 (QUIC) allowed (fallback `protocol: http2`).
- O7: desktop or laptop (24 cores, 32 GB suggests desktop; R32).
- O8: Cloudflare WebSocket idle timeout number not found (R44).
- O9: items from general knowledge to check against vendor pages (PG apt lines, cloudflared lines, etc.; R7, R8, R16, R26, R27, R42).
- O10: whether Free-plan rate-limit rules can protect `/v1/enrol/*`; whether Tunnel sign-up asks for Zero Trust/card.
- O11: no alerts reach the user when server/probe fails.
- O12: capacity of PC and link for planned load; settled by load test `x_load.rs` (MD_SLOW=1).
- O13: legal/location risks of real household data on a home PC.
- O14: extra costs (domain ~10 USD/yr, electricity, internet, second drive, optional UPS).
- O15: `git clone` through `/mnt/c` from OneDrive may be slow/fail (fallback `git bundle`); P45's uncommitted files not in the clone.

## 4. docs/ops/WSL-ENV-RECORD.md (11 lines, read in full)

- DONE line: none (as of read; file's own line 3 says "the last line is `DONE <time>` once everything is finished"; last line is the `mydriver-base` deviation note, line 11). Time of my check: Tue Dec 8 22:55 (shell clock).
- Session P47 (kind run, Sonnet), 2026-12-08, follows HOME-HOSTING sections 2 and 3, test copy only (`WSL-ENV-RECORD.md:3`).
- Distro recorded: only the base, `mydriver-base` at `C:\wsl\mydriver-base`, from `wsl --install Ubuntu-24.04 --name mydriver-base --location C:\wsl\mydriver-base --no-launch`, exit 0; later exported to `C:\wsl\mydriver-base.tar` (lines 9-11). WSL version 2.7.14.0 (line 11).
- Not yet recorded: distro `mydriver-test`, clone location of branch `build`, toolchain, `cargo fetch`, md-server build result, PostgreSQL port, test database URL. All absent from the file. Planned values from HOME-HOSTING section 3/2.4: clone `/home/builder/my-driver` (`HOME-HOSTING.md:38`), toolchain 1.100.0 (`:37`), `cargo fetch --locked` then `cargo build -p md-server --release --offline --locked` (`:90-91`), PostgreSQL 15432 and URL `postgres://postgres@127.0.0.1:15432/postgres` for the test run (`:160`).

DONE 22:56
