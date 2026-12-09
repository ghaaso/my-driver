#!/bin/sh
# Tiered retention (PROPOSAL, not decided; change the numbers in the tier lines below):
#   dumps: every dump up to 7 days old; then the dumps made on day 01, 08, 15 or 22 up to 35 days; then day 01 up to 400 days; older ones go.
#   base backups: the newest 5 (MD_KEEP_BASE, default 5).
# Required: MD_BACKUP_DIR. Optional: MD_PRUNE_DRY_RUN=1 (only print what would go), MD_KEEP_BASE.
set -eu
need() { eval "v=\${$1:-}"; [ -n "$v" ] || { echo "$0: required variable $1 is not set" >&2; exit 64; }; }
need MD_BACKUP_DIR
keep_base=${MD_KEEP_BASE:-5}
case $keep_base in ''|*[!0-9]*) echo "$0: MD_KEEP_BASE must be a number" >&2; exit 64 ;; esac
drop() {
  if [ "${MD_PRUNE_DRY_RUN:-}" = 1 ]; then echo "would remove $1"; else rm -rf -- "$1" "$1.counts"; echo "removed $1"; fi
}
older() { [ -n "$(find "$1" -maxdepth 0 -mtime "+$2")" ]; }
for f in "$MD_BACKUP_DIR"/md-[0-9]*.dump; do
  [ -e "$f" ] || continue
  day=$(basename "$f" | cut -c10-11)
  older "$f" 7 || continue
  if ! older "$f" 35; then case $day in 01|08|15|22) continue ;; esac
  elif ! older "$f" 400; then [ "$day" = 01 ] && continue
  fi
  drop "$f"
done
ls -1d "$MD_BACKUP_DIR"/md-base-2* 2>/dev/null | sort -r | tail -n "+$((keep_base + 1))" | while IFS= read -r d; do drop "$d"; done
