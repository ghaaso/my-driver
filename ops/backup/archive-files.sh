#!/bin/sh
# Copies the archive objects, the media and the backups to the storage host (SRV-32: backups cover the database and the files).
# Required: MD_ARCHIVE_DIR, MD_MEDIA_DIR, MD_BACKUP_DIR, MD_STORAGE_TARGET (an rsync target such as user@host:/path, from the environment).
# Never deletes on the target. The ssh key and options come from RSYNC_RSH or the user's ssh config.
set -eu
need() { eval "v=\${$1:-}"; [ -n "$v" ] || { echo "$0: required variable $1 is not set" >&2; exit 64; }; }
need MD_ARCHIVE_DIR
need MD_MEDIA_DIR
need MD_BACKUP_DIR
need MD_STORAGE_TARGET
for pair in "archive:$MD_ARCHIVE_DIR" "media:$MD_MEDIA_DIR" "backups:$MD_BACKUP_DIR"; do
  rsync -a -- "${pair#*:}/" "$MD_STORAGE_TARGET/${pair%%:*}/"
done
