# My Driver: WSL build and test environment record

Session P47 (kind run, Sonnet), 2026-12-08. Follows `docs\ops\HOME-HOSTING.md` sections 2 and 3, test copy only. Written early and updated as steps ran; the last line is `DONE <time>` once everything is finished. All six steps are done.

Clock: the PC's local time (Git Bash prints it as `PST`/`PKT`; the Linux side prints `PKT`). Times below are PC local time.

## 0. Answers for a builder (read this first)

**Distro** `mydriver-test` (WSL2, Ubuntu 24.04.5, systemd on), disk `C:\wsl\mydriver-test\ext4.vhdx`. Default user `builder` (no password, not a sudoer; use `-u root` for root things).

**Run a cargo command in it from Windows** (PowerShell or Git Bash; `-lc` loads `~/.cargo/bin`):

```powershell
wsl -d mydriver-test -u builder -- bash -lc 'cd ~/my-driver && cargo build -p md-server --release --offline --locked'
```

In Git Bash put `export MSYS_NO_PATHCONV=1` first, or Git Bash rewrites `/mnt/...` arguments. Never build under `/mnt/c` (OneDrive). Long commands: start them in the background with a log, never wait with a bare `sleep` or a 300 s timeout (ORCHESTRATION section 10).

**Source** `/home/builder/my-driver` (clone of branch `build`; remotes: `origin` = `https://github.com/ghaaso/my-driver.git`, `windows` = `/mnt/c/Users/User/OneDrive/Documents/My Driver`). Get unpushed Windows commits with `git fetch windows` then `git merge --ff-only windows/build` (or check out a `windows/<branch>`). The Windows checkout's uncommitted files are not visible this way.

**Ports (all on 127.0.0.1 inside the distro; Windows reaches them as `localhost:<port>` via WSL localhost forwarding, proven for 18080 with `curl.exe`)**: PostgreSQL 15432, `md-server` API 18080, metrics 19464, storage service 19000 (no unit runs `md-storage`, so nothing listens there until a script starts it: `MD_ARCHIVE_URL=http://127.0.0.1:19000` is dead on its own, the server starts without it, see HOME-HOSTING section 0 finding 2; without it V2 `--check pairing` fails and a media POST answers 503). `ops/vm-test/e2e.sh` (V1-V4, and `--ensure-up`, which `ops/vm-test/emu.ps1` calls) starts `target/debug/md-storage --dir <fresh dir under /tmp> --listen 127.0.0.1:19000` when nothing answers there and stops it again at the end; it never stops one it did not start. The same scripts start `md-server` (as root, `systemctl start`) when it is inactive and stop it again only if they started it. Why `md-server` was found stopped during a run (a `systemctl stop` at 02:09:47 on 2026-12-10, tester P54) is open: another session shares this distro; the scripts only cope with it.

**Database** `mydriver_test`, owner role `md_owner` (login, not super, no BYPASSRLS), app role `md_app` (NOLOGIN). Superuser `postgres` has a random throwaway password in `/root/.pgpass` and `/home/builder/.pgpass` (mode 0600, test only), so the cargo tests with a Postgres part need `MD_PG_URL` with that password in it, `postgres://postgres:<password>@127.0.0.1:15432/postgres` (no query string): the Rust client does not read the passfile, and the form without a password fails with `password missing` (64 PostgreSQL tests failed in P54 run A). `ops/vm-test/e2e.sh` builds that URL at run time from the passfile line for port 15432, user `postgres` (password percent-encoded), when `MD_PG_URL` is not set; it prints the URL with `***` and never writes the password to a file. With no passfile line it keeps the form without a password and prints one hint line on stderr. By hand, build the URL in your own shell from `~/.pgpass`; never write it into a file.

**Server unit** `md-server.service` (installed by `ops/host/rebuild.sh`), env file `/etc/md-server/md-server.env`, keys `/etc/md-server/{signing,archive}.key` (random, test only), binary `/opt/md-server/md-server`. It is **disabled at boot** in the test copy and **stopped** now. Start / check / stop:

```powershell
wsl -d mydriver-test -u root -- systemctl start md-server
curl.exe -sS http://localhost:18080/healthz           # prints: ok
curl.exe -sS http://localhost:18080/v1/min-version     # {"min_app_version":"0.0.0"}
wsl -d mydriver-test -u root -- systemctl stop md-server
```

PostgreSQL starts by itself whenever the distro starts. `wsl --terminate mydriver-test` stops everything in the distro (does not touch other distros or Docker Desktop).

**Rebuild the binary after a code change, then restart:**

