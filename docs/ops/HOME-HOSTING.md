# My Driver: home hosting runbook (this Windows 11 Pro PC, Cloudflare Tunnel)

Session P46 (kind collect), 2026-12-08. For a later Sonnet or Haiku **run** session. Written from the repo at `build` 1716d85. Nothing was installed or changed while writing it.

**Marks.** *code* = read in this repo (`path:line`). *web* = a Cloudflare or Microsoft page found by a search in this run (the page title is given); the search tool returns summaries, so no page was read in full: a *web* fact is "found in this run", not "checked on the live page". *inferred* = my reasoning or general knowledge, not shown by a source here; every *inferred* item that a step depends on has a check in section 8 or sits in section 9. *PC* = read by a read-only command on this PC today (`wsl -l -v`, `systeminfo`, `df`).

## 0. Findings that shape everything

1. **The server is Unix-only.** `crates/md-server/src/main.rs:36` imports `tokio::signal::unix` and the SIGTERM handler is built on it (*code*). The server therefore runs on Linux (or macOS), not as a native Windows program (*inferred*: that module exists only on Unix targets; not shown by a failed build).
2. **The storage host had no server in the repo when this runbook was written; it now has one, `md-storage` (`crates/md-storage`), run as `md-storage.service` (section 2.4; O1 is closed). The finding as written follows.** `MD_ARCHIVE_URL` is required (`crates/md-server/src/routes.rs:3805`) and names an HTTP service speaking `PUT|GET|DELETE {base}/objects/{household hex}/{id hex}` with `x-kind`, `x-created`, `x-delete-after` headers and `GET {base}/expired?now=<ms>` (`crates/md-archive/src/objects.rs:250-253`). Only the client (`HttpBackend`, `objects.rs:254-343`) and test stubs exist; no real service was found anywhere outside `archive/` (searched for `/expired` and `/objects/`). The server **starts without it** (`HttpBackend::new` opens no connection, `objects.rs:275-281`; the load test points it at a dead address, `crates/md-server/tests/it/x_load.rs:229`), but anything that stores a file (media upload and download, `routes.rs:1119-1120`; the archive wired at `routes.rs:4034-4052, 4091`) will answer 503 until a real storage service exists. See open point O1. This is the one blocker for real data.
3. **No second disk was found** (*PC*: only `C:`, 931 GB, 76 GB free, 92 % used) and the machine has 24 logical cores and about 32 GB RAM (*PC*). Backups to a second disk need a drive the user adds (section 8, user step U6).
4. **Nothing in the server looks at the client address** (a search for `ConnectInfo`, `x-forwarded`, `remote_addr`, `rate limit` in `crates/md-server/src` found nothing): every request will look like it comes from the tunnel. There is no per-address throttling in the server.

## 1. Where the server runs

**Choice: one WSL2 Ubuntu 24.04 distro, named `mydriver-prod`, with systemd turned on, running PostgreSQL 17, `md-server`, the storage service and `cloudflared` inside it.**

Why:
- The ops scripts assume a Debian or Ubuntu host with systemd and apt (`ops/host/rebuild.sh:2`, `:35`, `:57`, `:87-107`) and POSIX sh plus `rsync` (`ops/backup/archive-files.sh:12`, `ops/postgres/archive.conf:7`) (*code*). A WSL2 Ubuntu with systemd is that host; the scripts then run unchanged.
- PostgreSQL 17 is the tested version (`docs/plan/BUILD-PLAN.md:130`, *code*).
- WSL2 is already present: `wsl.exe` works and a `docker-desktop` distro exists, stopped (*PC*). No new Windows feature is needed. Microsoft documents systemd under WSL 2 via `[boot] systemd=true` in `/etc/wsl.conf` (*web*: "Advanced settings configuration in WSL").
- `wsl --export` and `wsl --import` make the throwaway test copy of section 3 cheap (*inferred*, standard WSL commands).
- Everything (server, database, tunnel) sits in one Linux box, so cloudflared reaches the server on `127.0.0.1` and no Windows network setting is touched.

Why the others lost:
- **Native Windows**: the server does not build for it (finding 1), and the scripts are POSIX sh.
- **Docker (Docker Desktop)**: it is itself a WSL2 VM, adds a second layer, and the scripts and unit file assume a host, not containers. Docker Desktop is also an app that starts when a user signs in (*inferred*), the wrong base for a machine nobody logs into. Keep it for what it was installed for (the `postgres:17` image used by the build tests, `BUILD-PLAN.md:130`); production does not use it.
- **Hyper-V Linux VM**: a VM can be set to start with the host (*inferred*; not checked in a Microsoft page), which makes it the safer unattended choice, but it needs a Windows feature enabled plus a reboot, a separate VM disk and memory plan, and a manual path to move backups to the Windows side. **It is the named fallback**: if the reboot test in step R37 fails (the distro does not come up with nobody signed in), the run session stops and reports `BLOCKED:` asking the orchestrator to switch to a Hyper-V VM; the Linux half of this runbook (section 2 onward) is identical inside such a VM.

Scale note (*code*): ADR-004 D14 plans 330-670 requests per second for 20,000 drivers (`docs/architecture/adr/ADR-004-small-server.md:110`, an estimate never measured, SRV-22). One home PC and one home upload link suit a pilot, not that figure. No load number for this host exists (O12).

## 2. The Linux environment

### 2.1 Layout and names

| Thing | Value | Source |
|---|---|---|
| Distro | WSL2 `Ubuntu-24.04`, imported as `mydriver-prod`; disk at `C:\wsl\mydriver-prod` (never inside OneDrive) | rebuild.sh needs Debian/Ubuntu (`rebuild.sh:2`); OneDrive rule `ORCHESTRATION.md:293` |
| Packages | `build-essential pkg-config git curl ca-certificates rsync cron openssl` plus `postgresql-17` | rsync `archive.conf:7`; C compiler for the `ring` crypto crate (`Cargo.toml:68`, *inferred* that it needs `cc`) |
| PostgreSQL | 17 from the PostgreSQL project's apt repo (Ubuntu 24.04's own is older) | `BUILD-PLAN.md:130`; *inferred* that 24.04 ships 16 |
| Rust | rustup, toolchain 1.100.0 | `rust-toolchain.toml:2` |
| Source | `/home/builder/my-driver`, a clone of branch `build` | local clone of this repo |
| Binary | `/opt/md-server/md-server` (installed by `rebuild.sh:58-59`) | `rebuild.sh:25` |
| Service user | `md-server` (system user, no login) | `rebuild.sh:24, 57` |
| Storage binary and service | `/opt/md-storage/md-storage`, run by the systemd unit `md-storage.service` as the system user `md-storage` (no login) on `127.0.0.1:9000`; section 2.4 (md-x-int-hosting-doc, closes O1) | `crates/md-storage/src/main.rs:1` (`md-storage --dir <path> --listen 127.0.0.1:<port>`); INTEGRATION-PLAN section 9 |
| Database | `mydriver`, owner role `md_owner`, app role `md_app` (created by the first migration) | `rebuild.sh:39-51`, `crates/md-store-pg/src/rls.rs:20, 44-48` |
| Env file | `/etc/md-server/md-server.env`, mode 0640 `root:md-server` | `rebuild.sh:61-85` |
| Keys | `/etc/md-server/signing.key`, `/etc/md-server/archive.key`: 64 hex digits each, **different** | `routes.rs:3759-3766, 3808` |
| Storage service data | `/var/lib/md/storage` | chosen here |
| Backups | `/var/lib/md/backups` (dumps, base backups), copied to the second disk (section 6) | chosen here |
| Tunnel | `cloudflared` as a systemd service inside the distro | section 4 |

### 2.2 Ports and interfaces

