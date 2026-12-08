# Brief P45b-driver-ui-lead: driver UI design (Android app, driver role)

Start line for the orchestrator: kind `analyse`, model **Opus**, effort **high**. Title: `analyse: driver UI design`.

Deliverable: docs\design\DRIVER-UI.md

token limit 18.6 M (expected about 8.1 M, basis hc1-0110)

Never address the user (C19); if blocked, end with a closing message that begins `BLOCKED:`. No commit, no push. Read docs\orchestration\ORCHESTRATION.md in full first (a hook requires it). Helpers on Sonnet (lean-read), each with a Deliverable line and a limit line with a record-id basis; the meter in a message before their starts; no review sessions.

The user's words (they outrank this brief): 2026-12-08 about 23:10, quoted in docs\plan\INTEGRATION-PLAN.md section 0.0 ("all the owner should have to do is download the app on his phone. The driver downloads their app on the phone, and the handshake process, everything as defined in the demo video we make, it progresses onward smoothly. No extra load or setup nonsense technical stuff"); 22:50 "fuck the iphone app for now focus intensely on the andriod apps". The user's UI method (memory: classify, chain, group, aggregate, fuse, sequence, tree; X = the distinct values the system must still tell apart) and the rules "learn first before architecting", "generic UX questions go to skills", "show design substance before build" apply.

Goal: design the driver side of the one Android app (INTEGRATION-PLAN sections 8 item 8, 8.1, 8.2), learning first from: docs\design\DEMO-VIDEO-FLOW.md (P48; the source of the pairing flow; if it has no DONE line yet, wait for it before concluding the pairing screens), docs\learning\P42-ui-learning-record.md (DR-01..DR-34), the P44 driver scenarios, prototype\showcase\js\screens.js (`d-*` sketches), docs\design\showcase\STORYBOARD.md, docs\design\UI-PLAN.md, and the owner UI in prototype\owner-ui\ (the same technique: HTML pages in the app's WebView over window.MD_FFI, contract K1/K2/K9 of the plan; decision D3). Output: the design (screens, technique and X per spot, flows from install to a working day) and the build rows for it under .harness\build-plan\ (kind build, Sonnet, owned files under prototype\driver-ui\, one check each), priced from measured records. Skills: the design skills of ORCHESTRATION section 13 (picture case: ux-designer, ui-ux-pro-max look-up only, web-design-guidelines), by name; load no other skill; no Rust skill.

Closing message under 2 K tokens: outcome, path, blockers first; the design substance (technique and X per spot) for the orchestrator to show the user before any build starts; then the six phase-close answers.
