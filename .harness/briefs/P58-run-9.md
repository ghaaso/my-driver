# Brief P58-run-9: the real phone over USB, owner then driver

Start line for the orchestrator: kind `run`, model **Sonnet**, effort **medium**. Title: `run: P58-run-9 the real phone over USB, owner then driver`.

Deliverable: .harness/units/P58-run-9.md

token limit 6 M (expected about 3 M, basis hc1-0110)

Read first: `docs/orchestration/ORCHESTRATION.md` in full, then `.harness/briefs/P58-run-common.md` (the user's words, settled decisions, rules, guards, closing message; they hold for this run), then the PLAN sections below. The user's words outrank this brief. You never address the user; if blocked, end with `BLOCKED:` to the orchestrator.

## Goal
Run PLAN §8 run-9 parts 1-3 on the user's phone. Starts only when the orchestrator's start message says the user has met PLAN §11 O4 (USB debugging, key accepted, USB install allowed, consent given). If `adb devices -l` shows no non-emulator device in state `device`, end with `BLOCKED:` saying so.

## How
- Record model, maker, Android version, RAM, storage free (`getprop`, `cat /proc/meminfo`, `df /data`).
- `adb -s <phone> reverse tcp:18080 tcp:18080`; debug APK with `-PmdBaseUrl=http://127.0.0.1:18080` (rig of P58-run-5).
- On the phone, touch only `cc.mydriver.app` data; record every setting you change (`appops`, deviceidle, battery, airplane mode) and restore it; never factory reset; no `testharness`.
- Part 1 owner, part 2 driver as PLAN §8 lists (S7 with `am crash`; S8 with the maker's state recorded: `am get-standby-bucket cc.mydriver.app`, `dumpsys deviceidle whitelist`, `dumpsys activity exit-info cc.mydriver.app`).
- Part 3: leave the app enrolled as a driver in a household whose owner is the emulator `md-owner` (keep that AVD and the server data for run-10), off duty, `logcat -G 16M`; say in the closing message that the phone is ready for the drive.
- Measure P56's speed bars on the phone (start time, PSS, jank, network) when P56 is DONE; else record the readings without a verdict.

## Output
Deliverable: device facts, flows × steps verdicts, maker background-behaviour readings, speed-bar table, the state left for the drive. `DONE <clock time>` last.