| Listener | Address | Source |
|---|---|---|
| `md-server` public API and WebSocket | `127.0.0.1:8080` (`MD_LISTEN_ADDR`, required, no default) | `routes.rs:3814-3816` |
| `md-server` metrics | `127.0.0.1:9464` (`MD_METRICS_ADDR`, default; the server warns if non-loopback, `main.rs:23-25`) | `routes.rs:3817-3820` |
| PostgreSQL | `127.0.0.1:5432` only (`listen_addresses = 'localhost'`, set explicitly) | the server connects over plain TCP, no TLS (`crates/md-store-pg/src/pool.rs:3, 30`) |
| Storage service `md-storage.service` | `127.0.0.1:9000`; `MD_ARCHIVE_URL=http://127.0.0.1:9000` (http is accepted only for a loopback host, `routes.rs:3769-3783`) | `routes.rs:3805-3806`; it refuses a non-loopback address (`crates/md-storage/src/main.rs:2`) |
| `cloudflared` | outbound only, to Cloudflare; nothing listens for the internet | section 4 |

Nothing listens on a non-loopback address. Keep WSL's default NAT networking; do **not** set `networkingMode=mirrored` in `.wslconfig` (*inferred*: mirrored mode shares the PC's network interfaces and could expose loopback-bound services' neighbours to the LAN; NAT keeps the distro unreachable from outside). Microsoft documents the `networkingMode` and `localhostForwarding` keys (*web*: "Advanced settings configuration in WSL": default NAT; `localhostForwarding` default true, so Windows can reach distro ports at `localhost`).

### 2.3 Settings the server reads (*code*, `routes.rs:3791-3913`)

Required: `MD_DATABASE_URL`, `MD_SIGNING_KEY_FILE`, `MD_ARCHIVE_URL`, `MD_ARCHIVE_KEY_FILE`, `MD_LISTEN_ADDR`.
Optional: `MD_METRICS_ADDR`, `MD_MIN_APP_VERSION` (default 0.0.0), `MD_DB_POOL` (1-256, default 16), `MD_REVOCATION_URL`, `MD_PACK_DIR` (the offline map packs, section 2.5; unset = the phones get 404 for `/v1/packs` and keep their sketch maps), `MD_FUEL_PRICES_URL`, `MD_TRAFFIC_URL` (each https, or http on loopback; unset turns that job off, `routes.rs:4116, 4123`), attestation group `MD_ATTEST_ROOTS_FILE` + `MD_ATTEST_PACKAGE` + `MD_ATTEST_CERT_SHA256` (all or none), push groups `MD_FCM_URL`+`MD_FCM_PROJECT`+`MD_FCM_BEARER_FILE` and `MD_APNS_URL`+`MD_APNS_TOPIC`+`MD_APNS_BEARER_FILE` (all three or none).

Start-up order the server follows (`routes.rs:4024-4028`): connect, run migrations **as the connecting role** (so `MD_DATABASE_URL` must name the table owner `md_owner`; `rls.rs:47` runs `GRANT md_app TO CURRENT_USER`), then refuse to start if `md_app` is missing, a superuser or has BYPASSRLS (`routes.rs:3956-3980`). Logs are JSON on stdout (`edge.rs:124-126`), so they go to the journal. A stop signal gives in-flight requests 30 s (`routes.rs:4135`).

Edge limits the tunnel must live with (`edge.rs:36-39`): request timeout 15 s, body limit 8 MiB (media upload limit also 8 MiB, `crates/md-wire/src/codec.rs:20`), at most 512 requests in flight, 503 with Retry-After when full. Live relay WebSocket: `GET /v1/households/{h}/cars/{car}/live` (`routes.rs:1245-1249`), ping every 20 s, closed after 60 s without a pong, 4 connections per household (`routes.rs:1199-1201`).

### 2.4 Build and start, exact commands

Run these inside the distro (the `[wsl root]` blocks are `wsl -d <distro> -u root -- bash -lc '...'` or an interactive root shell). Steps, with checks, are in section 8 (R5-R20); the commands are here so they read as one piece.

```sh
# PostgreSQL 17 (apt.postgresql.org). Exact lines are the project's own; the run session compares with its page first (O9).
apt-get install -y postgresql-common
/usr/share/postgresql-common/pgdg/apt.postgresql.org.sh -y
apt-get install -y postgresql-17
# local-only listening, explicit
echo "listen_addresses = 'localhost'" > /etc/postgresql/17/main/conf.d/md-listen.conf

# Rust and the build, as the unprivileged user "builder"
sudo -u builder -i bash -lc '
  curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none
  git config --global --add safe.directory "*"
  git clone --branch build "/mnt/c/Users/User/OneDrive/Documents/My Driver" ~/my-driver
  cd ~/my-driver && rustup show            # installs 1.100.0 from rust-toolchain.toml
  cargo fetch --locked                      # the single network download (README step 6 / BUILD-PLAN D1)
  cargo build -p md-server -p md-storage --release --offline --locked    # md-storage: the object store (section 2.4, md-storage.service)
'

# secrets (never printed, never in git)
install -d -m 0750 -o root -g md-server /etc/md-server       # after the md-server user exists (rebuild.sh creates it)
openssl rand -hex 32 > /etc/md-server/signing.key
openssl rand -hex 32 > /etc/md-server/archive.key
openssl rand -hex 24 > /root/md_owner.pw && chmod 600 /root/md_owner.pw
```

`ops/host/rebuild.sh` then does the host part (roles, database, WAL-archive config, service user, binary, env template, unit file). Run it as root with:

```sh
export MD_SKIP_PACKAGES=1                                   # we installed PostgreSQL 17 ourselves; the script would apt-get the default one (rebuild.sh:35)
export MD_HOST_ADMIN_URL=postgres://postgres@127.0.0.1:5432/postgres     # password from /root/.pgpass (mode 0600); no password in a URL (nopass.sh)
export MD_DB_NAME=mydriver MD_OWNER_ROLE=md_owner
export MD_OWNER_PASSWORD_FILE=/root/md_owner.pw
export MD_SERVER_BINARY=/home/builder/my-driver/target/release/md-server
export MD_ENV_FILE=/etc/md-server/md-server.env
export MD_STORAGE_TARGET=/var/lib/md/storage-wal           # a Linux path on purpose (section 6)
export MD_PG_CONF_DIR=/etc/postgresql/17/main/conf.d       # PGDG layout; the script's default is /etc/postgresql/conf.d (rebuild.sh:23)
sh ops/host/rebuild.sh
```

Then fill `/etc/md-server/md-server.env` (the file `rebuild.sh:61-85` wrote, names only) with:

```
MD_DATABASE_URL=postgres://md_owner:<contents of /root/md_owner.pw>@127.0.0.1:5432/mydriver
MD_SIGNING_KEY_FILE=/etc/md-server/signing.key
MD_ARCHIVE_URL=http://127.0.0.1:9000        # md-storage.service below; the server starts without it but media answers 503
MD_ARCHIVE_KEY_FILE=/etc/md-server/archive.key
MD_LISTEN_ADDR=127.0.0.1:8080
```

The server's own URL carries the password (its driver cannot read a passfile; `pool.rs:26-30` passes the URL straight in); only the env file (0640) holds it. Delete every other empty `MD_*=` line, because an empty value is treated as unset (`routes.rs:3799`) but the template lines are noise.

Add one systemd drop-in, because the shipped unit has `Restart=on-failure` with the default 100 ms delay and the server exits when PostgreSQL is not ready yet (*inferred*: start-up connects and migrates, `routes.rs:4024-4028`):

```sh
mkdir -p /etc/systemd/system/md-server.service.d
printf '[Unit]\nStartLimitIntervalSec=0\n[Service]\nRestartSec=5\n' > /etc/systemd/system/md-server.service.d/restart.conf
systemctl daemon-reload && systemctl restart postgresql && systemctl start md-server
```

**The storage service `md-storage.service`** (closes O1; the binary is `md-storage`, built in the same `cargo build` line above; its command line is `md-storage --dir <path> --listen 127.0.0.1:<port>`, `crates/md-storage/src/main.rs:1`). It has no authentication, so it listens on loopback only and refuses any other address (`main.rs:2`). Install it before `md-server` starts, because `md-server` names it in `MD_ARCHIVE_URL`:

