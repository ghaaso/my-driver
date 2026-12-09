#!/bin/sh
# Restores a custom-format dump into a NEW database (refuses an existing one).
# Required: MD_RESTORE_ADMIN_URL (libpq URL without query string, to any database of the target server; the role must be allowed to CREATE DATABASE),
#           MD_RESTORE_DB (new database name), MD_DUMP_FILE. Optional: MD_PG_RESTORE, MD_PSQL (tool paths).
set -eu
need() { eval "v=\${$1:-}"; [ -n "$v" ] || { echo "$0: required variable $1 is not set" >&2; exit 64; }; }
need MD_RESTORE_ADMIN_URL
need MD_RESTORE_DB
need MD_DUMP_FILE
. "$(dirname "$0")/../lib/nopass.sh"
no_password_in MD_RESTORE_ADMIN_URL
PG_RESTORE=${MD_PG_RESTORE:-pg_restore}
PSQL=${MD_PSQL:-psql}
case $MD_RESTORE_DB in *[!a-z0-9_]*|[0-9]*) echo "$0: MD_RESTORE_DB must be lower-case letters, digits, underscore" >&2; exit 64 ;; esac
case $MD_RESTORE_ADMIN_URL in *\?*) echo "$0: MD_RESTORE_ADMIN_URL must not have a query string" >&2; exit 64 ;; esac
[ -f "$MD_DUMP_FILE" ] || { echo "$0: dump file not found" >&2; exit 66; }
"$PSQL" -X -v ON_ERROR_STOP=1 -c "CREATE DATABASE $MD_RESTORE_DB" "$MD_RESTORE_ADMIN_URL" >/dev/null
"$PG_RESTORE" --no-owner --exit-on-error --dbname="${MD_RESTORE_ADMIN_URL%/*}/$MD_RESTORE_DB" "$MD_DUMP_FILE"
echo "restored into $MD_RESTORE_DB"
