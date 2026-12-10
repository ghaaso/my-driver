#!/bin/sh
# lib.sh - shared helpers for ops/vm-test/e2e.sh (POSIX sh, LF).
# Source it; it runs nothing by itself.

PG_PORT=${PG_PORT:-15432}
SERVER_URL=${SERVER_URL:-http://127.0.0.1:18080}
STORAGE_URL=${STORAGE_URL:-http://127.0.0.1:19000}
METRICS_URL=${METRICS_URL:-http://127.0.0.1:19464}
REPO_DIR=${REPO_DIR:-/home/builder/my-driver}
LOADSIM=${LOADSIM:-$REPO_DIR/target/debug/md-loadsim}
STORAGE_BIN=${STORAGE_BIN:-$REPO_DIR/target/debug/md-storage}
SERVER_UNIT=${SERVER_UNIT:-md-server}
PGPASS_FILE=${PGPASSFILE:-${HOME:-/root}/.pgpass}
# what this process (or an --ensure-up call) started, so it stops only that
STATE_FILE=${MD_VM_STATE:-/tmp/md-vm-test.state}

# ids of the checks, in run order
CHECK_IDS="C1 V1 V2 V3 V4 SIM"

# --- MD_PG_URL ------------------------------------------------------------
# Given by the caller, or built at run time from the passfile line of port $PG_PORT, user postgres
# (the Rust client does not read the passfile). The password lives only in this shell's variable:
# never in a file, a plan line or a result line (MD_PG_URL_SHOWN has *** in its place).
MD_PG_URL_GIVEN=0
[ -n "${MD_PG_URL:-}" ] && MD_PG_URL_GIVEN=1
MD_PG_URL_SHOWN=
_PG_RESOLVED=
_at=@

# pgpass_secret: the passfile's secret for 127.0.0.1 (or *), port $PG_PORT, user postgres; non-zero when none
pgpass_secret() {
  [ -r "$PGPASS_FILE" ] || return 1
  awk -F: -v port="$PG_PORT" '
    $0 !~ /^#/ && ($1 == "127.0.0.1" || $1 == "localhost" || $1 == "*") && ($2 == port || $2 == "*") && ($4 == "postgres" || $4 == "*") {
      sub(/^[^:]*:[^:]*:[^:]*:[^:]*:/, ""); print; found = 1; exit
    }
    END { exit found ? 0 : 1 }' "$PGPASS_FILE"
}

# url_encode <text>: percent-encode everything but unreserved characters
url_encode() {
  _s=$1; _o=
  while [ -n "$_s" ]; do
    _rest=${_s#?}
    _c=${_s%"$_rest"}
    case $_c in
      [A-Za-z0-9._~-]) _o=$_o$_c ;;
      *) _o=$_o$(printf '%%%02X' "'$_c") ;;
    esac
    _s=$_rest
  done
  printf '%s' "$_o"
}

# make_pg_url <userinfo>: the superuser URL of the test cluster
make_pg_url() {
  printf 'postgres://%s%s%s:%s/postgres' "$1" "$_at" 127.0.0.1 "$PG_PORT"
}

# mask_url <url>: the same URL with *** where a password stood
mask_url() {
  _scheme=${1%%://*}
  _tail=${1#*://}
  case $_tail in
    *"$_at"*) ;;
    *) printf '%s' "$1"; return 0 ;;
  esac
  _info=${_tail%%"$_at"*}
  _after=${_tail#*"$_at"}
  case $_info in
    *:*) printf '%s://%s:***%s%s' "$_scheme" "${_info%%:*}" "$_at" "$_after" ;;
    *) printf '%s' "$1" ;;
  esac
}

