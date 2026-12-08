# Brief P45b: finish the integration plan under the rulings of 2026-12-08

Start line for the orchestrator: kind `analyse`, model **Opus**, effort **high**. Title: `analyse: integration plan (P45b)`.

Deliverable: docs\plan\INTEGRATION-PLAN.md

token limit 12 M (expected about 7 M, basis hc1-0110)

Never address the user (C19); if blocked, end with a closing message that begins `BLOCKED:`. No commit, no push. Load no skill (you write no Rust). Read `docs\orchestration\ORCHESTRATION.md` in full first, then `.harness\P45-STATE.md` in full (the hand-over), then the deliverable in full. Write your own state file `.harness\P45b-STATE.md` with `Session <8 chars>, kind analyse` and `Cap 12 M tokens` before any helper. Files you may write: the deliverable, `.harness\P45b-STATE.md`, `.harness\units\P45b-*`, `.harness\briefs\P45b-*`, new or changed `md-x-int-*` / new row files under `.harness\build-plan\`. Never `.claude\settings.json`, never `docs\ops\HOME-HOSTING.md`.

**The user's words (they outrank this brief), all 2026-12-08:**
1. Original: "i think the ui and the backend is done if not all pushed to github push it, backend was done by teammate. We have to plug and wire it up, test it with virtual machines etc no wasteful testing or reviews, then host this on my own pc instead of renting services, will do through cloudflare tunning snice we dont have a static ip"
2. "my teammate wont be doing shit we'll have to handle everything thats left work accordingly i approve"
3. "start the builders as soon as the plan is done, also the devoops testing and running vms to simulate and run multiple users to catch if the app misbehaves"

What the orchestrator derived from 2 and 3 (its messages to P45, quoted in `.harness\P45-STATE.md` "Rulings received"): the four unlanded rows are ours; the plan covers everything left to a working hosted product; builders start at the DONE line with no further go; a multi-user simulation on VMs is required; installs and downloads are listed wave by wave; stay under the 80 M job cap or order waves so the first ones fit and state the shortfall.

Do: the numbered list "Work left for P45b" in `.harness\P45-STATE.md`. Write the DONE line last: it starts the builders.

Closing message under 2 K tokens: outcome, path, blockers in the first 400 characters, then the six phase-close answers (ORCHESTRATION §7).