```powershell
wsl -d mydriver-test -u builder -- bash -lc 'cd ~/my-driver && cargo build -p md-server --release --offline --locked'
wsl -d mydriver-test -u root -- bash -c 'systemctl stop md-server; install -m 0755 /home/builder/my-driver/target/release/md-server /opt/md-server/md-server; systemctl start md-server'
```

**Reset the test copy** (new database, new keys and passwords; seconds): `wsl -d mydriver-test -u root -- bash /mnt/c/wsl/scripts/md-test-apply.sh`. **Full reset** (runbook section 3: unregister, import from the base tar, re-apply; minutes because the source and build are gone): see step 6 below.

**Helper scripts (outside the distro and outside OneDrive, so a reset does not remove them):** `C:\wsl\scripts\md-test-apply.sh` (test settings: port, keys, passwords, database, env, unit; contents in section 3 below), `md-test-check.sh` (start server + health check), `md-test-dbcheck.sh` (tables and roles), `md-test-fresh.sh` (clone, fetch, build after a full reset).

## 1. Versions installed (inside `mydriver-test`)

| Thing | Version |
|---|---|
| OS | Ubuntu 24.04.5 LTS, kernel 6.18.33.2-microsoft-standard-WSL2 (WSL 2.7.14.0) |
| PostgreSQL | 17.12 (PGDG apt repo, `postgresql-17`), cluster `17/main` |
| Rust | rustc 1.100.0 (0ef1bc386 2026-11-09), cargo 1.100.0, clippy 0.1.100, rustfmt 1.11.0 (profile minimal + clippy + rustfmt; `rust-toolchain.toml` names 1.100.0 and those two components) |
| Node.js | v24.23.0 (tarball from nodejs.org, SHA-256 checked, in `/opt/node`, linked in `/usr/local/bin`), npm 11.21.3. Installed because `tools\landing-check.mjs` and the kit tools are Node and shell out to `cargo`. |
| Other | git 2.43.0, gcc 13.3.0 (build-essential), rsync 3.2.8, openssl 3.0.13, curl, cron, jq, unzip, xz-utils |
| Machine | WSL VM gets 24 logical cores and about 15 GB RAM (no `.wslconfig`, default half of the PC's memory) |

## 2. Steps (command, exit code, output tail)

Times are PC local time (PKT), 2026-12-08.

### 1. Base image (about 22:50)
- `wsl --install Ubuntu-24.04 --name mydriver-base --location C:\wsl\mydriver-base --no-launch` → exit 0. Tail: `Distribution successfully installed. It can be launched via 'wsl.exe -d mydriver-base'`. No prompt and no administrator rights needed.
- **Deviation:** the runbook says import an `Ubuntu-24.04` image as `mydriver-prod`/`mydriver-test` from `C:\wsl\mydriver-base.tar`. It does not say where the first image comes from. WSL 2.7.14.0 installs a named distro directly (`--name`, `--location`), so the base was made that way, set up (below), then exported.

### 2. Packages, PostgreSQL 17, Rust, Node in the base (about 22:51 to 23:15; the apt download was slow, about 30-50 KB/s on the PGDG/Ubuntu mirrors)
- Script `base-setup.sh` as root (`wsl -d mydriver-base -u root -- bash <script>`) → exit 0. It wrote `/etc/wsl.conf` (`[boot] systemd=true`, `[user] default=builder`), created user `builder`, ran `apt-get install -y build-essential pkg-config git curl ca-certificates rsync cron openssl postgresql-common gnupg lsb-release unzip xz-utils jq`, then the runbook lines `/usr/share/postgresql-common/pgdg/apt.postgresql.org.sh -y` and `apt-get install -y postgresql-17`, then `listen_addresses = 'localhost'` into `conf.d/md-listen.conf`. All with `DEBIAN_FRONTEND=noninteractive`. Tail: `psql (PostgreSQL) 17.12 (Ubuntu 17.12-1.pgdg24.04+1)`, `gcc (Ubuntu 13.3.0-6ubuntu2~24.04.1) 13.3.0`.
- Rust, as `builder` → exit 0: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none --profile minimal`, `rustup toolchain install 1.100.0 --profile minimal -c clippy -c rustfmt`, `rustup default 1.100.0`, `git config --global --add safe.directory '*'`. Tail: `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)`.
  - **Deviation:** the runbook has `rustup show` inside the clone install the toolchain from `rust-toolchain.toml`. Here the toolchain was installed in the base image before any clone exists, so the base tar already carries it (the clone then sees 1.100.0 and needs no download).
- Node, as root → exit 0: `curl -sSfO https://nodejs.org/dist/v24.23.0/node-v24.23.0-linux-x64.tar.xz`, `sha256sum -c` against the published SHASUMS (`2fc22187ff0f84142061112bb34fa8e1f5161172f0735b8aa98ba45917fa2369`), unpacked to `/opt/node`, linked `node`, `npm` into `/usr/local/bin`. Tail: `v24.23.0`.
- **Deviation / runbook gap:** `/etc/wsl.conf` also got `[interop] appendWindowsPath=false`. Without it WSL appends the Windows PATH to the Linux one (`/mnt/c/Program Files/nodejs`, `/mnt/c/Users/User/.cargo/bin`, Docker, WARP ...), so `node` or `cargo` could resolve to a Windows program and every command search walks `/mnt/c`. The runbook does not mention it. Windows programs can still be started by full path.
- **Gap:** the runbook's package list (section 2.1) has no `postgresql-common`, `gnupg` or `lsb-release` (needed by the PGDG script), no `unzip`/`xz-utils` (Node tarball) and no `jq`. Added.
- Base exported: `wsl --terminate mydriver-base`, `wsl --export mydriver-base C:\wsl\mydriver-base.tar` → exit 0, 1 min 27 s, tar 3,067,023,360 bytes (3.1 GB, tar is not compressed). The base holds packages, PostgreSQL 17 (empty initialised cluster on 5432), Rust, Node, no clone, no keys, no data. Taken before any secret exists, as the runbook requires.

