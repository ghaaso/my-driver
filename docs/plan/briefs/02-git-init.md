# Brief 02: git-init

Start line for the orchestrator: kind `run`, model **Haiku**, effort **low**. Title: `run: git-init`.

**The user has decided (decision C1, option (a), 2026-12-05):** git in place in this OneDrive folder, one initial commit of the files as they are, no remote, no push. **C2:** no session commits anything else until the user says so. You need nothing in the start message beyond this brief.

Deliverable: a git repository at `C:\Users\User\OneDrive\Documents\My Driver` with `.gitignore` and one initial commit; record in `C:\Users\User\OneDrive\Documents\My Driver\docs\harness\GIT-INIT.md`.

**Talking to the user (the user's binding rule C19).** You never address the user:
- no question dialog (`AskUserQuestion`), and no next-step question or button aimed at the user;
- you never wait on the user.

If you are blocked or need a decision, end your turn with a closing message that begins `BLOCKED:`. Address it to the orchestrator and state exactly what you need. The orchestrator gets the answer from the user and sends it to you as a message. Every user decision you need is stated in this brief: a start message that only says "read your brief and do it" is enough.

**User decisions settled on 2026-12-05** (they hold for you without any confirmation):
- C1: git in place in this folder, one initial commit, no remote, no push.
- C2: no session commits anything else until the user says so.
- C3: `.claude\settings.json` is placed only by the orchestrator, from files staged under `docs\plan\staged\`.
- C10: the orchestrator writes its own hand-over file.
- C11: the job cap is 77 M tokens for sessions 01-10 together (the user, 2026-12-05: "Raise to 77M").
- A11: sessions 04 and 06 run on Sonnet at high effort.

token limit 2.0 M (expected about 0.83 M, basis hc1-0110: Haiku extract helper, median; limit from research-tree ORCHESTRATION.md §3).

## 1. Goal and context

You are a fresh session with no other context. `My Driver` is a new Rust project for households that employ a driver. Its harness (Claude Code hooks and settings from the `harness-engineering` repo) will be installed by a later session; an auditor then needs an exact before/after diff, and later build phases need git worktrees. Your one task: initialise git and commit the current files once, so the install is one reviewable change.

## 2. The user's binding decisions (they outrank everything else in this brief)

- One session, one task. No experimentation. Nothing installed or downloaded without the user's word.
- The user's C1 decision above is your authority for creating the repository and the one commit.

## 3. Steps

1. Check: `git -C "C:\Users\User\OneDrive\Documents\My Driver" rev-parse --is-inside-work-tree` must fail (no repository yet). If a repository exists, stop and report.
2. `git init` in `C:\Users\User\OneDrive\Documents\My Driver` (default branch `main`).
3. Write `.gitignore` with the Write tool (not a shell heredoc) holding exactly these lines:
   ```
   .claude/logs/
   .claude/settings.local.json
   .harness/lane/
   .harness/lane-measure/
   target/
   docs/orchestration/work/
   ```
   (Source for the first four: `docs\scout\harness-inventory.md` line 190, kit install step 6. `target/` keeps Rust build output out of git. `docs/orchestration/work/` holds helper scratch files.)
4. `git add -A`, then list what is staged (`git diff --cached --stat`). If anything staged looks like a secret (a `.env`, a key file, credentials), stop and report instead of committing.
5. Commit with message `Initial commit: My Driver before harness install` and this trailer line: `Co-Authored-By: Claude Haiku 5.5 <noreply@anthropic.com>`. Commit identity: if no git identity is configured, copy `user.name` and `user.email` from the user's harness-engineering repository (`git -C "C:\Users\User\Documents\projects\harness-engineering" config user.name` and `... config user.email`) into **this repository's local config only** (`git config --local`). Never set global or system config, and never write the e-mail address into any file other than `.git\config`. Change no other git config beyond what `git init` writes. (Added 2026-12-05 by the orchestrator's instruction, after the first commit attempt failed for lack of an identity.)
6. Write `docs\harness\GIT-INIT.md`: the commit hash, `git log -1 --stat` output, the hash list of committed files (`git ls-files -s`), the `.gitignore` text, and the time copied from the clock. Do not commit this record file (the installer's change follows).

## 4. Must not

- No push, no remote, no `core.hooksPath`, no branches other than `main`, no worktrees.
- Do not edit any existing file. Do not touch `C:\Users\User\Documents\projects\`.
- No skills (do not load `.claude\skills\rust-*`). No helpers: every step is one command (a fresh helper costs 56-60 K tokens before work).
- Shell calls under 240 s.

## 5. Done criteria

`git status` is clean except `docs/harness/GIT-INIT.md`; one commit exists; `.gitignore` holds the six lines; the record file exists with its done line `DONE <time>` written last.

You are destroyed after the install audit (session 04) passes.

## 6. Closing message

Under 2 K tokens. The first 400 characters: outcome (DONE / BLOCKED), the commit hash, the record path, and any blocker (for example "repository already existed" or "possible secret staged: <file name only>").
