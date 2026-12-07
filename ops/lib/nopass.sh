# Sourced by the scripts that take a database URL. `no_password_in VAR` exits 64 when the URL held in VAR carries a password.
# Rule: a password never goes on a command line (ps shows it to every user of the host); the URL carries no password and the
# password comes from a libpq password file (PGPASSFILE, mode 0600) or a service file.
no_password_in() {
  eval "np_v=\${$1:-}"
  np_rest=${np_v#*://}
  np_auth=${np_rest%%/*}
  np_bad=
  case $np_auth in *@*) case ${np_auth%@*} in *:*) np_bad=1 ;; esac ;; esac
  case $np_v in *[Pp]assword[=]*) np_bad=1 ;; esac
  [ -z "$np_bad" ] || {
    echo "$0: $1 holds a password. A password never goes on a command line (ps shows it): leave it out of the URL and use a libpq password file (PGPASSFILE, mode 0600) or a service file" >&2
    exit 64
  }
}
