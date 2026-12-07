#!/bin/sh
# Weekly base backup with pg_basebackup (ADR-004 SRV-07). Needs a role with REPLICATION.
# Required: MD_BASEBACKUP_URL (libpq URL), MD_BACKUP_DIR. Optional: MD_PG_BASEBACKUP (tool path).
set -eu
need() { eval "v=\${$1:-}"; [ -n "$v" ] || { echo "$0: required variable $1 is not set" >&2; exit 64; }; }
need MD_BASEBACKUP_URL
need MD_BACKUP_DIR
. "$(dirname "$0")/../lib/nopass.sh"
no_password_in MD_BASEBACKUP_URL
PG_BASEBACKUP=${MD_PG_BASEBACKUP:-pg_basebackup}
ts=$(date -u +%Y%m%dT%H%M%SZ)
out="$MD_BACKUP_DIR/md-base-$ts"
umask 077
mkdir -p "$MD_BACKUP_DIR"
trap 'rm -rf "$out.part"' EXIT
"$PG_BASEBACKUP" --dbname="$MD_BASEBACKUP_URL" --pgdata="$out.part" --format=tar --gzip --wal-method=stream --checkpoint=fast
mv "$out.part" "$out"
echo "$out"
