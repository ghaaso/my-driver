#!/bin/sh
# e2e.sh - server-side checks C1, V1-V4 (and SIM with --with-sim) against the
# mydriver-test distro (INTEGRATION-PLAN section 11). Run it inside that distro.
# Each line: <id> PASS|FAIL <evidence>. Exit non-zero on the first FAIL.
#   --print-plan   list the checks and their commands; runs nothing
#   --with-sim     also run SIM (normally run from Windows; see README)
#   --self-test    int_vm_scripts_001-004 without any server
#   --ensure-up    start md-server (systemctl) and md-storage when they are down and leave them
#                  running, remembering what was started (for emu.ps1, which runs from Windows)
#   --ensure-down  stop only what --ensure-up started
# A normal run does the same around itself: it starts what is down before V1-V4 and stops, at the
# end, only what it started. md-server is a systemd unit (start and stop need root).
here=$(cd "$(dirname "$0")" && pwd)
. "$here/lib.sh"

print_plan() {
  resolve_pg_url
  for id in $CHECK_IDS; do
    printf '%s %s\n' "$id" "$(plan_text "$id")"
  done
}

check_C1() {
  if [ ! -d "$REPO_DIR" ]; then md_fail C1 "no clone at $REPO_DIR"; return 1; fi
  # resolve_pg_url exports MD_PG_URL, so the command below inherits it and does not carry it
  resolve_pg_url
  if run_cmd C1 sh -c "cd '$REPO_DIR' && cargo test --workspace --offline --locked -- --include-ignored"; then
    md_pass C1 "cargo test exit 0: $(tail_evidence "$RUN_LOG")"
  else
    md_fail C1 "cargo test exit $_rc, log $RUN_LOG: $(tail_evidence "$RUN_LOG")"; return 1
  fi
}

check_V1() {
  ensure_server V1 || return 1
  _body=$(curl -fsS "$SERVER_URL/v1/min-version" 2>&1) || { md_fail V1 "min-version unreachable: $_body"; return 1; }
  case "$_body" in
    *min_app_version*) ;;
    *) md_fail V1 "no min_app_version in: $_body"; return 1 ;;
  esac
  ensure_storage V1 || return 1
  _hex32=00000000000000000000000000000000
  _hex64=0000000000000000000000000000000000000000000000000000000000000000
  _code=$(curl -s -o /dev/null -w '%{http_code}' "$STORAGE_URL/objects/$_hex32/$_hex64")
  if [ "$_code" != 404 ]; then md_fail V1 "storage answered $_code, expected 404"; return 1; fi
  md_pass V1 "min-version $_body; storage 404"
}

check_V2() { check_loadsim V2 pairing; }
check_V3() { check_loadsim V3 day; }
check_V4() { check_loadsim V4 flag; }

check_SIM() {
  if [ "$WITH_SIM" != 1 ]; then
    md_pass SIM "not run here (Windows runs md-loadsim; use --with-sim to run the 20-household command)"
    return 0
  fi
  if [ ! -x "$LOADSIM" ]; then md_fail SIM "md-loadsim not found at $LOADSIM"; return 1; fi
  ensure_server SIM || return 1
  ensure_storage SIM || return 1
  if run_cmd SIM "$LOADSIM" --server "$SERVER_URL" --households 20 --minutes 10 --restart-at 5 --report "${SIM_REPORT:-/tmp/sim-20.json}"; then
    md_pass SIM "md-loadsim exit 0: $(tail_evidence "$RUN_LOG")"
  else
    md_fail SIM "md-loadsim exit $_rc: $(tail_evidence "$RUN_LOG")"; return 1
  fi
}

# int_vm_scripts_001-004, no server needed
self_test() {
  _bad=0
  _plan=$(print_plan)
  _ok=1
  for id in $CHECK_IDS; do printf '%s\n' "$_plan" | grep -q "^$id " || _ok=0; done
  if [ $_ok = 1 ]; then md_pass int_vm_scripts_001 "plan lists $CHECK_IDS"; else md_fail int_vm_scripts_001 "plan incomplete"; _bad=1; fi
  _l=$(md_pass x y; md_fail x y)
  case "$_l" in "x PASS y
x FAIL y") md_pass int_vm_scripts_002 "result line format" ;; *) md_fail int_vm_scripts_002 "bad format"; _bad=1 ;; esac
  _n=$(printf '%s\n' "$_plan" | grep -c 'check \(pairing\|day\|flag\)')
  if [ "$_n" = 3 ]; then md_pass int_vm_scripts_003 "V2-V4 call md-loadsim --check"; else md_fail int_vm_scripts_003 "found $_n of 3"; _bad=1; fi
  if LOADSIM=/nonexistent sh "$0" --only V2 >/dev/null 2>&1; then
    md_fail int_vm_scripts_004 "failing check exited 0"; _bad=1
  else
    md_pass int_vm_scripts_004 "first FAIL gives non-zero exit"
  fi
  return $_bad
}

WITH_SIM=0
ONLY=
MODE=run
while [ $# -gt 0 ]; do
  case "$1" in
    --print-plan) print_plan; exit 0 ;;
    --with-sim) WITH_SIM=1 ;;
    --only) shift; ONLY=$1 ;;
    --self-test) self_test; exit $? ;;
    --ensure-up) MODE=up ;;
    --ensure-down) MODE=down ;;
    *) echo "usage: e2e.sh [--print-plan|--with-sim|--only <id>|--self-test|--ensure-up|--ensure-down]" >&2; exit 2 ;;
  esac
  shift
done

case $MODE in
  up)
    # leave running whatever was started; --ensure-down stops it (an earlier call's record is kept)
    load_state
    if ensure_server UP && ensure_storage UP; then save_state; exit 0; fi
    save_state
    exit 1 ;;
  down)
    load_state
    stop_started
    rm -f "$STATE_FILE"
    exit 0 ;;
esac

# stop what this run started; keep the exit status the run had
cleanup() { _st=$?; stop_started; exit $_st; }
trap cleanup EXIT
trap 'exit 130' INT TERM

for id in $CHECK_IDS; do
  if [ -n "$ONLY" ] && [ "$ONLY" != "$id" ]; then continue; fi
  "check_$id" || exit 1
done
exit 0