# resolve_pg_url: set MD_PG_URL (real) and MD_PG_URL_SHOWN (masked); once per process
resolve_pg_url() {
  [ -n "$_PG_RESOLVED" ] && return 0
  _PG_RESOLVED=1
  if [ "$MD_PG_URL_GIVEN" = 1 ]; then
    MD_PG_URL_SHOWN=$(mask_url "$MD_PG_URL")
    return 0
  fi
  if _secret=$(pgpass_secret) && [ -n "$_secret" ]; then
    MD_PG_URL=$(make_pg_url "postgres:$(url_encode "$_secret")")
    MD_PG_URL_SHOWN=$(make_pg_url "postgres:***")
  else
    MD_PG_URL=$(make_pg_url postgres)
    MD_PG_URL_SHOWN=$MD_PG_URL
    echo "hint: no passfile line for port $PG_PORT, user postgres in $PGPASS_FILE; MD_PG_URL has no password (set MD_PG_URL, or add the line to the passfile)" >&2
  fi
  _secret=
  export MD_PG_URL
}

# --- result lines ---------------------------------------------------------

# one result line: <id> PASS|FAIL <evidence>
md_pass() { printf '%s PASS %s\n' "$1" "$2"; }
md_fail() { printf '%s FAIL %s\n' "$1" "$2"; }

# note <text>: one line on stderr (stdout carries only result and plan lines)
note() { printf 'note: %s\n' "$1" >&2; }

# plan_text <id>: the command a check runs, as text (single source for --print-plan)
plan_text() {
  case "$1" in
    C1) echo "cd $REPO_DIR && MD_PG_URL=$MD_PG_URL_SHOWN cargo test --workspace --offline --locked -- --include-ignored  (exit 0; run 'cargo fetch --locked' first when Cargo.lock changed; the password comes from the passfile at run time)" ;;
    V1) echo "systemctl is-active $SERVER_UNIT (started when inactive, stopped at the end only if started here); curl -fsS $SERVER_URL/v1/min-version (JSON with min_app_version); md-storage started on $STORAGE_URL when nothing answers there (stopped at the end only if started here); curl -o /dev/null -w '%{http_code}' $STORAGE_URL/objects/<32 hex>/<64 hex> (404)" ;;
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

# --- md-server and md-storage: bring up what is down, remember what we started ---

STORAGE_PID=      # set only when this process (or the state file) started md-storage
STORAGE_DIR=      # its fresh data directory
SERVER_STARTED=0  # 1 when this process started the md-server unit

# http_code <url>: the HTTP status, 000 when nothing answers
http_code() {
  curl -s -o /dev/null --max-time 3 -w '%{http_code}' "$1" 2>/dev/null || true
}

# wait_until <seconds> <command...>: poll once a second
wait_until() {
  _n=$1; shift
  while [ "$_n" -gt 0 ]; do
    "$@" && return 0
    sleep 1
    _n=$((_n - 1))
  done
  "$@"
}

storage_answers() { [ "$(http_code "$STORAGE_URL/objects/00000000000000000000000000000000/0000000000000000000000000000000000000000000000000000000000000000")" != 000 ]; }
server_answers() { [ "$(http_code "$SERVER_URL/healthz")" = 200 ]; }