```sh
useradd -r -M -s /usr/sbin/nologin md-storage
install -d -m 0750 -o md-storage -g md-storage /var/lib/md/storage /opt/md-storage
install -m 0755 /home/builder/my-driver/target/release/md-storage /opt/md-storage/md-storage
cat > /etc/systemd/system/md-storage.service <<'EOF'
[Unit]
Description=My Driver object store (md-storage)
After=network.target
Before=md-server.service
StartLimitIntervalSec=0

[Service]
User=md-storage
Group=md-storage
ExecStart=/opt/md-storage/md-storage --dir /var/lib/md/storage --listen 127.0.0.1:9000
Restart=on-failure
RestartSec=5

[Install]
WantedBy=multi-user.target
EOF
systemctl daemon-reload && systemctl enable --now md-storage
```

The unit line `Before=md-server.service` orders it first at boot; `md-server.env` already carries `MD_ARCHIVE_URL=http://127.0.0.1:9000` (above). The backup scripts read `/var/lib/md/storage` as root (section 6), which the 0750 mode allows. The unit text is the runbook's own (*inferred*; no unit file for md-storage exists in the repo): the run session compares it with `systemctl cat md-storage` and the check below.

Check: `curl -fsS http://127.0.0.1:8080/v1/min-version` answers 200 and `curl -fsS http://127.0.0.1:8080/healthz` prints `ok` (`routes.rs:1133`, `edge.rs:111`). For md-storage: `systemctl is-active md-storage` prints `active`, `journalctl -u md-storage -n 5` shows `md-storage listening on 127.0.0.1:9000`, and `curl -s -o /dev/null -w "%{http_code}" "http://127.0.0.1:9000/expired?now=0"` prints `200` (the wire form of `crates/md-archive/src/objects.rs:250-253`).

Release for later updates: pull, rebuild, `install -m 0755 target/release/md-server /opt/md-server/md-server`, `systemctl restart md-server`; rollback is the previous binary kept as `md-server.prev` (ADR-004 D12, `ADR-004:106`).

### 2.5 The offline map packs (`MD_PACK_DIR`; md-x-int-maps-pack, md-x-int-w3-shell)

The server hands the phones the road tiles and the place index (`GET /v1/packs`, `GET /v1/packs/{name}`, `crates/md-server/src/x_packs.rs`) from one folder; the phones fetch it once after sign-in and the pages draw and search from the copy on the phone. Set it in the env file (a path on the Linux filesystem; the server reads it once at start, so restart it after a change):

```
MD_PACK_DIR=/var/lib/md/packs
```

**One-time step, building the pack.** The folder is what `md_mapbuild::tiles::build_file(<extract.osm.pbf>, <folder>)` writes (`crates/md-mapbuild/src/tiles.rs:73`): one `<level>_<row>_<col>.mdrp` per tile and `places.mdpi`. Input: an OpenStreetMap PBF extract of the households' city (obtaining it is the user's call; nothing in the repo downloads it). `md-mapbuild` is a library with no command-line program, so the run session calls the function once from a throwaway cargo example (`crates/md-mapbuild/examples/build_pack.rs`, not committed: `fn main() { let a: Vec<String> = std::env::args().collect(); md_mapbuild::tiles::build_file(std::path::Path::new(&a[1]), std::path::Path::new(&a[2])).expect("build"); }`) with `cargo run --release --offline --locked -p md-mapbuild --example build_pack -- <extract.osm.pbf> /var/lib/md/packs`, then `chown -R root:md-server /var/lib/md/packs && chmod -R g+rX /var/lib/md/packs`, then `systemctl restart md-server`. Rebuild the same way when the extract changes; the phones notice the new version on their next fetch.

Check: with a phone's token, `GET /v1/packs` answers `{version, files, skipped}`; with `MD_PACK_DIR` unset or the folder missing it answers 404 (`x_packs.rs`).

## 3. Throwaway test copy for P45's tests

**"The Linux environment P46 defines" for tests = distro `mydriver-test`**, imported from the same base image as production but never given production keys, data or tunnel credentials.

Why a different port set: all WSL2 distros share one VM and one network (*inferred*; check in R47), so a second distro cannot reuse 5432 and 8080 while production runs.

| | prod | test |
|---|---|---|
| Distro | `mydriver-prod` | `mydriver-test` |
| Disk | `C:\wsl\mydriver-prod` | `C:\wsl\mydriver-test` |
| PostgreSQL | 5432 | **15432** (`port = 15432` in `/etc/postgresql/17/main/conf.d/md-port.conf`) |
| `MD_LISTEN_ADDR` | 127.0.0.1:8080 | **127.0.0.1:18080** |
| `MD_METRICS_ADDR` | 127.0.0.1:9464 | **127.0.0.1:19464** |
| Storage service | 9000 | **19000** |
| Keys and passwords | real, random | its own random ones, regenerated at every reset |
| `cloudflared` | named tunnel | none, or a quick tunnel only while a phone needs it |

**Make** (PowerShell, once the base exists; steps R47-R48): `wsl --import mydriver-test C:\wsl\mydriver-test C:\wsl\mydriver-base.tar`, then the test settings above, then `rebuild.sh` with `MD_DB_NAME=mydriver_test` against port 15432. The base tar is taken from the packages-and-toolchain image **before** secrets and data exist, so every reset is a fresh import.

**Reset** (seconds to a few minutes, *inferred*): `wsl --terminate mydriver-test; wsl --unregister mydriver-test`, then import again from the base tar and re-run the test settings script. Never `wsl --shutdown`: it also stops production and Docker Desktop's VM.

**Delete**: `wsl --unregister mydriver-test` and remove `C:\wsl\mydriver-test`. Production is untouched because a test distro holds no path to it.

