# Operations runbook (ops/)

POSIX sh scripts. Every target (database URLs, storage host, paths) comes from environment variables; no script holds a host name, password or key. A database URL never carries a password (a script given one refuses with exit 64): the password comes from a libpq password file (`PGPASSFILE`, mode 0600) or a service file, so `ps` never shows it. `lib/nopass.sh` is that check. A script that lacks a required variable exits 64 and names it. Optional tool-path variables (`MD_PG_DUMP`, `MD_PG_RESTORE`, `MD_PSQL`, `MD_PG_BASEBACKUP`) point at a newer client when the local one is older than the server.

| Script | What | Schedule (proposal) |
|---|---|---|
| `postgres/archive.conf` | continuous WAL archiving, `archive_timeout` 60 s (SRV-07) | always on |
| `backup/base-backup.sh` | `pg_basebackup` | weekly |
| `backup/nightly-dump.sh` | `pg_dump` custom format plus a row-count sidecar | nightly |
| `backup/prune.sh` | tiered retention (the tiers are a proposal) | nightly, after the dump |
| `backup/archive-files.sh` | copies archive objects, media and backups to the storage host (SRV-32) | nightly |
| `restore/restore.sh` | restores a dump into a new, named database | on demand |
| `restore/weekly-drill.sh` | restores the latest dump into a throwaway database, compares row counts, touches the heartbeat on success only (SRV-08) | weekly |
| `monitoring/probe.sh` | black-box check of `GET /v1/min-version` from outside; non-zero when down, not 200 or slow | every minute |
| `monitoring/alerts.yml` | Prometheus symptom alert rules (error rate, latency, shedding, pool, drill heartbeat) | always on |
| `host/rebuild.sh` | rebuilds the application host (SRV-09) | disaster |

Targets (proposals, not decided): RTO 4 hours, RPO 1 minute.

Alert: the monitor raises an alarm when `MD_HEARTBEAT_FILE` is older than 8 days or missing (`monitoring/alerts.yml`, `MdRestoreDrillMissing`; the heartbeat file must be a `.prom` file in node_exporter's textfile directory named `md_drill.prom`). The nightly dump takes its row counts in the same snapshot as the dump (`pg_export_snapshot`), so a write during or after it cannot fail the drill.

Restore after a loss: run `host/rebuild.sh`, then `restore/restore.sh` into a new database, check it, and point `MD_DATABASE_URL` at it. Point-in-time recovery from the base backup plus WAL is a manual PostgreSQL procedure not scripted here.

Variables of md-server itself are listed in the environment-file template that `host/rebuild.sh` writes.