### 3. The test distro (about 23:17)
- `wsl --import mydriver-test C:\wsl\mydriver-test C:\wsl\mydriver-base.tar --version 2` → exit 0 (runbook section 3 / R47). `wsl -l -v` then listed `mydriver-test  Stopped  2`.
- First start boots systemd (`systemctl is-system-running` → `running`; `/etc/wsl.conf` came with the tar).
- `echo "port = 15432" > /etc/postgresql/17/main/conf.d/md-port.conf; systemctl restart postgresql@17-main` → `pg_lsclusters`: `17 main 15432 online`; `ss -ltn`: `127.0.0.1:15432`.

### 4. Code into the Linux filesystem (about 23:19)
- As `builder`: `git clone --branch build https://github.com/ghaaso/my-driver.git ~/my-driver` → exit 0 (public repo, no login). `git remote add windows "/mnt/c/Users/User/OneDrive/Documents/My Driver"`. HEAD `1716d85 Merge main (owner UI prototype and design documents) into build`, the same commit the Windows checkout's `build` was at when the session started; `## build...origin/build`.
- `git fetch windows` → exit 0, `* [new branch] build -> windows/build`, `* [new branch] main -> windows/main`. This works because of `safe.directory '*'` (the runbook line `git config --global --add safe.directory "*"`, kept).
- **Deviation:** the runbook clones the local Windows folder (`git clone --branch build "/mnt/c/Users/User/OneDrive/Documents/My Driver" ~/my-driver`). The brief asked for GitHub as `origin` plus the Windows folder as a second remote, so unpushed commits can be fetched later. Done as the brief says.
- `cargo fetch --locked` → exit 0, 376 crates downloaded, about 3 min (network). Tail: `Downloaded linux-raw-sys v0.12.1`. It prints 6 warnings (`unused workspace dependency md-face-litert / md-ffi / ... xtask` from `Cargo.toml`, lint `cargo::unused_workspace_dependencies`); harmless, not an error.

