#!/bin/sh
# Weekly restore drill (SRV-08): restores the latest dump into a throwaway database, compares the row counts per table with the
# sidecar written by nightly-dump.sh, and touches the heartbeat file ONLY on success. A missing or stale heartbeat raises the alert.
# Required: MD_BACKUP_DIR, MD_RESTORE_ADMIN_URL (see restore.sh), MD_HEARTBEAT_FILE. Optional: MD_PSQL, MD_PG_RESTORE (tool paths).
set -eu
need() { eval "v=\${$1:-}"; [ -n "$v" ] || { echo "$0: required variable $1 is not set" >&2; exit 64; }; }
need MD_BACKUP_DIR
need MD_RESTORE_ADMIN_URL
need MD_HEARTBEAT_FILE
. "$(dirname "$0")/../lib/nopass.sh"
no_password_in MD_RESTORE_ADMIN_URL
PSQL=${MD_PSQL:-psql}
here=$(cd "$(dirname "$0")" && pwd)
dump=$(ls -1 "$MD_BACKUP_DIR"/md-[0-9]*.dump 2>/dev/null | sort | tail -n 1)
[ -n "$dump" ] || { echo "$0: no dump in MD_BACKUP_DIR" >&2; exit 66; }
[ -s "$dump.counts" ] || { echo "$0: no row-count sidecar for the latest dump" >&2; exit 66; }
db="md_drill_$(date -u +%Y%m%d%H%M%S)_$$"
tmp=$(mktemp)
cleanup() {
  rm -f "$tmp"
  "$PSQL" -X -c "DROP DATABASE IF EXISTS $db WITH (FORCE)" "$MD_RESTORE_ADMIN_URL" >/dev/null 2>&1 || echo "$0: could not drop $db" >&2
}
trap cleanup EXIT
MD_RESTORE_DB=$db MD_DUMP_FILE=$dump "$here/restore.sh" >/dev/null
"$PSQL" -X -At -F '|' -v ON_ERROR_STOP=1 "${MD_RESTORE_ADMIN_URL%/*}/$db" > "$tmp" <<'SQL'
SELECT format('SELECT %L, count(*) FROM %I.%I', schemaname || '.' || tablename, schemaname, tablename)
FROM pg_tables WHERE schemaname NOT IN ('pg_catalog', 'information_schema') ORDER BY 1 \gexec
SQL
[ -s "$tmp" ] || { echo "$0: the restored database has no tables" >&2; exit 1; }
cmp -s "$tmp" "$dump.counts" || { echo "$0: row counts differ from the dump sidecar" >&2; exit 1; }
touch "$MD_HEARTBEAT_FILE"
echo "drill ok"
