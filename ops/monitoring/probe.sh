#!/bin/sh
# Black-box probe (SRV-20): calls GET /v1/min-version from outside and exits non-zero when the server is down, answers anything but
# 200, or answers slower than the limit. Run it from a host that is NOT the application host, every minute, and alert on its failure.
# Required: MD_PROBE_BASE_URL (for example the public https address, no trailing path). Optional: MD_PROBE_MAX_SECONDS (default 2), MD_CURL (tool path).
set -eu
need() { eval "v=\${$1:-}"; [ -n "$v" ] || { echo "$0: required variable $1 is not set" >&2; exit 64; }; }
need MD_PROBE_BASE_URL
CURL=${MD_CURL:-curl}
max=${MD_PROBE_MAX_SECONDS:-2}
case $max in ''|*[!0-9.]*) echo "$0: MD_PROBE_MAX_SECONDS must be a number" >&2; exit 64 ;; esac
# --max-time caps the wait a little above the limit, so a hung server fails the probe instead of hanging it.
cap=$(awk -v m="$max" 'BEGIN { printf "%d", m + 5 }')
result=$("$CURL" -sS -o /dev/null -w '%{http_code} %{time_total}' --max-time "$cap" "$MD_PROBE_BASE_URL/v1/min-version") || { echo "$0: the server did not answer" >&2; exit 2; }
code=${result% *}
secs=${result#* }
[ "$code" = 200 ] || { echo "$0: min-version answered HTTP $code" >&2; exit 3; }
awk -v s="$secs" -v m="$max" 'BEGIN { exit !(s + 0 <= m + 0) }' || { echo "$0: min-version took $secs s, over the limit of $max s" >&2; exit 4; }
echo "probe ok ($secs s)"