### 5. Release build, database, server, check
- `cargo build -p md-server --release --offline --locked` (in `~/my-driver`, as `builder`, background with a log) → exit 0. Tail: `Finished \`release\` profile [optimized] target(s) in 57.70s` (wall time 1 min 0 s, user 3 min 11 s). Binary 6,151,184 bytes (`target/release/md-server`). No build error: the server builds on Linux as the runbook assumed.
- Test settings script `C:\wsl\scripts\md-test-apply.sh` (section 3 below), run as root in the distro. It does what runbook section 2.4 and section 3 describe: port, `postgres` password for TCP + passfile, random owner password, `ops/host/rebuild.sh` with `MD_SKIP_PACKAGES=1 MD_DB_NAME=mydriver_test MD_OWNER_ROLE=md_owner MD_HOST_ADMIN_URL=postgres://postgres@127.0.0.1:15432/postgres MD_PG_CONF_DIR=/etc/postgresql/17/main/conf.d MD_STORAGE_TARGET=/var/lib/md/storage-wal-test MD_ENV_FILE=/etc/md-server/md-server.env`, fills the env file, adds the systemd drop-in, restarts PostgreSQL. Final run → exit 0, tail: `md-test-apply: done (db=mydriver_test owner=md_owner pg=15432 listen=127.0.0.1:18080 metrics=127.0.0.1:19464)`. (It took three runs, see the gaps below: the first two failed on my own umask, not on the code.)
- Start and check: `wsl -d mydriver-test -u root -- bash /mnt/c/wsl/scripts/md-test-check.sh` → `systemctl start md-server` exit 0, `healthz: ok [200]`, `min-version: {"min_app_version":"0.0.0"} [200]`, `systemctl is-active` → `active`; `ss -ltnp`: `127.0.0.1:18080` and `127.0.0.1:19464` held by `md-server`, `127.0.0.1:15432` by `postgres`. The journal shows `listening on 127.0.0.1:18080` and `fuel price job off` / `traffic job off` (those env vars unset, expected). From Windows: `curl.exe -sS http://localhost:18080/healthz` → `ok [200]`.
- Where the check comes from: `/healthz` returns `ok` (`crates/md-server/src/edge.rs:111`, route `"/healthz"`); `/v1/min-version` (`crates/md-server/src/routes.rs:1133`). Both are the checks the runbook names at section 2.4.
- Migrations ran: `md-test-dbcheck.sh` → `tables_in_public=19`, `db=mydriver_test`, `role=md_app super=false bypassrls=false login=false`, `role=md_owner super=false bypassrls=false login=true`. (The server refuses to start if `md_app` is unsafe, so this also shows that check passed.)
- Stopped: `systemctl stop md-server` → `inactive`; no listener on 18080 or 19464.

### 6. Reset (runbook section 3), shown once
- Command (`C:\wsl\scripts\md-test-fullreset.ps1` steps): `wsl --terminate mydriver-test`; `wsl --unregister mydriver-test`; `wsl --import mydriver-test C:\wsl\mydriver-test C:\wsl\mydriver-base.tar --version 2` → each exit 0, import 29 s; then `md-test-fresh.sh` (clone from GitHub, add `windows` remote, `git fetch windows`, `cargo fetch --locked`, release build) and `md-test-apply.sh` (new keys, passwords, database).
- First attempt of the post-import step failed: `md-test-fresh.sh: line 11: cargo: command not found` because a non-login `wsl -- bash script` has no `~/.cargo/bin` on PATH (a builder must use `bash -lc`, as in section 0); the apply then refused (`build first: ... md-server missing`), correctly. Fixed the script (`. "$HOME/.cargo/env"`), re-ran fresh then apply: fresh exit 0 (about 7 min, mostly `cargo fetch` and the network; the build itself `Finished release ... in 54.39s`), apply exit 0 in 7.8 s, tail `md-test-apply: done (db=mydriver_test owner=md_owner pg=15432 ...)`. Full reset therefore takes about 8 min end to end; the apply script alone (database and keys only) takes 8 s.
- **Usage-limit cut:** the account's usage limit cut this session at about 23:40 on 2026-12-08 right after the apply finished. Resumed 03:33 on 2026-12-09. Re-checked before anything else (nothing was half done): `pg_lsclusters` → `17 main 15432 online`; binary `/home/builder/my-driver/target/release/md-server` and `/opt/md-server/md-server` present (6,151,184 bytes, 23:36); clone at `1716d85` with remotes `origin`, `windows`; `rustc 1.100.0`; `md-server` inactive.
- After reset, same check (03:34): `systemctl start md-server` exit 0; `healthz: ok [200]`; `min-version: {"min_app_version":"0.0.0"} [200]`; `curl.exe http://localhost:18080/healthz` from Windows → `ok [200]`; `md-test-dbcheck.sh` → `tables_in_public=19`, `md_app` NOLOGIN not super no BYPASSRLS, `md_owner` login. Then `systemctl stop md-server` → `inactive`, no listener on 18080 or 19464.

**Differences from the expected plan:** clone at `/home/builder/my-driver` as expected; toolchain 1.100.0 equals the one `rust-toolchain.toml` names (same two components). Note `git` as root inside the distro says "dubious ownership" for `/home/builder/my-driver` (only `builder` has `safe.directory '*'`); use `-u builder` for git.

## 3. Deviations and gaps in the runbook (every one)