# ensure_storage <id>: md-storage answers on $STORAGE_URL afterwards, or one FAIL line and return 1
ensure_storage() {
  storage_answers && return 0
  if [ ! -x "$STORAGE_BIN" ]; then
    md_fail "$1" "nothing answers on $STORAGE_URL and md-storage is not built at $STORAGE_BIN (build it: cargo build -p md-storage)"
    return 1
  fi
  STORAGE_DIR=$(mktemp -d /tmp/md-vm-storage.XXXXXX) || { md_fail "$1" "cannot make a data directory under /tmp"; return 1; }
  _listen=${STORAGE_URL#*://}
  _listen=${_listen%%/*}
  setsid "$STORAGE_BIN" --dir "$STORAGE_DIR" --listen "$_listen" </dev/null >"$STORAGE_DIR.log" 2>&1 &
  STORAGE_PID=$!
  if wait_until 15 storage_answers; then
    note "nothing answered on $STORAGE_URL; started md-storage (pid $STORAGE_PID, data $STORAGE_DIR) for this run"
    return 0
  fi
  md_fail "$1" "md-storage started but did not answer on $STORAGE_URL within 15 s: $(tail_evidence "$STORAGE_DIR.log")"
  stop_storage
  return 1
}

stop_storage() {
  if [ -n "$STORAGE_PID" ] && [ "$(cat "/proc/$STORAGE_PID/comm" 2>/dev/null)" = md-storage ]; then
    kill "$STORAGE_PID" 2>/dev/null
    _n=10
    while [ $_n -gt 0 ] && [ -d "/proc/$STORAGE_PID" ]; do sleep 1; _n=$((_n - 1)); done
    [ -d "/proc/$STORAGE_PID" ] && kill -9 "$STORAGE_PID" 2>/dev/null
  fi
  case $STORAGE_DIR in
    /tmp/md-vm-storage.*) rm -rf "$STORAGE_DIR" "$STORAGE_DIR.log" ;;
  esac
  STORAGE_PID=
  STORAGE_DIR=
}

# ensure_server <id>: the md-server unit is active afterwards (started as root when inactive), or one FAIL line
ensure_server() {
  command -v systemctl >/dev/null 2>&1 || return 0
  systemctl is-active --quiet "$SERVER_UNIT" 2>/dev/null && return 0
  server_answers && return 0   # something else already serves it (not our unit)
  if ! systemctl start "$SERVER_UNIT" 2>/dev/null; then
    md_fail "$1" "$SERVER_UNIT is inactive and systemctl start $SERVER_UNIT failed (run as root in the distro)"
    return 1
  fi
  SERVER_STARTED=1
  if wait_until 20 server_answers; then
    note "$SERVER_UNIT was inactive; started it for this run"
    return 0
  fi
  md_fail "$1" "$SERVER_UNIT started but $SERVER_URL/healthz did not answer 200 within 20 s"
  return 1
}

stop_server() {
  [ "$SERVER_STARTED" = 1 ] && systemctl stop "$SERVER_UNIT" 2>/dev/null
  SERVER_STARTED=0
}

# stop_started: stop only what this process started
stop_started() {
  stop_storage
  stop_server
}

# save_state / load_state: carry "what we started" across separate calls (--ensure-up, then --ensure-down)
save_state() {
  if [ -z "$STORAGE_PID" ] && [ "$SERVER_STARTED" != 1 ]; then rm -f "$STATE_FILE"; return 0; fi
  {
    echo "storage_pid=$STORAGE_PID"
    echo "storage_dir=$STORAGE_DIR"
    echo "server_started=$SERVER_STARTED"
  } >"$STATE_FILE"
}

load_state() {
  [ -r "$STATE_FILE" ] || return 0
  _p=$(sed -n 's/^storage_pid=//p' "$STATE_FILE" | head -n 1)
  _d=$(sed -n 's/^storage_dir=//p' "$STATE_FILE" | head -n 1)
  _s=$(sed -n 's/^server_started=//p' "$STATE_FILE" | head -n 1)
  case $_p in ''|*[!0-9]*) _p= ;; esac
  case $_d in /tmp/md-vm-storage.*[!A-Za-z0-9.]*|/tmp/md-vm-storage.*/*) _d= ;; esac
  STORAGE_PID=$_p
  STORAGE_DIR=$_d
  [ "$_s" = 1 ] && SERVER_STARTED=1
}

# check_loadsim <id> <check-name>: V2-V4 body; calls md-loadsim --check
check_loadsim() {
  _id=$1; _what=$2
  if [ ! -x "$LOADSIM" ]; then
    md_fail "$_id" "md-loadsim not found at $LOADSIM (build it: cargo build -p md-loadsim)"
    return 1
  fi
  ensure_server "$_id" || return 1
  ensure_storage "$_id" || return 1
  if run_cmd "$_id" "$LOADSIM" --server "$SERVER_URL" --households 1 --minutes 1 --check "$_what"; then
    md_pass "$_id" "md-loadsim --check $_what exit 0: $(tail_evidence "$RUN_LOG")"
    return 0
  fi
  md_fail "$_id" "md-loadsim --check $_what exit $_rc: $(tail_evidence "$RUN_LOG")"
  return 1
}