How P45's tests reach it:
- Cargo tests with the PostgreSQL parts: inside `mydriver-test` set `MD_PG_URL` to the test cluster's superuser URL with **no query string** (`crates/md-server/tests/it/x_ops_scripts.rs:57-58`) **and with the password in it**: `postgres://postgres:<password>@127.0.0.1:15432/postgres`. The Rust client does not read the passfile, and the form without a password fails with `password missing` (P54: 64 PostgreSQL tests failed). `ops/vm-test/e2e.sh` (check C1) builds that URL at run time from the `~/.pgpass` line for port 15432, user `postgres`, when `MD_PG_URL` is not given, and prints it with `***`; the password is never written into a file. Then run `cargo test --workspace --offline --locked -- --include-ignored` (BUILD-PLAN command: `docs/plan/BUILD-PLAN.md:95`). The ops-script tests want a local `pg_dump`/`psql`/`pg_restore` at least as new as the server (`x_ops_scripts.rs:3, 42`): the PostgreSQL 17 packages provide them. The slow load test needs `MD_SLOW=1` as well (`x_load.rs:53-57`).
- Running server for UI-to-backend tests: start the unit in `mydriver-test`, base URL `http://localhost:18080` from Windows (localhost forwarding), `http://10.0.2.2:18080` from an Android emulator (*inferred*: the emulator's name for the host), or a quick tunnel (section 4.1) for a real phone.
- The quick-tunnel limit of 200 requests in flight (section 4.1) is above anything a handful of test phones send.

## 4. Cloudflare Tunnel

Facts below marked *web* were found by searches in this run; page titles are in brackets.

### 4.1 Temporary tunnel (no domain, for testing)

Install `cloudflared` inside the distro (apt repo of Cloudflare, `signed-by` key; [*web*: "Cloudflare" at pkg.cloudflare.com, "Downloads · Cloudflare Docs"]; the run session reads that page's current lines before running, O9):

```sh
mkdir -p --mode=0755 /usr/share/keyrings
curl -fsSL https://pkg.cloudflare.com/cloudflare-main.gpg | tee /usr/share/keyrings/cloudflare-main.gpg >/dev/null
echo 'deb [signed-by=/usr/share/keyrings/cloudflare-main.gpg] https://pkg.cloudflare.com/cloudflared any main' > /etc/apt/sources.list.d/cloudflared.list
apt-get update && apt-get install -y cloudflared && cloudflared --version
```

Start a quick tunnel to the running server (foreground; Ctrl-C ends it and the URL dies with it):

```sh
cloudflared tunnel --url http://127.0.0.1:8080          # test distro: http://127.0.0.1:18080
```

It prints a random `https://<words>.trycloudflare.com` address. Check from the Windows side: `curl.exe -s -o NUL -w "%{http_code}" https://<that address>/v1/min-version` prints `200`.

Limits of the quick tunnel [*web*: "Quick Tunnels · Cloudflare Docs"]: for testing and development, no uptime guarantee; at most 200 requests in flight, more get 429; **no Server-Sent Events** (the server uses none: it relays with WebSockets); WebSockets work; a new random hostname on every start. The phones must be given the new address each time, so quick tunnels are for tests only.

### 4.2 Permanent named tunnel on the user's domain

Needs the domain on Cloudflare DNS (user steps U1-U3). Replace `<domain>` below (the project's domain is `mydriver.cc`); the host names used are `api.<domain>` (the API) and the root `<domain>` itself (the public files the apps and the browser need: `/.well-known/` for passkeys and app links, `/app/` for the app download page, `/join/` for invitation links; INTEGRATION-PLAN section 17). Both names go to the same `md-server` on `127.0.0.1:8080`; on the root, only those three paths are let through.

```sh
cloudflared tunnel login                        # prints a URL; the USER opens it, picks <domain>, approves (step U4). Writes ~/.cloudflared/cert.pem
cloudflared tunnel create mydriver              # prints <UUID>; writes ~/.cloudflared/<UUID>.json (a secret)
install -d -m 0750 /etc/cloudflared
install -m 0600 ~/.cloudflared/<UUID>.json /etc/cloudflared/<UUID>.json
cat > /etc/cloudflared/config.yml <<'EOF'
tunnel: <UUID>
credentials-file: /etc/cloudflared/<UUID>.json
ingress:
  - hostname: api.<domain>
    service: http://127.0.0.1:8080
  - hostname: <domain>                          # the root: /.well-known/, /app/ and /join/ only
    path: ^/(\.well-known|app|join)(/|$)
    service: http://127.0.0.1:8080
  - service: http_status:404
EOF
cloudflared tunnel ingress validate             # must print OK
cloudflared tunnel ingress rule https://<domain>/.well-known/assetlinks.json   # must name the 8080 rule
cloudflared tunnel ingress rule https://<domain>/v1/min-version                # must fall to http_status:404 (the root serves nothing else)
cloudflared tunnel route dns mydriver api.<domain>
cloudflared tunnel route dns mydriver <domain>
cloudflared service install && systemctl enable --now cloudflared
```

The `path` key of an ingress rule is a regular expression matched against the request path, and `cloudflared tunnel ingress rule <url>` prints which rule a URL matches (*inferred* from cloudflared's documented ingress rules; O9: compare with the vendor page before running). A browser hitting `https://<domain>/` alone gets the 404 catch-all, which is intended.

What the pages say [*web*: "Create a locally-managed tunnel · Cloudflare One docs", "Configuration file · Cloudflare Docs", "Run as a service on Windows · Cloudflare One docs", "Routing · Cloudflare Docs"]: `tunnel create` ties a name to a UUID and writes a credentials JSON; the config file needs at least the tunnel and `credentials-file`; an ingress list must end with a catch-all rule such as `http_status:404`; `cloudflared tunnel ingress validate` checks it; `cloudflared tunnel route dns <name> <hostname>` creates a CNAME to `<UUID>.cfargotunnel.com` (the same record can be made by hand in the dashboard) and needs `cert.pem`; a CNAME pointing at the right name while the tunnel is down shows error 1033. The service-install page found is the **Windows** one (service account copies of `cert.pem` and the JSON under `C:\Windows\System32\config\systemprofile\.cloudflared`, then `cloudflared.exe service install`, `sc start cloudflared`). The Linux form above (`/etc/cloudflared/config.yml`, `cloudflared service install`) is the Linux convention (*inferred*; O9): after installing, `systemctl cat cloudflared` must show that it reads `/etc/cloudflared/config.yml`; if it does not, edit the unit's `ExecStart` to `cloudflared --config /etc/cloudflared/config.yml tunnel run mydriver`.

**DNS records** (made by `route dns`): `api.<domain>  CNAME  <UUID>.cfargotunnel.com` and `<domain>  CNAME  <UUID>.cfargotunnel.com` (the root, flattened by Cloudflare DNS, *inferred*), both proxied (orange cloud). No A record, no router change. If the root record already exists (for example a parking record from the registrar), `route dns` refuses; delete that record in the dashboard (the user, U3) and run it again.

If the tunnel will not connect from the home network, add `protocol: http2` to `config.yml` (*inferred*: the default transport is QUIC over UDP and some networks block it; O9).

### 4.3 What the server's traffic needs, against Cloudflare's documented limits (Free plan)

| Server need | Server figure (*code*) | Cloudflare limit (*web*) | Result |
|---|---|---|---|
| Upload size | 8 MiB body (`edge.rs:38`, `codec.rs:20`) | 100 MB maximum request body on Free [*web*: "Default Cache Behavior · Cloudflare Cache (CDN) docs", "Limits · Cloudflare Workers docs"] | fits; the server limit binds |
| WebSocket (find my driver, 1 per owner device, max 4 per household) | ping 20 s, drop at 60 s silence (`routes.rs:1199-1201`) | WebSockets work on every plan, no setting needed; Cloudflare closes a socket idle in both directions, the duration is **not stated** in what was found [*web*: "WebSockets · Cloudflare Network settings docs"]; proxy idle timeout 900 s [*web*: "Connection limits · Cloudflare Fundamentals docs"] | fits: traffic every 20 s keeps it active; the unstated idle time is O8 |
| Long-lived connections | the WebSocket only; plain requests end within 15 s (`edge.rs:38`) | proxy read timeout 125 s, keep-alive 400 s [*web*: same Connection limits page] | fits |
| Request rate | planning figure 330-670 per second at full scale (ADR-004 D14) | no request-rate cap found for a named tunnel; the 200 in-flight cap is for quick tunnels only | unmeasured (O12) |
| Server-Sent Events | not used | not supported on quick tunnels | n/a |

One friction the numbers hide: the server times a request out after **15 s** including the time a phone takes to send its body (`edge.rs:38`, *inferred* from the timeout layer being outside the body read). An 8 MiB photo over a slow link or this PC's upload speed may exceed it and get 408 (O5).

**Where TLS ends.** At Cloudflare's edge: phones speak HTTPS to Cloudflare; `cloudflared` carries it over its own encrypted outbound connection; the last hop `cloudflared` to `md-server` is plain HTTP inside the distro on loopback, which the server accepts (`routes.rs:3769-3783` governs only the server's own outgoing URLs). This is the reverse proxy ADR-004 D12 asks for (`ADR-004:106`). PostgreSQL traffic is plain TCP on loopback (`pool.rs:3`). Cloudflare can read the traffic in clear text; the server's records are signed and its stored files sealed (`routes.rs:3919-3931`), but a stranger's view of that is the user's call.

**Cost.** Cloudflare Tunnel is free on all plans [*web*: "A Boring Announcement: Free Tunnels for Everyone"; a Cloudflare Community thread says the same]. Cloudflare Zero Trust Free (up to 50 users) is **not needed**; do not sign up for it (a community post reports its checkout asks to authorise overage charges, O10). Domain at Cloudflare Registrar: sold at registry cost plus the ICANN fee with no markup; the `.com` price found was $9.77 a year on the product page, an older post said $8.03, so check the live price [*web*: "Low-Cost Domain Names", "Registrar for Everyone"]. Domains must use Cloudflare DNS to be registered or transferred there.

## 5. Staying up

| Concern | What to do | Why / source |
|---|---|---|
| Start after reboot, nobody signed in | Windows Task Scheduler task `MyDriver-WSL-Start`: trigger **At startup**, runs as the user "whether the user is logged on or not", action `wsl.exe -d mydriver-prod --exec /bin/sh -c "while true; do sleep 3600; done"`. Inside the distro, systemd starts PostgreSQL, `md-server`, the storage service and `cloudflared` (all `enable`d). | `schtasks /create /sc onstart` and `/ru` `/rp`; without `/it` the task is not tied to a signed-in session; Task Scheduler needs the account password [*web*: "schtasks create"]. A WSL distro is registered per user, so a SYSTEM task would not see it (*inferred*) and the password is required (user step U7). |
| The distro stopping on its own | WSL stops an idle VM after `vmIdleTimeout` (default 60000 ms) [*web*: "Advanced settings configuration in WSL"]. The never-ending `sleep` loop above keeps the distro in use. Add a second task `MyDriver-WSL-Ensure`, every 5 minutes, action `wsl.exe -d mydriver-prod --exec /bin/true`, so a stopped distro is started again (`wsl --shutdown` by anyone, a WSL update). | *inferred* that a running process holds the VM; the reboot test (R37) and the stop test (R38) decide. |
| PC sleep and power | `powercfg /change standby-timeout-ac 0`, `powercfg /change hibernate-timeout-ac 0`, and monitor timeout may stay. On a laptop also set the lid-close action to "do nothing" (check which kind of PC this is, O7). | [*web*: "Powercfg", Microsoft Q&A: `0` means never]. A sleeping PC is a dead server and its WSL clock can drift after sleep (*inferred*), which would skew the server's signed time anchors (`crates/md-server/src/signing.rs:14-20, 43-46`). |
| Windows Update restarts | Set **Active hours** (Settings, Windows Update, Advanced options; the user, U8) to the 18-hour maximum so restarts fall in a quiet 6-hour window, for example active 06:00-24:00. Do **not** rely on "no auto-restart with signed-in users": it needs a signed-in user and Microsoft notes it can be overridden by deadline policies [*web*: "Manage device restarts after updates", "Update Policy CSP"]. Expect the PC to restart by itself after updates; the startup task brings everything back. | the 18-hour cap is stated in the same results |
| Power cut | A UPS is optional (cost, not required). After power returns, the BIOS must be set to "power on after AC loss" (user, U9, *inferred* BIOS option). | |
| Docker Desktop | Not needed for production. Do not make it a dependency; if it triggers `wsl --shutdown` on update, the 5-minute Ensure task recovers. | |

**What phones see while the PC is down.**
- Data lives on the phones; the server is relay, time anchor and archive (README; ADR-004 context). Phones keep recording and queue uploads; raw location chunks stay on the phone until the server acknowledges them, with a local window of **14 days assumed** (`docs/architecture/ARCHITECTURE.md:147`). Downtime much beyond that risks chunk loss.
- Not working while down: sign-in/refresh of expired tokens, live "find my driver", owner notices and push, the watchdog and sweeps, media upload.
- Cloudflare answers for the dead tunnel with its own error page (error 1033 for a tunnel that is not running, [*web*: "Troubleshooting · Cloudflare Docs"], the exact HTTP status is *inferred* as 530). ADR-004 D9 says clients retry with backoff on **503** or "unavailable" (`ADR-004:100`). Whether the apps treat Cloudflare's status as retryable is not shown anywhere I read (`crates/md-sync` has no status handling; O4).

## 6. Backups and restore

Use the scripts as they are. What differs for this host:

| Item | Setting |
|---|---|
| `MD_BACKUP_DIR` | `/var/lib/md/backups` (Linux filesystem; fast, correct permissions) |
| Backup role | `md_backup LOGIN BYPASSRLS REPLICATION`, plus `GRANT pg_read_all_data TO md_backup`. Needed because the tables have FORCE row-level security (`rls.rs:25-37`): a plain owner dumps no rows or errors, and ADR-004 D5 says backups run with row security off under a backup role (`ADR-004:92`). `MD_DUMP_URL=postgres://md_backup@127.0.0.1:5432/mydriver`, `MD_BASEBACKUP_URL=postgres://md_backup@127.0.0.1:5432/mydriver`, password from `PGPASSFILE=/root/.pgpass` (mode 0600; `nopass.sh` refuses a password in a URL, `ops/lib/nopass.sh:4-15`). The weekly drill proves it works (R27); that the role is enough is *inferred* (O9). |
| Restore | `MD_RESTORE_ADMIN_URL=postgres://postgres@127.0.0.1:5432/postgres` (needs CREATE DATABASE; no query string, `restore.sh:15`) |
| WAL archive | `ops/postgres/archive.conf` through `rebuild.sh`, with `MD_STORAGE_TARGET=/var/lib/md/storage-wal` (a Linux path; `rsync -a --ignore-existing %p <target>/wal/%f` accepts a local path). Create `/var/lib/md/storage-wal/wal` owned by `postgres` first. |
| `MD_STORAGE_TARGET` for `archive-files.sh` | `/var/lib/md/offsite`, also a Linux path (see below) |
| `MD_ARCHIVE_DIR`, `MD_MEDIA_DIR` | both `/var/lib/md/storage` (the storage service's data, O1) |
| `MD_HEARTBEAT_FILE` | `/var/lib/md/heartbeat/md_drill.prom` |

**Schedule** (`/etc/cron.d/md-backup`, `cron` installed and enabled; the README table gives the cadence, `ops/README.md:5-15`), all as root with the variables above in `/etc/md-ops.env` sourced by a one-line wrapper: `15 2 * * *` nightly-dump then prune; `30 3 * * 0` base-backup; `45 3 * * *` archive-files; `0 4 * * 0` weekly-drill.

**Second disk or folder.** The scripts never write outside `MD_BACKUP_DIR` and `MD_STORAGE_TARGET`, and `rsync -a` onto a Windows drive mounted in WSL (`/mnt/e/...`) tries to set owners and permissions it cannot set (*inferred*; it may print errors or exit non-zero, and the WAL `archive_command` must never fail). So: **keep the script targets on Linux paths and add one more cron line that copies to the Windows drive**, `0 5 * * * rsync -rt /var/lib/md/ /mnt/<X>/mydriver-backup/` (`-rt`: recursive, times only; no `--delete`). Until U6 gives a real second drive, `<X>` could be a folder on `C:` (`/mnt/c/mydriver-backup`): that survives a wrong delete but **not a dead disk**, and C: is 92 % full (*PC*), so it is a stop-gap only.

**Secrets backup (not covered by any script).** Losing `/etc/md-server/archive.key` makes every stored file unreadable (per-household keys derive from it, `routes.rs:3919-3931`); losing `signing.key` loses the server's identity for tree heads and time anchors (`signing.rs:31-48`); `/etc/cloudflared/<UUID>.json` is the tunnel's identity. Copy these three, and `/etc/md-server/md-server.env`, once to the second drive **and** off-machine by the user (U10). `ADR-004:92` says config files are backed up separately.

**Restore** (the `ops/README.md:22` procedure): `systemctl stop md-server`, `sh ops/restore/restore.sh` (variables above, `MD_RESTORE_DB=mydriver_restored`, `MD_DUMP_FILE=<latest dump>`), check row counts against the `.counts` sidecar, set `MD_DATABASE_URL` to the new database in the env file, `systemctl start md-server`. After a lost disk: reinstall the distro from the base tar, restore the keys first, then `rebuild.sh`, then the dump; storage-service files come back from the second drive.

**What has to change in `ops/`: no script needs editing to work here.** The changes are all outside the scripts: Linux-path targets plus the extra copy line; the `md_backup` role; the `MD_PG_CONF_DIR` value; the systemd drop-in (section 2.4); `monitoring/alerts.yml` and node_exporter are **not installed** (nothing here runs Prometheus), so the drill heartbeat alert (`ops/README.md:20`) does not fire: the run session installs a daily check instead, `find /var/lib/md/heartbeat/md_drill.prom -mtime -8` in the same cron file, writing a line to `/var/log/md-health.log` (O11: no delivery to the user's phone). `monitoring/probe.sh` is meant to run from another host (`probe.sh:2-3`): run it from Windows through the distro against `https://api.<domain>` every minute into a log; that tests the tunnel path, not the PC's power.

## 7. Exposure: the least to lock down before real data

1. **Router untouched**: no port forward, no UPnP dependency, no DMZ. Nothing here needs an inbound connection (outbound tunnel). *Check*: user looks at the router's port-forward list (U11); from outside the home, `curl https://<home ip>:8080` fails.
2. **Loopback only**: after start, `ss -ltn` in the distro shows 5432, 8080, 9464 (and 9000 later) bound to `127.0.0.1`, none to `0.0.0.0`.
3. **Windows Firewall stays on, no inbound rule added**: `Get-NetFirewallProfile` shows Enabled for all profiles (*inferred* default).
4. **Secrets**: key files and env file 0640/0600 as in section 2; DB passwords random (`openssl rand -hex 24`); the server already refuses to start if `md_app` is unsafe (`routes.rs:3956-3980`). Cloudflare account: two-step sign-in on (U5), since whoever holds the account holds the domain and tunnel.
5. **Disk encryption**: the user's data will sit in a VM disk file on `C:`. Turn on BitLocker for `C:` (Windows 11 Pro has it; check `manage-bde -status`, U12; *inferred*). ADR-004's ruling is "encryption at rest stays" (`ADR-004:221`).
6. **Windows sign-in**: a strong account password; **no auto-login** to solve the reboot problem.
7. **Enrolment is open to the internet**: `POST /v1/enrol/owner` needs only a self-made passkey and a one-time nonce, and attestation is stored as evidence, never a gate (`routes.rs:1661-1699`, `:1473`). Anyone who learns `api.<domain>` can create empty households (data of existing households stays behind row-level security). For a pilot: keep the host name private, add a Cloudflare rate-limit rule on `/v1/enrol/*` if the free plan allows (not verified, O10), and watch the database size. No server code change is part of this runbook.
8. **No real data until**: the reboot test (R37) passes, one backup-and-restore drill (R27) passes, and `md-storage.service` is active (R18a, R37; O1 closed).

## 8. Who does what

### 8.1 Only the user can do these (plain steps; the orchestrator relays them)

1. **U1.** Create or sign in to a free Cloudflare account (cloudflare.com, email and password).
2. **U2.** Buy a domain in the dashboard (Domain Registration, Register Domains). Payment is the user's: about 10 dollars a year, price shown before paying.
3. **U3.** Confirm the domain shows as "Active" with Cloudflare DNS (automatic when bought there).
4. **U4.** When the run session shows a `https://dash.cloudflare.com/argotunnel?...` address (output of `cloudflared tunnel login`), open it in a Windows browser, choose the domain, press Authorize. One time.
5. **U5.** Turn on two-step sign-in on the Cloudflare account.
6. **U6.** Provide a second drive for backups: plug in a USB or internal drive, tell the orchestrator its letter. Cost: one-time hardware, not a rental.
7. **U7.** Type the Windows account password when the run session creates the two scheduled tasks (`schtasks ... /rp *` prompts). It must be the account's password, not a Windows Hello PIN.
8. **U8.** Settings, Windows Update, Advanced options, **Active hours**: set 06:00 to 24:00 (or the widest range the user prefers).
9. **U9.** In the PC's BIOS/UEFI, set "restore on AC power loss" to "power on" (skip if a laptop or unknown).
10. **U10.** Keep a copy of the three key files and the env file somewhere off this PC (a password manager's file store or another person's drive).
11. **U11.** Look at the router's port-forward page and confirm nothing points at this PC.
12. **U12.** Turn on BitLocker for `C:` and keep the recovery key off this PC (Settings, Privacy & security, Device encryption, or Control Panel BitLocker).
13. **U13.** Give the orchestrator's go for the downloads (Ubuntu image, PostgreSQL packages, rustup, the crates `cargo fetch`, cloudflared) before R3, because the README requires the user's own OK for downloads (`README.md:33, 69`).

### 8.2 The run session: ordered steps, each with its check

Notation: `PS` = Windows PowerShell as administrator; `[prod]` = inside `mydriver-prod` as root; `[test]` likewise. The run session stops with `BLOCKED:` at a failed check and reports the command, its output tail and the step. It never edits `ops/` scripts or repo code. Session kinds: PS-only steps (R1-R4, R12-R13, R31-R33, R35) are **Haiku run** work; steps with output to judge are **Sonnet run (judged)**.

**Phase A: base image (no Cloudflare, no domain).**

| # | Step | Check |
|---|---|---|
| R1 | PS: `df`-style preflight: `Get-PSDrive C` (free space at least 40 GB), `wsl -l -v`, `wsl --status`. | free ≥ 40 GB, `wsl --status` default version 2. Else BLOCKED. |
| R2 | PS: `New-Item -ItemType Directory -Force C:\wsl`. | folder exists. |
| R3 | (after U13) PS: `wsl --install -d Ubuntu-24.04 --no-launch`, then `ubuntu2404 install --root` (*inferred*: creates the distro without an interactive user prompt). | `wsl -l -v` lists `Ubuntu-24.04`, version 2. |
| R4 | PS: `wsl --export Ubuntu-24.04 C:\wsl\ubuntu-fresh.tar`, `wsl --import mydriver-base C:\wsl\mydriver-base C:\wsl\ubuntu-fresh.tar`, `wsl --unregister Ubuntu-24.04`. | `wsl -l -v` shows `mydriver-base`. |
| R5 | `[base]` write `/etc/wsl.conf` with `[boot]` / `systemd=true`, then PS `wsl --terminate mydriver-base` (not `--shutdown`). | `wsl -d mydriver-base -u root -- systemctl is-system-running` prints `running` or `degraded`. |
| R6 | `[base]` `apt-get update && apt-get install -y build-essential pkg-config git curl ca-certificates rsync cron openssl`; `useradd -m -s /bin/bash builder`. | `gcc --version`, `id builder` succeed. |
| R7 | `[base]` PostgreSQL 17 per section 2.4; `systemctl stop postgresql`. | `psql --version` prints 17.x; `pg_lsclusters` shows `17 main`. |
| R8 | `[base]` the `cloudflared` apt install of 4.1. | `cloudflared --version` prints a version. |
| R9 | `[base]` as `builder`: rustup, `git config safe.directory`, clone branch `build`, `rustup show`. | `rustc --version` prints 1.100.0; `git log -1 --format=%h` prints the same short hash as this repo's `build` (1716d85 at writing). |
| R10 | `[base]` as `builder`: `cargo fetch --locked`. | exit 0. |
| R11 | `[base]` as `builder`, in the background with a log (over 240 s, `ORCHESTRATION.md:214`): `cargo build -p md-server -p md-storage --release --offline --locked`. | exit 0; `target/release/md-server` and `target/release/md-storage` exist (`ls -l`). |
| R12 | PS: `wsl --terminate mydriver-base`; `wsl --export mydriver-base C:\wsl\mydriver-base.tar`. | file exists, size > 1 GB; this is the image tests reset from. |
| R13 | PS: `wsl --import mydriver-prod C:\wsl\mydriver-prod C:\wsl\mydriver-base.tar`; `wsl --terminate mydriver-prod`. | `wsl -l -v` lists `mydriver-prod`. |

**Phase B: production distro.**

| # | Step | Check |
|---|---|---|
| R14 | `[prod]` `useradd -r -M -s /usr/sbin/nologin md-server` (if absent); `useradd -r -M -s /usr/sbin/nologin md-storage` (if absent); create `/var/lib/md/{storage,storage-wal/wal,backups,offsite,heartbeat}` with owners (`storage-wal` owned by `postgres`, `storage` by `md-storage`); `install -d -m 0750 -o root -g md-server /etc/md-server`. | `ls -ld` shows the owners. |
| R15 | `[prod]` generate `signing.key`, `archive.key`, `/root/md_owner.pw`; set `postgres` password via `sudo -u postgres psql` from stdin and write `/root/.pgpass` (mode 0600, `127.0.0.1:5432:*:postgres:<pw>`); `listen_addresses` file; `systemctl start postgresql`. | `wc -c` of each key = 65; `psql -h 127.0.0.1 -U postgres -c 'select 1'` works without a prompt; `ss -ltn` shows 5432 on 127.0.0.1 only. |
| R16 | `[prod]` run `rebuild.sh` as in 2.4 (`MD_SKIP_PACKAGES=1`). | exit 0; `psql … -c '\du'` lists `md_app` (NOLOGIN) and `md_owner`; `\l` lists `mydriver`; `/etc/postgresql/17/main/conf.d/md-archive.conf` exists. |
| R17 | `[prod]` `systemctl restart postgresql`. | `psql -c 'show archive_mode'` is `on`, `archive_timeout` `1min`. |
| R18 | `[prod]` fill `/etc/md-server/md-server.env`; add the drop-in; `systemctl daemon-reload; systemctl start md-server`. | `systemctl is-active md-server` = `active`; `journalctl -u md-server -n 20` shows `listening on 127.0.0.1:8080`. |
| R19 | `[prod]` `curl` `/healthz` and `/v1/min-version`; `psql -c 'select count(*) from md_records'` as `md_owner`. | `ok`; HTTP 200; count 0 (tables exist, so migrations ran). Failure with a role message = `md_app` unsafe (`routes.rs:3956`). |
| R18a | `[prod]` install `md-storage.service` as in 2.4 (user `md-storage`, `/opt/md-storage/md-storage`, `--dir /var/lib/md/storage --listen 127.0.0.1:9000`); `systemctl enable --now md-storage`; then `systemctl restart md-server`. Closes O1. | `systemctl is-active md-storage` = `active`; `journalctl -u md-storage -n 5` shows `md-storage listening on 127.0.0.1:9000`; `curl -s -o /dev/null -w "%{http_code}" "http://127.0.0.1:9000/expired?now=0"` = `200`; `ss -ltn` shows 9000 on 127.0.0.1 only. |
| R20 | `[prod]` `systemctl enable postgresql md-server md-storage cron`. | `systemctl is-enabled` prints `enabled` for each. |

**Phase C: temporary tunnel (no domain needed).**

| # | Step | Check |
|---|---|---|
| R21 | `[prod]` `cloudflared tunnel --url http://127.0.0.1:8080` in the background with a log; read the `trycloudflare.com` address from the log. | address present in the log within 30 s. |
| R22 | PS: `curl.exe -s -w "%{http_code}" https://<address>/v1/min-version`. | `200`. Report the address to the orchestrator (for P45 phone tests). |
| R23 | Stop the quick tunnel (kill the process the run session started). | process gone; address no longer answers. |

**Phase D: backups.**

| # | Step | Check |
|---|---|---|
| R24 | `[prod]` create role `md_backup` and grants (section 6); add its line to `/root/.pgpass`; write `/etc/md-ops.env` with the variables of section 6. | `psql -U md_backup -h 127.0.0.1 -d mydriver -c 'select 1'` works. |
| R25 | `[prod]` `sh ops/backup/nightly-dump.sh` (from the clone's `ops/`). | prints a path under `/var/lib/md/backups`; `.dump` and `.counts` exist, `.counts` not empty. |
| R26 | `[prod]` `sh ops/backup/base-backup.sh`. | prints `md-base-…`; directory non-empty. If it fails on a missing replication line in `pg_hba.conf`, add `host replication md_backup 127.0.0.1/32 scram-sha-256`, reload, retry (*inferred*; O9). |
| R27 | `[prod]` `sh ops/restore/weekly-drill.sh`. | `drill ok`; `md_drill.prom` touched; no `md_drill_*` database left (`\l`). This also shows `md_backup` suffices. |
| R28 | `[prod]` `sh ops/backup/prune.sh` with `MD_PRUNE_DRY_RUN=1`. | prints only "would remove" lines for old files, none for today's. |
| R29 | `[prod]` check WAL archiving: `select pg_switch_wal();` as `postgres`, wait 70 s, `ls /var/lib/md/storage-wal/wal`. | at least one WAL file present. |
| R30 | `[prod]` write `/etc/cron.d/md-backup` (section 6) incl. the copy line to the second drive (after U6) and the heartbeat check; `systemctl enable --now cron`. | `crontab`-style syntax check: `run-parts --test /etc/cron.d` or `cron` log shows it loaded; `ls /mnt/<X>/mydriver-backup` after one manual run of the copy line shows `backups/`. |

**Phase E: staying up.**

| # | Step | Check |
|---|---|---|
| R31 | PS: `powercfg /change standby-timeout-ac 0`; `powercfg /change hibernate-timeout-ac 0`. | `powercfg /query SCHEME_CURRENT SUB_SLEEP STANDBYIDLE` shows AC index 0. |
| R32 | PS: record the PC type (`(Get-CimInstance Win32_Battery) -ne $null`) and report it; if a battery exists, also set lid-close to do nothing (`powercfg /setacvalueindex SCHEME_CURRENT SUB_BUTTONS LIDACTION 0`). | value shown. |
| R33 | PS: create task `MyDriver-WSL-Start` (`schtasks /create /tn MyDriver-WSL-Start /sc onstart /ru <user> /rp * /rl highest /tr "wsl.exe -d mydriver-prod --exec /bin/sh -c \"while true; do sleep 3600; done\""`), and `MyDriver-WSL-Ensure` (`/sc minute /mo 5`, action `wsl.exe -d mydriver-prod --exec /bin/true`). The user types the password (U7). | `schtasks /query /tn MyDriver-WSL-Start /v` shows "Run whether user is logged on or not" (or: `Logon Mode: Background only`). |
| R34 | `[prod]` run the drill once through the cron wrapper (the line written in R30), to prove the cron environment has every variable. | `drill ok`. |
| R35 | PS: report free disk on `C:` and the size of `C:\wsl\mydriver-prod\ext4.vhdx`. | numbers recorded. |

**Phase F: reboot proof.**

| # | Step | Check |
|---|---|---|
| R36 | Orchestrator tells the user the PC will restart, then the run session asks it to **sign out and restart, and not sign back in**. (A run session cannot test this alone: it needs the PC restarted; the orchestrator relays.) | PC restarted. |
| R37 | After the restart, **without anyone signing in**, the orchestrator asks the user to look from a phone on mobile data (not the home Wi-Fi) at the temporary address if one is still running, or else (before Phase G) wait 3 minutes, then sign in and run PS `wsl -l -v` and `wsl -d mydriver-prod -- curl -fsS http://127.0.0.1:8080/healthz` as the very first actions. A start only after sign-in counts as a **fail**: look at the journal (`journalctl -u md-server -b`) for the boot time of the start and compare with the sign-in time. | Pass: `Running` and `ok`, and the md-server start time is earlier than the sign-in. Fail = BLOCKED: switch to the Hyper-V fallback (section 1). **Also (md-storage and the root routes):** in the same first actions run `wsl -d mydriver-prod -- systemctl is-active md-storage` (must print `active`) and `wsl -d mydriver-prod -- curl -s -o /dev/null -w "%{http_code}" "http://127.0.0.1:9000/expired?now=0"` (must print `200`); `journalctl -u md-storage -b` must show a start time earlier than the sign-in, as for md-server. After Phase G exists, the same reboot must also leave `https://<domain>/.well-known/assetlinks.json` and `https://<domain>/app/` answering from a phone off Wi-Fi (R46). |
| R38 | PS: `wsl --terminate mydriver-prod`; wait 6 minutes. | `wsl -l -v` shows it Running again (Ensure task) and `/healthz` answers `ok`; `systemctl is-active md-storage` = `active` and the `/expired?now=0` call above = `200`; after Phase G, the root routes answer again too (R43). |

**Phase G: named tunnel (after U1-U5 and the domain).**

| # | Step | Check |
|---|---|---|
| R39 | `[prod]` `cloudflared tunnel login`; print the address for U4. | `~/.cloudflared/cert.pem` exists. |
| R40 | `[prod]` `cloudflared tunnel create mydriver`; install files and `config.yml` (4.2); `cloudflared tunnel ingress validate`. | UUID printed; `OK`. |
| R41 | `[prod]` `cloudflared tunnel route dns mydriver api.<domain>` and `cloudflared tunnel route dns mydriver <domain>` (the root). | output says it added a CNAME each time; dashboard DNS list shows both (user may glance). |
| R42 | `[prod]` `cloudflared service install`; `systemctl enable --now cloudflared`; `systemctl cat cloudflared` shows the config path. | `systemctl is-active cloudflared` = active; logs show "Registered tunnel connection". |
| R43 | PS and a phone off Wi-Fi: `curl.exe -s -w "%{http_code}" https://api.<domain>/v1/min-version`. | `200`; also `https://api.<domain>/healthz` = `ok`. Root routes: `https://<domain>/.well-known/assetlinks.json` answers `200` with JSON, `https://<domain>/app/` answers `200`, `https://<domain>/join/<any token>` answers from `md-server` (not Cloudflare's 404 page; the status is the server's own), and `https://<domain>/v1/min-version` answers `404` (the catch-all: the root serves only those three paths). |
| R44 | WebSocket from outside: from the test client P45 uses (or any WebSocket client) open `wss://api.<domain>/v1/households/<h>/cars/<car>/live` with a valid owner token; hold 3 minutes. | stays open through several 20-s pings (server log shows no `no pong` close). If no token is available yet, defer to P45's test and record it as not run. |
| R45 | Run the probe: `MD_PROBE_BASE_URL=https://api.<domain> sh ops/monitoring/probe.sh` (via `wsl`, from Windows task, every minute into a log). | `probe ok`. |
| R46 | Repeat the reboot proof with the named tunnel: restart, nobody signs in, from the phone off Wi-Fi `https://api.<domain>/v1/min-version` is `200` and `https://<domain>/.well-known/assetlinks.json` is `200` within 5 minutes; then in the distro `systemctl is-active md-storage` = `active`. | pass/fail. |

**Phase H: test copy** (can run any time after R12; does not touch production):

| # | Step | Check |
|---|---|---|
| R47 | PS: `wsl --import mydriver-test C:\wsl\mydriver-test C:\wsl\mydriver-base.tar`; `[test]` apply the ports of section 3, new random keys and passwords, `rebuild.sh` with `MD_DB_NAME=mydriver_test` and `MD_ENV_FILE` pointing to the test env, start the unit. | with prod running, `ss -ltn` in each distro: if both can bind (different ports) and `curl localhost:18080/healthz` = `ok` and `curl localhost:8080/healthz` = `ok`, the shared-network assumption is confirmed. |
| R48 | Reset test: terminate, unregister, import again, re-apply; time it. | same `ok`; report seconds taken. |

## 9. Open points

| # | What is not settled | What settles it |
|---|---|---|
| **O1** | **CLOSED by unit md-x-int-storage and this document (2026-12-09): the storage service is the `md-storage` binary (`crates/md-storage`), run as `md-storage.service` on `127.0.0.1:9000` with `MD_ARCHIVE_URL=http://127.0.0.1:9000` (section 2.4, step R18a, reboot proof R37-R38).** What follows is the original text, kept for history. No storage-host service existed (finding 2). Without it, media, chunk archive and file backups of `/var/lib/md/storage` do nothing; the server still starts. | The orchestrator starts a build unit (Sonnet, with the Rust skills the role map names) for a small `md-storage-host` binary that implements the wire form of `crates/md-archive/src/objects.rs:250-253` and stores files under `/var/lib/md/storage`, listening on `127.0.0.1:9000`; its test is the existing `HttpBackend` round trip (`.harness/build-plan/md-x-archive.json`, test `archive_inv_002`). Until then P45 can test everything except media and chunks. |
| O2 | Whether WSL2 comes up at boot with nobody signed in, and stays up. Two ways to start a distro exist (Task Scheduler, or a user session); the documentation found does not say. | Steps R37, R38, R46 (an actual reboot). Fallback: Hyper-V VM (section 1). |
| O3 | Whether the user's Windows sign-in has a password (a Microsoft account may use only a PIN, which a scheduled task cannot use). | U7: the user types it at R33; if impossible, BLOCKED and the orchestrator picks: set a password, or the Hyper-V fallback (no user session needed, *inferred*). |
| O4 | Whether the phone apps retry when Cloudflare answers for a dead tunnel (a 530 with error 1033, not the 503 that ADR-004 D9 names). | Read the client retry rules (not in `md-sync`; likely `md-core` or the UI) or have a P45 test stop the tunnel and watch a phone; one device discriminates, it does not validate (`ORCHESTRATION.md:160`). |
| O5 | The 15 s request timeout (`edge.rs:38`) against a phone uploading 8 MiB over a slow link or this PC's upload speed. | Measure: upload an 8 MiB test body through the tunnel from a phone on mobile data once the storage service exists; the user's ISP upload speed is not known. |
| O6 | The ISP and bandwidth: upload speed, data caps, and whether outbound UDP 7844 (QUIC) is allowed. | R42 logs; if the tunnel cannot connect, add `protocol: http2` (4.2) and retry. |
| O7 | Whether this PC is a desktop or a laptop; `systeminfo` showed 24 logical cores and 32 GB, which suggests a desktop (*inferred*). | R32 prints it. |
| O8 | The WebSocket idle timeout number on Cloudflare was not found. Harmless at a 20-s ping, but the user may see a drop if pings are blocked. | R44. |
| O9 | Items taken from general knowledge, with a check at the step: PostgreSQL apt repo lines and `postgresql-17`, Debian's `conf.d` and `pg_hba.conf` defaults, the `md_backup` role being enough, the exact `pkg.cloudflare.com` lines, the Linux form of `cloudflared service install`, the `protocol: http2` key, `ubuntu2404 install --root`. Cloudflare's and Microsoft's pages found in this run did not show them. | The checks at R7, R8, R16, R26, R27, R42; compare each against the vendor page before running. |
| O10 | Whether a Free-plan Cloudflare rate-limit rule can protect `/v1/enrol/*`; whether account sign-up for Tunnel ever asks for Zero Trust or card details. | The user's own look at the dashboard while doing U1-U3 (U4 onward must not be paid for). |
| O11 | Alerts: nothing sends a message to the user when the server, the drill heartbeat or the probe fails (no Prometheus here). | A decision by the orchestrator: a log only (as written), or a free external uptime check (not evaluated, would need a Cloudflare or third-party page read). |
| O12 | Capacity of this PC and link for the planned load. | The load test `md-x-load` (held row, needs `MD_SLOW=1`, `x_load.rs`); an estimate only until then. |
| O13 | Legal and location risks for real household data on a home PC (hosting country, ADR-004 R-2, R-12). | The user's decision and a lawyer, per `docs/product/OPEN-RISKS.md`; not settled by this runbook. |
| O14 | Extra costs, none rented: domain about 10 dollars a year; electricity for a PC that runs all day; home internet; a second drive (one time); optional UPS. | The user's decision. Cloudflare Tunnel itself is free. |
| O15 | `git clone` from the OneDrive folder through `/mnt/c` (files on demand, slow or failing reads) and the `build` branch containing P45's later work. | R9 check of the commit hash; if the clone is slow or fails, `git bundle` from Windows PowerShell and clone the bundle. P45's uncommitted files are not in the clone by design. |

Web research log: 13 searches ran in this run (Cloudflare and Microsoft domains only, no project name, path or code in any query); none was refused; the full pages were not opened (the search tool returns summaries), and the following were asked and **not answered**: WebSocket idle seconds, WSL start at boot with nobody signed in, Cloudflare Linux `service install` page, Free-plan rate-limit rules.

DONE 2026-12-08 22:32:54 +0500
