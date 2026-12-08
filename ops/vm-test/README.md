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

Output: one line per check, `<id> PASS|FAIL <evidence>`. Exit non-zero on the first FAIL.
V2-V4 call `md-loadsim --check pairing|day|flag` (path: `LOADSIM`, default
`$REPO_DIR/target/debug/md-loadsim`; `REPO_DIR` default `/home/builder/my-driver`).
The SIM runs (20 households 10 minutes with `--restart-at 5`, then 100 households 5 minutes)
are normally started from Windows; see section 11 for the commands (`--print-plan` shows them).

## Reset mydriver-test

From Windows PowerShell. Never `wsl --shutdown` (it stops every distro).

    wsl --terminate mydriver-test
    wsl --unregister mydriver-test
    wsl --import mydriver-test C:\wsl\mydriver-test C:\wsl\mydriver-base.tar

Then redo the distro's setup per `docs/ops/WSL-ENV-RECORD.md`.
