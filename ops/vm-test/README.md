# ops/vm-test

Server-side checks against the `mydriver-test` WSL distro (INTEGRATION-PLAN section 11,
HOME-HOSTING section 3). Ports: PostgreSQL 15432, md-server 18080, md-storage 19000,
metrics 19464; env file `/etc/md-server/md-server.env`.

Files: `e2e.sh` (run inside the distro), `lib.sh` (helpers it sources). LF line endings, POSIX sh.

## Run

    sh ops/vm-test/e2e.sh --print-plan   # list C1, V1-V4, SIM; runs nothing
    sh ops/vm-test/e2e.sh                # C1, V1-V4; SIM is reported "not run here"
    sh ops/vm-test/e2e.sh --only V1      # one check
    sh ops/vm-test/e2e.sh --with-sim     # also the 20-household md-loadsim run
    sh ops/vm-test/e2e.sh --self-test    # int_vm_scripts_001-004, no server needed
    sh ops/vm-test/e2e.sh --ensure-up    # start md-server and md-storage if down, leave them; --ensure-down stops what it started

Output: one line per check, `<id> PASS|FAIL <evidence>`. Exit non-zero on the first FAIL.
V2-V4 call `md-loadsim --check pairing|day|flag` (path: `LOADSIM`, default
`$REPO_DIR/target/debug/md-loadsim`; `REPO_DIR` default `/home/builder/my-driver`).
The SIM runs (20 households 10 minutes with `--restart-at 5`, then 100 households 5 minutes)
are normally started from Windows; see section 11 for the commands (`--print-plan` shows them).

## What the scripts set up for a run

- **PostgreSQL URL (C1).** The Rust client does not read the passfile, so a URL without a password fails
  (`password missing`). Unless `MD_PG_URL` is set, `lib.sh` builds it at run time: user `postgres`, the password
  from the `~/.pgpass` line for port `$PG_PORT` (default 15432), host and port from the environment record. The plan and
  result lines show the password as `***`; it is never written into a file. With no passfile line the URL has no
  password and one `hint:` line goes to stderr.
- **md-storage (port 19000).** No unit runs it. When nothing answers at `$STORAGE_URL`, `ensure_storage` starts
  `$STORAGE_BIN` (default `$REPO_DIR/target/debug/md-storage`) with a fresh `--dir` under `/tmp` and
  `--listen` taken from `$STORAGE_URL`, and stops it and removes the directory at exit; one that was already running
  is left alone. A missing binary is a FAIL line (`cargo build -p md-storage`).
- **md-server.** When `systemctl is-active md-server` says inactive (and nothing else answers at
  `$SERVER_URL`), the script starts the unit (needs root), says so in one `note:` line on stderr, and stops it at
  exit only if it started it. The cause of an unexplained stop in P54 (some other session using the distro) is open.
- **From Windows.** `emu.ps1` runs `wsl -d mydriver-test -u root -- sh .../e2e.sh --ensure-up` first (the step PRE),
  and `--ensure-down` at the end, which stops only what `--ensure-up` started (state in `/tmp/md-vm-test.state`).
  With `--keep` both stay up. Run by hand the same way if you want the two services without a check.

## Reset mydriver-test

From Windows PowerShell. Never `wsl --shutdown` (it stops every distro).

    wsl --terminate mydriver-test
    wsl --unregister mydriver-test
    wsl --import mydriver-test C:\wsl\mydriver-test C:\wsl\mydriver-base.tar

Then redo the distro's setup per `docs/ops/WSL-ENV-RECORD.md`.
