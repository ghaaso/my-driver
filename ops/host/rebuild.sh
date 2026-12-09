#!/bin/sh
# Rebuilds the application host from scripts (SRV-09). Run as root on a fresh Debian/Ubuntu host with systemd.
# Targets (written as PROPOSALS, not decided): RTO 4 hours (host rebuild plus restore), RPO 1 minute (archive_timeout 60 s).
# Steps: install PostgreSQL, create roles and database, install the WAL archiving config, install the md-server binary and a service unit,
# write an environment-file template (names only, no values). The migrations run when md-server starts, as the table owner (MD_OWNER_ROLE);
# the server then works as the non-owner md_app (NOLOGIN, NOBYPASSRLS, NOSUPERUSER) and refuses to start if that role is unsafe.
# Required: MD_HOST_ADMIN_URL (libpq URL of the local PostgreSQL superuser, no query string), MD_DB_NAME, MD_OWNER_ROLE, MD_OWNER_PASSWORD_FILE,
#           MD_SERVER_BINARY (path of the built md-server), MD_ENV_FILE (where the environment file goes), MD_STORAGE_TARGET (rsync target for WAL).
# Optional: MD_PG_CONF_DIR (default /etc/postgresql/conf.d), MD_SERVICE_USER (default md-server), MD_INSTALL_DIR (default /opt/md-server),
#           MD_SKIP_PACKAGES=1 (do not run apt-get), MD_PSQL.
set -eu
need() { eval "v=\${$1:-}"; [ -n "$v" ] || { echo "$0: required variable $1 is not set" >&2; exit 64; }; }
need MD_HOST_ADMIN_URL
need MD_DB_NAME
need MD_OWNER_ROLE
need MD_OWNER_PASSWORD_FILE
need MD_SERVER_BINARY
need MD_ENV_FILE
need MD_STORAGE_TARGET
. "$(dirname "$0")/../lib/nopass.sh"
no_password_in MD_HOST_ADMIN_URL
PSQL=${MD_PSQL:-psql}
conf_dir=${MD_PG_CONF_DIR:-/etc/postgresql/conf.d}
svc_user=${MD_SERVICE_USER:-md-server}
install_dir=${MD_INSTALL_DIR:-/opt/md-server}
here=$(cd "$(dirname "$0")" && pwd)
for n in "$MD_DB_NAME" "$MD_OWNER_ROLE" "$svc_user"; do
  case $n in *[!a-z0-9_-]*|'') echo "$0: names may only hold lower-case letters, digits, - and _" >&2; exit 64 ;; esac
done
case $MD_DB_NAME$MD_OWNER_ROLE in *-*) echo "$0: database and role names take no '-'" >&2; exit 64 ;; esac
[ -r "$MD_OWNER_PASSWORD_FILE" ] || { echo "$0: MD_OWNER_PASSWORD_FILE is not readable" >&2; exit 66; }
[ -x "$MD_SERVER_BINARY" ] || { echo "$0: MD_SERVER_BINARY is not an executable file" >&2; exit 66; }
[ "$(id -u)" = 0 ] || { echo "$0: must run as root" >&2; exit 77; }

[ "${MD_SKIP_PACKAGES:-}" = 1 ] || { apt-get update && apt-get install -y postgresql rsync; }

# md_app first, so the migrations find it: no login, no BYPASSRLS, not a superuser, owns nothing.
# The owner password is read by psql from the file; it never appears in a command line.
"$PSQL" -X -v ON_ERROR_STOP=1 "$MD_HOST_ADMIN_URL" <<SQL
\set pw \`cat "$MD_OWNER_PASSWORD_FILE"\`
DO \$\$ BEGIN
  IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'md_app') THEN
    CREATE ROLE md_app NOLOGIN NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE;
  END IF;
END \$\$;
SELECT format('CREATE ROLE %I LOGIN NOSUPERUSER NOBYPASSRLS PASSWORD %L', '$MD_OWNER_ROLE', :'pw')
WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname = '$MD_OWNER_ROLE') \gexec
GRANT md_app TO "$MD_OWNER_ROLE" WITH ADMIN OPTION;
SELECT format('CREATE DATABASE %I OWNER %I', '$MD_DB_NAME', '$MD_OWNER_ROLE')
WHERE NOT EXISTS (SELECT FROM pg_database WHERE datname = '$MD_DB_NAME') \gexec
SQL

mkdir -p "$conf_dir"
sed "s|@MD_STORAGE_TARGET@|$MD_STORAGE_TARGET|" "$here/../postgres/archive.conf" > "$conf_dir/md-archive.conf"
echo "$0: add include_dir = '$conf_dir' to postgresql.conf if it is not there, then restart PostgreSQL" >&2

id "$svc_user" >/dev/null 2>&1 || useradd --system --no-create-home --shell /usr/sbin/nologin "$svc_user"
mkdir -p "$install_dir"
install -m 0755 "$MD_SERVER_BINARY" "$install_dir/md-server"

if [ ! -e "$MD_ENV_FILE" ]; then
  umask 077
  cat > "$MD_ENV_FILE" <<ENV
# md-server environment (values go here after the rebuild; keep this file mode 0600 and out of version control)
MD_DATABASE_URL=
MD_SIGNING_KEY_FILE=
MD_ARCHIVE_URL=
MD_ARCHIVE_KEY_FILE=
MD_LISTEN_ADDR=
# optional (remove the leading # to use one)
#MD_MIN_APP_VERSION=
#MD_DB_POOL=
#MD_REVOCATION_URL=
# md-x-int-w3-shell: folder of the offline map packs (md-mapbuild output), served at /v1/packs; unset means no packs
#MD_PACK_DIR=
#MD_ATTEST_ROOTS_FILE=
#MD_ATTEST_PACKAGE=
#MD_ATTEST_CERT_SHA256=
#MD_FCM_URL=
#MD_FCM_PROJECT=
#MD_FCM_BEARER_FILE=
#MD_APNS_URL=
#MD_APNS_TOPIC=
#MD_APNS_BEARER_FILE=
ENV
  chown "root:$svc_user" "$MD_ENV_FILE"; chmod 0640 "$MD_ENV_FILE"
fi

cat > /etc/systemd/system/md-server.service <<UNIT
[Unit]
Description=My Driver server
After=network-online.target postgresql.service
Wants=network-online.target

[Service]
User=$svc_user
EnvironmentFile=$MD_ENV_FILE
ExecStart=$install_dir/md-server
Restart=on-failure
NoNewPrivileges=true
ProtectSystem=strict
ProtectHome=true
PrivateTmp=true

[Install]
WantedBy=multi-user.target
UNIT
systemctl daemon-reload
systemctl enable md-server.service
echo "$0: fill in $MD_ENV_FILE (empty optional lines may be deleted), then: systemctl start md-server"
