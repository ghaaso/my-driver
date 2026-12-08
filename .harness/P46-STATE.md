Session 05456320, kind collect (P46, home hosting plan; started by the orchestrator 2026-12-08; id prefix taken from the scratchpad folder name)

Cap 10.1 M tokens

Deliverable: docs\ops\HOME-HOSTING.md

## Work in hand
Finished. The runbook is written (420 lines) and ends with a DONE line.

## Units
None (no helpers).

## Outputs
docs\ops\HOME-HOSTING.md

## Results
Choice: WSL2 Ubuntu 24.04 (systemd), PostgreSQL 17, cloudflared inside the distro; Hyper-V VM is the named fallback if the no-login reboot test fails. Blocker for real data: no storage-host service exists in the repo (open point O1). Server is Unix-only (main.rs:36). No second disk found on this PC.

## Meter
Not read (no tool reads usage for this session).

## Next step
Orchestrator: decide O1 (build a storage-host unit) and relay the user steps U1-U13 (section 8.1) before a run session starts.

DONE 2026-12-08
