# Brief P58-run-4: multi-driver household look, recorded for the user

Start line for the orchestrator: kind `run`, model **Sonnet**, effort **high**. Title: `run: P58-run-4 multi-driver household look, recorded for the user`.

Deliverable: .harness/units/P58-run-4.md

token limit 8 M (expected about 4 M, basis hc1-0110)

Read first: `docs/orchestration/ORCHESTRATION.md` in full, then `.harness/briefs/P58-run-common.md` (the user's words, settled decisions, rules, guards, closing message; they hold for this run), then the PLAN sections below. The user's words outrank this brief. You never address the user; if blocked, end with `BLOCKED:` to the orchestrator.

## Goal
Show how the real app behaves for one household with several drivers BEFORE anything about multiple drivers is recorded or changed (the user's words; PLAN D6). Run PLAN §6.1 steps 1-15 and judge PLAN §9 M1-M14 as PASS / FAIL / OBSERVED (OBSERVED where DEFINITION has no rule; never invent a rule). Starts after P55 DONE and P58-run-3 DONE; use run-3's N (4: owner + 3 drivers; 3: the third driver simulated with `md-driver-sim enrol --invite <code>`, PLAN D5).

## How
- Fresh debug APK from the current `build` tip (P55's fixes landed); build through kit-queue in `C:/my-driver-work/p58-run-4/` (do not touch the main checkout).
- Native screens: existing `E2eTest` methods (`ops/vm-test/emu.ps1` shows the `am instrument` form and status lines). Pages: a throwaway CDP script under `C:/my-driver-work/p58-run-4/` (PLAN §5 WebView driver: `/proc/net/unix` → `adb forward ... localabstract:webview_devtools_remote_<pid>` → `/json` → `Runtime.evaluate`; locate by visible text / aria-label; tap with `adb shell input tap` at the element box from `getBoundingClientRect()` × devicePixelRatio plus the WebView offset from `uiautomator dump`). Waits are conditions with timeouts, never sleeps.
- Routes for step 6: two CSV routes (Lahore streets, 1 Hz, includes one 6-minute stop) played with `adb emu geo fix <lon> <lat>` per device.
- Allowed: restart nothing on the server. Offline in step 12 with `svc wifi disable` + `svc data disable` on that emulator, then enable.
- Artifacts (PLAN D7, §5): screenshot of every device after every step; logcat per device; server log of the window; `steps.jsonl`; per-device MP4 and a mosaic MP4 (ffmpeg, 1 frame per screenshot at 1 s each, hstack owner + drivers); `index.html`. All under `C:/my-driver-work/runs/P58-run-4/`.

## Output
Deliverable: per step what was seen (with screenshot paths), M1-M14 verdicts with evidence, faults (FATAL/ANR, wrong attribution, refused actions), the paths of `index.html` and the mosaic MP4 in its first lines so the orchestrator can open them for the user. Up to two Haiku `test` helpers for logcat and step-log extraction. `DONE <clock time>` last.