1. **First image.** Section 3 starts from `C:\wsl\mydriver-base.tar` but never says how the base is made. Used `wsl --install Ubuntu-24.04 --name mydriver-base --location ... --no-launch`, set up, then `wsl --export`. (Step 1-2 above.)
2. **Windows PATH leaks into the distro** (`appendWindowsPath`): set `[interop] appendWindowsPath=false` in `/etc/wsl.conf`. Not in the runbook. (Step 2.)
3. **Package list incomplete:** `postgresql-common` (needed for the PGDG script), `gnupg`, `lsb-release`, `unzip`, `xz-utils`, `jq` added; Node.js added (not in the runbook; the repo's `tools\*.mjs` need it).
4. **`rebuild.sh` depends on the caller's umask.** It creates `/opt/md-server` (`mkdir -p`) and `conf.d/md-archive.conf` (`sed ... >`) with the umask in force; under `umask 077` PostgreSQL could not read `md-archive.conf` ("Permission denied", cluster down) and the service user could not execute `/opt/md-server/md-server` (status 203/EXEC). On a default root shell (umask 022) this does not happen; the runbook does not say to keep 022. My first two runs hit it because my script had set `umask 077` for the secrets. Fixed in the script (`umask 022` before `rebuild.sh`, `install -d -m 0755 /opt/md-server`, remove a stale `md-archive.conf` first). Worth a one-line note in the runbook and a `chmod`/`install -m` in `rebuild.sh` (not edited, out of scope).
5. **`rebuild.sh` archive target needs `wal/` owned by `postgres`.** `archive.conf` runs `rsync -a --ignore-existing %p <target>/wal/%f` as the `postgres` user; rsync creates no parent directory. `rebuild.sh` does not create `<target>/wal`, so every WAL archive would fail. The test script creates `/var/lib/md/storage-wal-test/wal` owned by `postgres`. (Not checked whether production section 6 covers it for prod; the prod script must do the same.)
6. **No password for `postgres`.** The runbook uses `MD_HOST_ADMIN_URL=postgres://postgres@127.0.0.1:5432/postgres` with a passfile, but Ubuntu/PGDG gives `postgres` no password and TCP needs scram. The script sets a random one over the local socket (stdin, not a command line) and writes the passfile. The same gap applies to production.
7. **`rebuild.sh` prints "add include_dir = ... to postgresql.conf".** Not needed: the PGDG `postgresql.conf` already has `include_dir = 'conf.d'`; the settings were read (port 15432 in force, archive settings loaded after the restart).
8. **`systemctl enable` in `rebuild.sh`** makes the unit start with the distro; for the test copy the script runs `systemctl disable md-server` so nothing starts a server unasked. (Production keeps it enabled.)
9. **Reset (section 3) wipes the clone and the build** because they live in the distro; every full reset needs re-clone, `cargo fetch` (about 3 min) and build (about 1 min). `md-test-fresh.sh` does those. A quick reset of just the database and keys is the apply script on the live distro (seconds).
10. **Disk:** `C:` went from 73 GB free to about 42 GB free while this ran. This distro's disk file is 4.4 GB, the base distro's 3.5 GB, the tar 3.1 GB (other sessions also write to `C:`). See section 5.

## 4. The test settings script (copy; the live copy is `C:\wsl\scripts\md-test-apply.sh`)

Not pasted here to keep this record short; read it from that path. It contains no real secret (keys and passwords are generated at every run and live only inside the distro).

## 5. Disk, memory, leftovers

- Disk (03:34, 2026-12-09): `C:\wsl\mydriver-test\ext4.vhdx` 4.49 GB; `C:\wsl\mydriver-base.tar` 3.07 GB (the base for any reset and for the later `mydriver-prod` import; do not delete); `C:\wsl\scripts\` a few KB. Inside the distro: `~/my-driver` 543 MB before the build plus `target`, `~/.cargo` 467 MB, `~/.rustup` 624 MB; distro filesystem 4 GB used of 1007 GB (the file grows on demand). `C:` free space fell from 73 GB to 42 GB (96 % full) during this session, partly from this work (about 11 GB at its peak with the base distro), partly from other sessions. **Free space on `C:` is low; the orchestrator should watch it.**
- The temporary distro `mydriver-base` (my own, 3.5 GB) was unregistered and `C:\wsl\mydriver-base` removed, since the tar holds the same image. `docker-desktop` was never touched.
- Memory: WSL VM limit about 15 GB, 24 cores (no `.wslconfig`); a release build of `md-server` used 3 min of CPU in 54 s. A parallel full workspace test run may need `.wslconfig` limits; not set (outside this task).
- Left running: nothing. `mydriver-test` terminated (`wsl -l -v`: `docker-desktop` Stopped, `mydriver-test` Stopped). `md-server` stopped and disabled at boot; PostgreSQL inside the distro starts when the distro is started. No `cloudflared`, no scheduled task, no Windows power, firewall or Docker setting changed, no real data or secret anywhere (keys and passwords are random and exist only inside the distro).
- Not done / not checked: the `cargo test --workspace` suite (outside the brief); the Hyper-V fallback and production distro (not created, by order).

DONE 2026-12-09 03:35
