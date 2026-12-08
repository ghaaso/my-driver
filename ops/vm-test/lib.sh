#!/bin/sh
# lib.sh - shared helpers for ops/vm-test/e2e.sh (POSIX sh, LF).
# Source it; it runs nothing by itself.

PG_PORT=${PG_PORT:-15432}
SERVER_URL=${SERVER_URL:-http://127.0.0.1:18080}
STORAGE_URL=${STORAGE_URL:-http://127.0.0.1:19000}
METRICS_URL=${METRICS_URL:-http://127.0.0.1:19464}
MD_PG_URL=${MD_PG_URL:-postgres://postgres@127.0.0.1:$PG_PORT/postgres}
REPO_DIR=${REPO_DIR:-/home/builder/my-driver}
LOADSIM=${LOADSIM:-$REPO_DIR/target/debug/md-loadsim}

# ids of the checks, in run order
CHECK_IDS="C1 V1 V2 V3 V4 SIM"

# one result line: <id> PASS|FAIL <evidence>
md_pass() { printf '%s PASS %s\n' "$1" "$2"; }
md_fail() { printf '%s FAIL %s\n' "$1" "$2"; }

# plan_text <id>: the command a check runs, as text (single source for --print-plan)
plan_text() {
  case "$1" in
    C1) echo "cd $REPO_DIR && MD_PG_URL=$MD_PG_URL cargo test --workspace --offline --locked -- --include-ignored  (exit 0; run 'cargo fetch --locked' first when Cargo.lock changed)" ;;
    V1) echo "curl -fsS $SERVER_URL/v1/min-version (JSON with min_app_version); curl -o /dev/null -w '%{http_code}' $STORAGE_URL/objects/<32 hex>/<64 hex> (404)" ;;
    V2) echo "$LOADSIM --server $SERVER_URL --households 1 --minutes 1 --check pairing (PASS line)" ;;
    V3) echo "$LOADSIM --server $SERVER_URL --households 1 --minutes 1 --check day (PASS line)" ;;
    V4) echo "$LOADSIM --server $SERVER_URL --households 1 --minutes 1 --check flag (PASS line)" ;;
    SIM) echo "from Windows, with --with-sim only here: $LOADSIM --server $SERVER_URL --households 20 --minutes 10 --restart-at 5 --report C:\\my-driver-work\\sim-20.json; then --households 100 --minutes 5 --report C:\\my-driver-work\\sim-100.json (every property PASS)" ;;
    *) return 1 ;;
  esac
}

# run_cmd <id> <command...>: run, log to a file, return the exit code
run_cmd() {
  _id=$1; shift
  _log=${TMPDIR:-/tmp}/md-vm-$_id.log
  "$@" >"$_log" 2>&1
  _rc=$?
  RUN_LOG=$_log
  return $_rc
}

# tail_evidence <file>: last line of a log, one line, max 200 chars
tail_evidence() {
  tail -n 1 "$1" 2>/dev/null | cut -c1-200
}

# check_loadsim <id> <check-name>: V2-V4 body; calls md-loadsim --check
check_loadsim() {
  _id=$1; _what=$2
  if [ ! -x "$LOADSIM" ]; then
    md_fail "$_id" "md-loadsim not found at $LOADSIM (build it: cargo build -p md-loadsim)"
    return 1
  fi
  if run_cmd "$_id" "$LOADSIM" --server "$SERVER_URL" --households 1 --minutes 1 --check "$_what"; then
    md_pass "$_id" "md-loadsim --check $_what exit 0: $(tail_evidence "$RUN_LOG")"
    return 0
  fi
  md_fail "$_id" "md-loadsim --check $_what exit $_rc: $(tail_evidence "$RUN_LOG")"
  return 1
}
