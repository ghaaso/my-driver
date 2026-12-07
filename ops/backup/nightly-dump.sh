#!/bin/sh
# Nightly pg_dump in custom format (ADR-004 SRV-07), plus a per-table row-count sidecar for the restore drill.
# Required: MD_DUMP_URL (libpq URL of the database), MD_BACKUP_DIR. Optional: MD_PG_DUMP, MD_PSQL (tool paths).
set -eu
need() { eval "v=\${$1:-}"; [ -n "$v" ] || { echo "$0: required variable $1 is not set" >&2; exit 64; }; }
need MD_DUMP_URL
need MD_BACKUP_DIR
PG_DUMP=${MD_PG_DUMP:-pg_dump}
PSQL=${MD_PSQL:-psql}
ts=$(date -u +%Y%m%dT%H%M%SZ)
out="$MD_BACKUP_DIR/md-$ts.dump"
umask 077
mkdir -p "$MD_BACKUP_DIR"
trap 'rm -f "$out.part" "$out.counts.part"' EXIT
"$PG_DUMP" --format=custom --no-owner --file="$out.part" "$MD_DUMP_URL"
# shortcut: counts are taken just after the dump, so a write in between makes the drill fail loudly; upgrade to an exported snapshot if that happens.
"$PSQL" -X -At -F '|' -v ON_ERROR_STOP=1 "$MD_DUMP_URL" > "$out.counts.part" <<'SQL'
SELECT format('SELECT %L, count(*) FROM %I.%I', schemaname || '.' || tablename, schemaname, tablename)
FROM pg_tables WHERE schemaname NOT IN ('pg_catalog', 'information_schema') ORDER BY 1 \gexec
SQL
mv "$out.counts.part" "$out.counts"
mv "$out.part" "$out"
echo "$out"
