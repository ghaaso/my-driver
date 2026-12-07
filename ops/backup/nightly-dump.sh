#!/bin/sh
# Nightly pg_dump in custom format (ADR-004 SRV-07), plus a per-table row-count sidecar for the restore drill.
# The dump and the counts are taken in ONE snapshot: a REPEATABLE READ transaction exports its snapshot (pg_export_snapshot), pg_dump
# reads it (--snapshot) while that transaction stays open, and the counts are taken inside the same transaction, so a write during
# or after the dump cannot make the weekly drill fail falsely.
# Required: MD_DUMP_URL (libpq URL of the database, WITHOUT a password: use PGPASSFILE), MD_BACKUP_DIR. Optional: MD_PG_DUMP, MD_PSQL (tool paths).
set -eu
need() { eval "v=\${$1:-}"; [ -n "$v" ] || { echo "$0: required variable $1 is not set" >&2; exit 64; }; }
need MD_DUMP_URL
need MD_BACKUP_DIR
. "$(dirname "$0")/../lib/nopass.sh"
no_password_in MD_DUMP_URL
PG_DUMP=${MD_PG_DUMP:-pg_dump}
PSQL=${MD_PSQL:-psql}
ts=$(date -u +%Y%m%dT%H%M%SZ)
out="$MD_BACKUP_DIR/md-$ts.dump"
umask 077
mkdir -p "$MD_BACKUP_DIR"
work=$(mktemp -d)
bg=
trap 'rm -rf "$work"; rm -f "$out.part" "$out.counts.part"; [ -z "$bg" ] || kill "$bg" 2>/dev/null || true' EXIT
# The psql session: open the transaction, write the snapshot id to a file, wait until the dump is done, take the counts, commit.
{
  cat <<SQL
BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY;
SELECT pg_export_snapshot() \g '$work/snap'
SQL
  while [ -d "$work" ] && [ ! -e "$work/dumped" ]; do sleep 0.1; done
  cat <<SQL
\o '$out.counts.part'
SELECT format('SELECT %L, count(*) FROM %I.%I', schemaname || '.' || tablename, schemaname, tablename)
FROM pg_tables WHERE schemaname NOT IN ('pg_catalog', 'information_schema') ORDER BY 1 \gexec
\o
COMMIT;
SQL
} | "$PSQL" -X -At -F '|' -v ON_ERROR_STOP=1 "$MD_DUMP_URL" >/dev/null &
bg=$!
tries=0
while [ ! -s "$work/snap" ]; do
  kill -0 "$bg" 2>/dev/null || { echo "$0: could not open the snapshot transaction" >&2; exit 1; }
  tries=$((tries + 1))
  [ "$tries" -lt 600 ] || { echo "$0: the snapshot was not exported within 60 s" >&2; exit 1; }
  sleep 0.1
done
snap=$(cat "$work/snap")
case $snap in ''|*[!0-9A-F-]*) echo "$0: unexpected snapshot id" >&2; exit 1 ;; esac
"$PG_DUMP" --format=custom --no-owner --snapshot="$snap" --file="$out.part" "$MD_DUMP_URL"
: > "$work/dumped"
wait "$bg"
bg=
[ -s "$out.counts.part" ] || { echo "$0: the row-count sidecar is empty" >&2; exit 1; }
mv "$out.counts.part" "$out.counts"
mv "$out.part" "$out"
echo "$out"
