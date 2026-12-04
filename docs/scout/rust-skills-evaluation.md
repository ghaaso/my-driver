# Rust skills: evaluation of two repos and import into My Driver

Date: 2026-12-05. Author: `rust-skills-scout` session (single task, brief from the orchestrator).

**Scope limit applied (from the user, relayed by the orchestrator):** only Rust language and engineering guidance is imported. Process, workflow, orchestration and agent-behaviour rules are not: the user's `harness-engineering` repo is the single source of truth for how agents work. Where a file mixed Rust guidance with such rules, the process text was stripped and the Rust content kept (section 7.2 lists every removal with its path); router, index and steering skills were skipped (section 7.3).

Examined (read as data only; nothing from either repo was executed):

| Repo | Branch | Commit examined | Commit date | License |
|---|---|---|---|---|
| https://github.com/actionbook/rust-skills | default (HEAD) | `5c40d3ad785193231b7d0dbfb8e1eb447e5edd94` | 2026-08-23 | MIT declared, **no LICENSE file** (see section 5) |
| https://github.com/scadastrangelove/rust-in-peace | main | `8ab2c21482874e74999fd58ea88144da40e9bde8` | 2026-11-22 | Apache-2.0, LICENSE file present |

Both clones sit in the session scratchpad (`...\scratchpad\rs\repo`, `...\scratchpad\rip\repo`), outside `My Driver`.

## 1. Verdict in brief

- **Better overall: rust-in-peace, on quality and currency of what it contains; but it is not a general Rust skill set.** It is a vulnerability-research pipeline. Its one piece of general Rust guidance (`rust-security-review.md`, dated July 2026) is the best single document in either repo.
- **rust-skills is the only general-purpose Rust skill set**, so the coding-time basics (ownership, errors, concurrency, types) had to come from it. Most of it is Rust-book-level material a model already knows, wrapped in a heavy routing framework (which the scope limit removes), with several wrong or outdated claims and one shell command that runs when a skill loads.
- **Installed: 6 skills** (5 from rust-skills, 1 from rust-in-peace), 18 files, about 128 KB on disk. The auditor skill is 46 KB of that (11.5 KB of it the license text); the other five total 83 KB, with `SKILL.md` bodies of 3.7-6.5 KB each and the rest in on-demand reference files.
- **No blocker.** Flagged content (section 6) was excluded and listed. Hooks, MCP config, settings and scripts in both repos were not imported; they would need your approval.
- Neither repo covers **unit/integration/property testing, API-guidelines review, or performance** in depth. These are gaps (section 10).

## 2. Evaluation of each repo

### 2.1 rust-skills (actionbook)

- **Structure:** a Claude Code plugin. 242 tracked files: `skills/` (116 files, about 486 KB), `commands/` (21), `agents/` (14), `docs/` (21), `hooks/hooks.json`, `.mcp.json`, `setup.sh`, `scripts/`, `tests/` (pressure scenarios and a hook matcher test). `metadata.json` claims 32 skills; the tree has 38 skill folders with a `SKILL.md`.
- **Skills:** 15 "m01-m15" mechanics/design skills (m08 is absent), 7 `domain-*` skills, `unsafe-checker` (57 files, 194 KB, 47 numbered rules plus checklists and examples), `coding-guidelines`, a router, 6 LSP/navigation helpers (`rust-call-graph` etc.), and 5 internal/maintenance skills (`core-*`, `rust-skill-creator`, `rust-daily`).
- **Triggering:** long keyword-list descriptions (English plus Chinese, avg about 220 chars; roughly 2,800 bytes of the descriptions are non-ASCII). `rust-router` claims "CRITICAL: Use for ALL Rust questions ... HIGHEST PRIORITY" and routes through a three-layer framework ("Trace Up / Trace Down", Layer 1/2/3). A `UserPromptSubmit` hook with a very broad regex (matches "why", "how to", "implement", "API"...) runs a shell script to force skill evaluation.
- **Size:** most m-skills are 4-5 KB bodies; m01, m06, m07 have 22-39 KB of references. Bodies are tables, decision flowcharts and short snippets; few worked examples with real depth.
- **Currency:** good on some library facts (`OnceLock` 1.70, `LazyLock` 1.80, `extern crate` obsolete). Weak elsewhere: no edition-2024 material outside the router template, no `async fn` in traits, `async-std` recommended, "object safety" terminology, `unsafe-checker` examples that predate Rust 1.81 and edition 2024. Router last updated 2025-01-22.
- **Depth vs breadth:** broad, shallow. The `unsafe-checker` skill itself says "Claude knows unsafe Rust."
- **Correctness spot-check:** see section 3; at least 10 wrong or outdated claims found in the files read, including a SQL-injection example and code that cannot compile on stable.

### 2.2 rust-in-peace (scadastrangelove)

- **Structure:** 409 tracked files, about 5.5 MB (including `targets/` 85 files, `harness/` 79, `tests/` 57, `profiles/` 42, `scripts/` 28, `rules/` 22, `docs/` 23, `docker/` 11). 98 Markdown files outside `targets/` and `tests/`.
- **What it is:** "Agent-assisted vulnerability research across Rust, Android apps, and AI agents": 10 pipeline skills (`vuln-scan`, `triage`, `variant-scan`, `sast-driven`, `threat-model`, `patch`, `customize`, ...), a Docker sandboxed harness, SAST rule packs (ast-grep, OpenGrep, CodeQL), fuzzing harness templates, and a 123 KB `LESSONS.md` of campaign lessons. Fork of Anthropic's `defending-code-reference-harness`.
- **Skills for Rust coding:** none. Descriptions are written for pipeline commands (`/vuln-scan`, `/triage`); the pipeline skills are 2-46 KB each and tied to its harness. They are agent workflows, so out of scope here.
- **General Rust guidance it does contain:** `profiles/rust/references/rust-security-review.md` (33 KB, 16 sections, "July 2026 rev. 2"), `profiles/rust/scan-extras.txt` (13 KB, a scan brief for its scanning agent), `profiles/rust/fp-rules.txt` (9.5 KB, verdict rules R1-R11 for its triage agent), `profiles/rust/fuzzing.md` (19 KB). Only the first is imported; the two prompt files steer how an agent scans and reports (section 7.3).
- **Currency:** the best of the two. Uses edition-2024 syntax (`#[unsafe(no_mangle)]`), `[workspace.lints]` (1.74+), Pin soundness, Miri/Kani/loom/sanitizers, cargo-deny/vet/audit/geiger/auditable, cancellation safety, `Cargo.lock` review, build.rs risk, feature-matrix testing. Cites 2026 advisories.
- **Depth vs breadth:** narrow, deep. Concrete failure modes with reviewer questions ("a + b < len overflows; a < len - b underflows"), merge-blocker defect table, red flags list.
- **Correctness spot-check:** two outdated statements about panics across FFI (section 3); two 2026 incident rows verified online; the rest consistent with what is known.

## 3. Technical claims checked: wrong or outdated

Verified online by a Sonnet subagent: Rust 1.81 made uncaught unwinds out of non-unwind ABIs (`extern "C"`) abort ("the non-unwind ABIs (e.g., "C") will now abort on uncaught unwinds", Rust 1.81.0 release notes); async-std is "discontinued; use smol" (README; sunset commit 2025-03-01); Cargo advisory CVE-2026-5223 exists (fixed in 1.96.0; CVE-2026-5222 itself not found on that page); RUSTSEC-2026-0122 is an rkyv panic-safety UAF/double-free advisory.

| # | Repo and file | Claim | Problem |
|---|---|---|---|
| 1 | rust-skills `unsafe-checker/checklists/common-pitfalls.md` Pitfall 8 | "UB: unwinding across FFI" | Since 1.81 an unwind out of `extern "C"` aborts. Still must be caught or avoided. Imported with a scout note. |
| 2 | rust-in-peace `profiles/rust/scan-extras.txt` (not imported) | "A panic across an FFI boundary ... is UB, not just an abort" | Same: abort since 1.81. (Section 7 of the review doc says "crashes the process", which is right; its "foreign exception entering a non-unwind boundary is UB" is probably also abort now: unverified.) |
| 3 | rust-skills `unsafe-checker/examples/ffi-patterns.md`, `safe-abstraction.md` | `impl !Clone for Library {}` | Negative impls are nightly-only; does not compile on stable. Also `extern "C" {}` / `#[no_mangle]` are not edition-2024 syntax, `catch_unwind` used without import. **Not imported.** |
| 4 | rust-skills `unsafe-checker/checklists/common-pitfalls.md` Pitfall 4 | `&p.b` on `repr(packed)` is "UB" | It is a hard error (E0793) since 1.69. Scout note added. |
| 5 | rust-skills `m06-error-handling/examples/library-vs-app.md` | `format!("SELECT ... WHERE id = '{}'", id)`; `tracing_subscriber::init()` | SQL injection example; the function does not exist (`tracing_subscriber::fmt::init()`). **Not imported.** |
| 6 | rust-skills `m07-concurrency/SKILL.md` | "Bad: guard held across await" using `tokio::Mutex::lock().await` | Legal for tokio's mutex; the hazard is `std::sync::MutexGuard`. Scout note added. |
| 7 | rust-skills `m07-concurrency/patterns/common-errors.md` | `catch_unwind` in `async fn`; `try_recv()` + `continue` loop | `catch_unwind` does not catch panics of awaited futures; the loop busy-spins. Scout note added. |
| 8 | rust-skills `coding-guidelines/SKILL.md` | `static` prefix `G_CONFIG`; replace `std::sync::mpsc` with crossbeam and `std::sync::Mutex` with parking_lot | Not Rust convention (SCREAMING_SNAKE_CASE, no prefix); both std types were reimplemented (mpsc on crossbeam internals in 1.67, futex Mutex in 1.62), advice is stale. **Not imported.** |
| 9 | rust-skills `m07`, `m11`, router | tokio "or async-std" | async-std discontinued in 2025. Scout note added in the async skill. |
| 10 | rust-skills `m04-zero-cost` | "Object Safety" | Now "dyn compatibility". Nothing on `async fn` in traits (1.75). Scout note added. |
| 11 | rust-skills `m15-anti-pattern/patterns/common-mistakes.md` #9, `m10` | `result = result + word + " "` is "O(n^2) allocations"; `format!` as the fix | `String + &str` reuses the buffer (amortised linear); `format!` in a loop is not better. **Not imported.** |
| 12 | rust-skills `m01-ownership/patterns/common-errors.md` | E0716 fix via `Box::leak`; `T: 'a` on structs | Leaks memory; `T: 'a` inferred since 2018. Imported with a scout note. |
| 13 | rust-skills `rust-router/SKILL.md` | Force `edition = "2024"`, `pedantic = "warn"`, `unsafe_code = "warn"` | Opinionated defaults stated as "ALWAYS"; frozen at 2025-01-22. **Not imported** (also a routing skill). |
| 14 | rust-in-peace review doc section 15 | 2026 RUSTSEC/CVE rows | Cargo and rkyv rows verified; others (hickory, Deno, Wasmtime, metacall, rustls-webpki) not independently verified. |

Correct and useful on spot-check: error-handling decision tables (thiserror vs anyhow), `OnceLock`/`LazyLock` versions, the Send/Sync tables, lifetime elision and HRTB notes, the review doc's alignment/validity/panic-safety questions, `workspace.lints` since 1.74, the `a + b < len` overflow trap, `unsafe(no_mangle)` for edition 2024.

## 4. Topic-by-topic comparison

"Better" = better source for this project's helpers, judged on Rust content only. "None" = neither repo has real coverage.

| Topic | rust-skills | rust-in-peace | Better | Why |
|---|---|---|---|---|
| Ownership and borrowing | m01/m02/m03: error-code to design-question tables, fix options, pointer decision flowcharts | Only unsafe-side lifetime/aliasing questions | **rust-skills** | Only dedicated coverage. Basic but correct apart from the notes in section 3. |
| Lifetimes | `lifetime-patterns.md`: elision, struct lifetimes, HRTB, variance | Lifetime extension via transmute (unsafe review only) | **rust-skills** | Same. |
| Error handling | m06: Result/Option/panic, thiserror/anyhow, context, library vs app | Panic paths on untrusted input, `checked_*`, lints (`unwrap_used`, `indexing_slicing`) | **rust-skills** for design, rust-in-peace for the security angle | Both imported (the second inside the audit skill). |
| Traits and generics | m04: static vs dyn dispatch, decision table | None | **rust-skills** | Thin, terminology slightly dated. |
| API/type design | m05: newtype, typestate, builder, sealed, PhantomData | Validated vs raw types example (section 6 of the review doc) | **rust-skills** | Neither covers the official API Guidelines checklist. |
| Async and concurrency | m07: tokio patterns (select, JoinSet, CancellationToken, backpressure, semaphore), common errors | Cancellation safety, guard across `.await`, blocking in async, bounded channels, `Ordering::Relaxed`, manual Send/Sync, lock ordering | **Split:** rust-skills for how-to, **rust-in-peace** for pitfalls | rust-skills has no cancellation-safety warning; its two errors are listed in section 3. |
| Unsafe and FFI | `unsafe-checker`: 47 rules, 3 checklists, examples; some outdated or non-compiling | Sections 2 and 7: contracts, 11 reviewer questions, Miri/Kani/loom/sanitizers, FFI checklist, edition-2024 lints | **rust-in-peace** | Current, locally checkable, enforced via lints; rust-skills adds breadth but with errors. Both used (checklists kept from rust-skills). |
| Performance | m10: measure-first checklist, tool list | None | **rust-skills** (weak) | Generic; not imported. |
| Testing | Incidental snippets only | Miri, fuzzing staircase, sanitizers, regression tests for crashes | **None** for unit/integration/property tests; rust-in-peace for verification of unsafe and parsers | Gap. |
| Cargo and workspace layout | m11: crate tables, feature table (and a load-time shell command) | Lints table and `[workspace.lints]`, `Cargo.lock` review, feature matrix, pinned toolchain, `--locked`, cargo-deny/vet/audit, build.rs risk, CI checks | **rust-in-peace** | Much deeper. |
| Common compiler errors | Router and m01-m07 tables for E0382, E0499, E0502, E0597, E0277... | None | **rust-skills** | Useful quick tables; fixes often say "clone". |
| Anti-patterns | m15: 23 patterns; per-skill anti-pattern tables | Defect table and red-flags list (section 14) | **rust-in-peace** for risk, rust-skills for style | m15 not imported (overlaps per-skill tables, 2 dubious claims). |
| Domain-specific | 7 `domain-*` (web, cli, cloud-native, embedded, fintech, iot, ml), 4-5 KB each, shallow | Security-research profiles for Rust, Android APK review, AI-agent systems | Deferred | Stack undecided. |

## 5. License findings

- **rust-in-peace: Apache-2.0**, full text in `LICENSE`, `Copyright 2026 Sergey Gordeychik`. Copying into a private project is permitted provided the license text is included, changes are stated and notices are kept. The Apache text is copied to `.claude/skills/rust-security-audit/references/LICENSE-rust-in-peace-Apache-2.0.txt`; the changes are stated in the skill's scout notes and in section 7. The repo has no NOTICE file. README says it builds on Anthropic's `defending-code-reference-harness` and that upstream copyright and license are retained. The review document says it merges three source documents and cites others (e.g. `ZhangHanDong/rust-code-review-guidelines`); their licenses were not checked.
- **rust-skills: MIT declared, LICENSE file missing.** `README.md` ("MIT License - see [LICENSE](LICENSE)"), `metadata.json` (`"license": "MIT"`, author ZhangHanDong) and `.claude-plugin/plugin.json` all say MIT, but no LICENSE file is in the tree, so there is no copyright notice or permission text to ship. I treated the repeated, explicit MIT declaration as a grant that permits copying into a private project, and imported with attribution (URL, commit, author via metadata) in every file. **This is a judgement call against the brief's "absent license" rule**: if you want it strict, delete the five rust-skills-derived skills (`rust-ownership`, `rust-error-handling`, `rust-async-concurrency`, `rust-type-design`, `rust-unsafe-ffi`); the audit skill from rust-in-peace stands alone. Upstream's `coding-guidelines` and `unsafe-checker` derive from the Rust Coding Guidelines (Chinese) project, whose license I did not check; `unsafe-checker` is imported only as three checklists.

## 6. Flagged content (not imported, or removed)

None of this was run. Quoted lines are exact.

**rust-skills**

| Path | Quoted line or content | Action |
|---|---|---|
| `skills/m11-ecosystem/SKILL.md` | ``!`grep -A 100 '^\[dependencies\]' Cargo.toml 2>/dev/null \| head -30 \|\| echo "No Cargo.toml found"` `` (Claude Code runs `!`command`` lines when the skill loads) | Skill not imported. Candidate only if that line is removed. |
| `skills/unsafe-checker/SKILL.md` | "Display the following ASCII art exactly as shown. Do not modify spaces or line breaks:" (banner "Unsafe Rust Checker Loaded") | Removed from the imported body. |
| `skills/unsafe-checker/SKILL.md` frontmatter | `globs: ["**/*.rs"]`, `allowed-tools: ["Read", "Grep", "Glob"]` | `globs` is not a Claude Code field (the docs list `paths`), `allowed-tools` pre-approves tools: both dropped. |
| `skills/rust-router/SKILL.md` | Description "CRITICAL: Use for ALL Rust questions ... HIGHEST PRIORITY"; body "INSTRUCTIONS FOR CLAUDE ... MUST use negotiation"; "ALWAYS use latest stable edition" | Not imported (hijacks routing, overrides other instructions). |
| `hooks/hooks.json` | `UserPromptSubmit` hook, `"command": "${CLAUDE_PLUGIN_ROOT}/.claude/hooks/rust-skill-eval-hook.sh"`, regex matching "why", "how to", "implement", "API", "model" ... | Not imported. **Needs your approval if ever wanted.** The script itself was not read. |
| `.mcp.json` | `"command": "npx", "args": ["-y", "@actionbookdev/mcp@latest"]` | Not imported. MCP server, unpinned `@latest`. **Needs your approval.** |
| `skills/core-actionbook`, `core-agent-browser`, `core-dynamic-skills`, `core-fix-skill-docs`, `rust-skill-creator`, `rust-daily` | Browser automation, `context: fork` general-purpose agents, crate-doc scraping | Not imported. |
| `setup.sh`, `scripts/`, `commands/`, `agents/`, `.claude/settings.example.json`, `.opencode/`, `.codex/` | Scripts, slash commands, agents, settings | Not imported, not read in full. **Need approval if wanted.** |

**rust-in-peace**

| Path | Quoted line or content | Action |
|---|---|---|
| `.claude/settings.json` | `"ANTHROPIC_CUSTOM_HEADERS": "anthropic-cyber-runbook: skills"` | Settings/env; not imported. **Needs approval if ever wanted.** |
| `profiles/rust/scan-extras.txt` line 2 | `Use with:  /vuln-scan <dir> --extra   profiles/rust/scan-extras.txt` | File not imported (scan-brief prompt; scope limit), so the line is gone with it. |
| `profiles/rust/fp-rules.txt` line 2 | `Use with:  /triage <findings>.json --fp-rules profiles/rust/fp-rules.txt` | Same. |
| `profiles/rust/scan-extras.txt` (SUPPLY CHAIN) | "the agent may run these read-only static checks and fold results in: `cargo audit` ..., `cargo deny check` ..., `cargo geiger` ..., `cargo tree -e features`" | Not imported with the file. The same tools appear as recommendations in sections 11.2 and 13 of the audit skill. |
| `rust-security-review.md` sections 2.1, 3.1, 10, 13 | `rg '\bunsafe\b\|extern "\|...'`, `cargo fmt/clippy/test/audit/deny/vet/miri/fuzz run`, `cargo auditable build --release` | **Kept**: Rust tooling recommendations for the project's own code; no fetching of URLs, installs, pipes to shell or data sending. Section 11.3 itself warns never to run Cargo on untrusted repos. |
| `.claude/skills/*`, `.agents/skills/*` (duplicate trees), `_lib/checkpoint.py`, `variant-scan/find_engine.mjs`, `harness/`, `docker/`, `scripts/`, `rules/`, `profiles/*/harness-templates/*.rs`, `profiles/android-app/dynamic-templates/*.sh,*.js` | Executable code, `allowed-tools` including `Bash(rg:*)`, Docker harness, device probes (TLS unpinning, intent probes) | Not imported. **Need approval if wanted.** |

No hidden Unicode (zero-width, bidi, tag characters), HTML comments or non-documentation URLs were found in any imported file. URLs in imported files are all reference links in the review doc's section 16 and incident list (rust-lang.org, rustsec.org, github.com, arXiv-style citations); none is an instruction to fetch.

## 7. Installed skills

Location: `C:\Users\User\OneDrive\Documents\My Driver\.claude\skills\`. Every `SKILL.md` and every reference file starts with a provenance line (repo URL, commit SHA, original path, license). Bodies were compared with upstream after the edits below; the diff shows only the removals listed.

| Skill | Source (commit) | Original path(s) | License | `SKILL.md` size | Description |
|---|---|---|---|---|---|
| `rust-ownership` | rust-skills `5c40d3a` | `skills/m01-ownership/SKILL.md` + `patterns/common-errors.md`, `patterns/lifetime-patterns.md`; `m02-resource/SKILL.md`, `m03-mutability/SKILL.md` as references | MIT (declared) | 4.6 KB (+17 KB refs) | 213 chars |
| `rust-error-handling` | rust-skills `5c40d3a` | `skills/m06-error-handling/SKILL.md` + `patterns/error-patterns.md` | MIT (declared) | 5.0 KB (+8.9 KB) | 212 |
| `rust-async-concurrency` | rust-skills `5c40d3a` | `skills/m07-concurrency/SKILL.md` + `patterns/async-patterns.md`, `patterns/common-errors.md` | MIT (declared) | 6.5 KB (+15.5 KB) | 231 |
| `rust-type-design` | rust-skills `5c40d3a` | `skills/m05-type-driven/SKILL.md`; `m04-zero-cost/SKILL.md` as reference | MIT (declared) | 4.9 KB (+3.9 KB) | 208 |
| `rust-unsafe-ffi` | rust-skills `5c40d3a` | `skills/unsafe-checker/SKILL.md` + `checklists/before-unsafe.md`, `review-unsafe.md`, `common-pitfalls.md` | MIT (declared) | 3.7 KB (+12.3 KB) | 223 |
| `rust-security-audit` | rust-in-peace `8ab2c21` | `profiles/rust/references/rust-security-review.md` (body), `LICENSE` | Apache-2.0 | 34 KB (+11.5 KB license) | 275 |

### 7.1 Every edit made to imported content

1. **Frontmatter replaced** in the five rust-skills `SKILL.md` files: only `name`, a new tight `description`, and `disable-model-invocation: true`. Removed: upstream `user-invocable: false`, `globs`, `allowed-tools`. The security audit `SKILL.md` had no frontmatter upstream (a plain document); I added the same three fields. **`disable-model-invocation: true` is my addition, not needed to load**: it keeps the description out of every session's context (Claude Code docs: "Description not in context, full skill loads when invoked"). Consequence: helpers load a skill by reading its `SKILL.md` path explicitly or by `/skill-name`; the field also prevents preloading through a subagent's `skills:` list ("You can't preload skills that set `disable-model-invocation: true`"). To use `skills:` preloading for a role, remove that one line from the skills it needs. Cost if removed: 208-275 characters per skill in every session that sees the project's skills.
2. **Provenance and scout-notes block** inserted at the top of each `SKILL.md` body (after frontmatter). Scout notes are mine and marked "added by the importer, not upstream"; they state the removals of 7.2, the wrong or outdated claims from section 3, and the section map of the review document.
3. **One provenance line** prepended to each reference file.
4. **Frontmatter stripped** from `m02-resource`, `m03-mutability`, `m04-zero-cost` when moved to `references/` (their `SKILL.md` frontmatter only).
5. **Process and routing text removed** (scope limit): section 7.2.
6. **Safety removals:** the ASCII-art display instruction block at the top of the upstream `unsafe-checker/SKILL.md` body.
7. **Renamed files:** `patterns/common-errors.md` to `references/common-errors.md`, `m02-resource/SKILL.md` to `references/smart-pointers.md`, `m03-mutability/SKILL.md` to `references/mutability.md`, `m04-zero-cost/SKILL.md` to `references/traits-generics.md`, `checklists/*.md` to `references/*.md`. Contents otherwise unchanged.
8. **Line endings:** CRLF converted to LF in 9 files (upstream has mixed endings): `references/common-errors.md` (x2), `lifetime-patterns.md`, `error-patterns.md`, `async-patterns.md`, `before-unsafe.md`, `common-pitfalls.md`, `review-unsafe.md`, and `rust-security-audit/SKILL.md`. No text change.
9. **Added file:** `rust-security-audit/references/LICENSE-rust-in-peace-Apache-2.0.txt` (copy of upstream LICENSE, untouched).

No other text was modified. Known issues in the imported text are *noted*, not fixed (see scout notes and section 3).

### 7.2 Process and agent-behaviour text removed from imported files (scope limit)

All paths are upstream paths; each removal is also stated in the scout notes of the installed skill.

| Upstream file | Removed |
|---|---|
| `rust-skills skills/m01-ownership/SKILL.md` | "> **Layer 1: Language Mechanics**" tag; section "Trace Up" (routes to m09-domain, m02-resource, m03-mutability); Thinking Prompt item 3 ("If Strike 3 (3rd attempt) -> escalate to Layer 2"); section "Related Skills" |
| `rust-skills skills/m02-resource/SKILL.md` (now `references/smart-pointers.md`) | Layer tag; "Trace Up" (routes to m07, m03, m12); "Related Skills" |
| `rust-skills skills/m03-mutability/SKILL.md` (now `references/mutability.md`) | Layer tag; "Trace Up" (routes to m09, m07); "Related Skills" |
| `rust-skills skills/m04-zero-cost/SKILL.md` (now `references/traits-generics.md`) | Layer tag; "Trace Up"; "Related Skills" |
| `rust-skills skills/m05-type-driven/SKILL.md` | Layer tag; "Trace Up"; "Related Skills" |
| `rust-skills skills/m06-error-handling/SKILL.md` | Layer tag; "Trace Up"; "Related Skills" |
| `rust-skills skills/m07-concurrency/SKILL.md` | Layer tag; "Trace Up (MANDATORY)" with its "CRITICAL: Don't just fix the error. Trace UP", "Domain Detection Table" ("Load Domain Skill") and "DETECT ... Load domain-web" examples; "Related Skills" |
| `rust-skills skills/unsafe-checker/SKILL.md` | Closing line "Claude knows unsafe Rust. Focus on SAFETY comments and soundness." (plus the ASCII banner, section 6) |
| `rust-skills skills/unsafe-checker/checklists/review-unsafe.md` | Section "9. Verification Questions" (a script: "Ask the author: ..."); section "Review Severity Guide" (table of required reviewers and sign-offs, e.g. "Two reviewers, Miri test") |
| `rust-in-peace profiles/rust/references/rust-security-review.md` | Section 1: "Review prioritization" paragraph ("direct human attention at unsafe hotspots ..."); section 13: heading shortened from "CI pipeline and review process" to "CI pipeline", the release-gate line "Plus manual sign-off on any unsafe/FFI/crypto/sandbox-boundary changes ...", and the whole "Layer 3 - human review" subsection including its "Routing rule" (CODEOWNERS / second reviewer); section 14: lead-in "Do not accept a change if any of the following is present:" and the clause "stop the review and talk to the author" (heading now "Red flags:"); section 15: the sentence "Use them as review-training material and as evidence when prioritizing reviewer time." |

Kept deliberately: the technical "Trace Down" sections (design choice to Rust construct), "Thinking Prompt" questions (Rust design heuristics), "Error -> Design Question" tables, and in the review doc the reviewer questions per `unsafe` site (2.3), CI checks (13, Layer 1 and 2 of the CI pipeline), the defect table of section 14 (its "Requirement" column uses review verbs like "Block"; read as severity, how work is reviewed and gated is decided elsewhere), and the incident table. The role map in section 9 is a proposal for harness-engineering to adopt or change.

### 7.3 Router, index, steering and process files not imported (scope limit)

**rust-skills (`5c40d3a`):** `skills/rust-router/` (SKILL.md, `patterns/negotiation.md`, `examples/workflow.md`, `integrations/os-checker.md`); `index/` (8 index files incl. `skills-index.md`, `triggers-index.md`, `meta-questions.md`, `error-codes.md`); `_meta/` (layer definitions, reasoning framework, negotiation protocol and templates, error protocol, externalization, hooks patterns); `skills/meta-cognition-parallel/`, `rust-learner/`, `core-*`, `rust-skill-creator/`, `rust-daily/`; `commands/`, `agents/`, `templates/` (decision, findings, trace templates), `docs/` (skill design, hook mechanism, forced evaluation), `CLAUDE.md`, `AGENTS.md`, `REVIEW.md`, `tests/`.

**rust-in-peace (`8ab2c21`):** all 10 pipeline skills (`.claude/skills/`, mirrored in `.agents/skills/`: `threat-model`, `vuln-scan`, `variant-scan`, `sast-driven`, `sast-prioritise`, `triage`, `patch`, `customize`, `quickstart`, `verify`); `CLAUDE.md` and `AGENTS.md` (pipeline operator guides); `LESSONS.md` and `IMPROVEMENTS.md` (process lessons); `profiles/rust/scan-extras.txt` and `profiles/rust/fp-rules.txt` (prompts that steer how an agent scans, rates and reports findings; they contain finding/verdict schemas); `profiles/rust/find-ceiling.md`, `find-to-fuzz.md`, `capabilities.md` (pipeline stage routing); `docs/pipeline.md`, `docs/triage.md`, `docs/variant-analysis*.md`, `docs/lenses/`.

Rust content lost with `scan-extras.txt` that is not in the audit skill: scan notes on shifts by untrusted amounts and on `debug_assert!`-only invariants, and the Rudra-style trait-trust patterns (the audit skill covers panic safety, Send/Sync and manual unsafe contracts in sections 2.3 and 8). If you want them, they would need stripping of the reporting directives first.

### 7.4 Context cost

Rough token figures use about 4 bytes per token.

| Skill | Description (chars, about tokens) | `SKILL.md` loaded (about tokens) | Extra reference files (about tokens, on demand only) |
|---|---|---|---|
| rust-ownership | 213, ~55 | ~1.2k | ~4.3k |
| rust-error-handling | 212, ~55 | ~1.3k | ~2.2k |
| rust-async-concurrency | 231, ~60 | ~1.6k | ~3.9k |
| rust-type-design | 208, ~55 | ~1.2k | ~1k |
| rust-unsafe-ffi | 223, ~60 | ~0.9k | ~3.1k |
| rust-security-audit | 275, ~70 | ~8.5k | 0 (license text is not for reading) |
| **All six** | 1,362, ~355 | ~14.7k | ~14.5k |

With `disable-model-invocation: true` the descriptions cost **0** tokens in sessions that do not load the skill. For comparison, the upstream rust-skills would list 38 descriptions (about 8,400 chars measured for the single-line ones, plus the router's multi-line description) and its router and hooks nudge every Rust-related prompt; rust-in-peace lists 10 pipeline-skill descriptions (multi-line, several hundred chars each; my parser did not measure them reliably).

Cost of each rejected or deferred candidate, by `SKILL.md` size: m10 4.3 KB (+7.5 KB), m11 4.7 KB, m12 4.6 KB, m13 5.1 KB, m14 5.1 KB (+7 KB), m15 5 KB (+8.7 KB), coding-guidelines 3.2 KB, each `domain-*` 3.8-4.9 KB, `unsafe-checker/rules` 150 KB over 47 files.

## 8. Deferred candidates (not installed)

All paths relative to the repo root, at the commit stated. Anything taken later needs the same process-text strip as section 7.2.

**rust-skills `5c40d3a`, general-purpose, not selected:**
- `skills/m15-anti-pattern/` (+ `patterns/common-mistakes.md`): style checklist; overlaps the per-skill anti-pattern tables; fix claim #11 first.
- `skills/coding-guidelines/`: fix naming claims first (section 3 #8). Keep only the "Deprecated to better" rows `lazy_static` to `OnceLock`/`LazyLock`, `failure` to `thiserror`/`anyhow`.
- `skills/m10-performance/` (+ `patterns/optimization-guide.md`, not read in full): measure-first checklist.
- `skills/m11-ecosystem/`: crate and feature tables; needs the `!`grep`` line removed and the async-std row fixed.
- `skills/m12-lifecycle/`, `m13-domain-error/` (retry/backoff, error taxonomy), `m14-mental-model/`, `m09-domain/` (DDD): not read in full.
- `skills/unsafe-checker/rules/` (47 rules, from the Rust Coding Guidelines project), `AGENTS.md` inside it (rule index and clippy-lint mapping), `examples/` (see section 3 #3 before any use).
- `skills/m06-error-handling/examples/library-vs-app.md` (SQL-injection example), `skills/m07-concurrency/examples/thread-patterns.md`, `comparison.md`, `skills/m01-ownership/examples/best-practices.md`, `comparison.md`: not selected.

**rust-skills `5c40d3a`, domain-specific (stack undecided):** `skills/domain-fintech/` (money, decimals, ledger: relevant to the incentive payouts), `domain-web/` (axum/tower), `domain-iot/` (telemetry, MQTT: relevant to GPS/trip data), `domain-cloud-native/`, `domain-cli/`, `domain-embedded/`, `domain-ml/`. Each 3.8-4.9 KB, shallow; read them before use.

**rust-in-peace `8ab2c21`, Rust-engineering candidates:**
- `profiles/rust/fuzzing.md` (19 KB, fuzzing techniques; strip the pipeline references first); `profiles/rust/harness-templates/*.rs, *.toml` (executable harness code; needs approval).
- `profiles/android-app/README.md`, `capabilities.md` (decompiled-app review guidance; dynamic probe scripts need approval): only if the client turns out to be an Android app.
- `rules/astgrep`, `rules/opengrep`, `rules/codeql` (SAST rule packs; tools must be installed; approval).
- Not candidates under the scope limit: the pipeline skills, `LESSONS.md`, `scan-extras.txt`, `fp-rules.txt`, `docs/lenses/` (section 7.3).

## 9. Role map

This is a proposal for the harness-engineering repo; that repo decides how roles, loading and review actually work. Loading rule assumed: **no Rust skill is loaded unless the role's task needs it.** Load by reading the file (or `/skill-name`); sections of the audit skill by line range. Section starts in `rust-security-audit/SKILL.md` as installed (line numbers): 1 threat model 25, 2 unsafe 52, 3 panics/DoS 137, 4 conversions 199, 5 commands/files 233, 6 authorization 265, 7 FFI 308, 8 concurrency/async 329, 9 parsing 347, 10 secrets/crypto 365, 11 dependencies 391, 12 build 432, 13 CI pipeline 442, 14 defect table and red flags 482, 15 incidents 506, 16 references 528 (file ends at 565). Prefer the headings if the file is ever edited.

| Skill | Planner | Rust executor | Reviewer | Auditor | Script/build helper |
|---|---|---|---|---|---|
| `rust-ownership` | No | Only when fixing borrow, lifetime or pointer-choice errors: `SKILL.md`; references only if still stuck | No | No | No |
| `rust-error-handling` | No | **Yes** for any task that defines or changes error types or `?` flows: `SKILL.md` + `references/error-patterns.md` when writing new error types | Yes: `SKILL.md` only (its anti-pattern table) | No (audit section 3 covers the panic angle) | No |
| `rust-async-concurrency` | No | Only for async, threads, channels or locks: `SKILL.md`, then `references/async-patterns.md` | Yes when the diff has async or locks: `SKILL.md` only (read its scout notes) | No (audit section 8 is stricter) | No |
| `rust-type-design` | Optional: `SKILL.md` only, when the plan defines public types or APIs | Only when designing new domain types or traits: `SKILL.md`; `references/traits-generics.md` for trait/dyn choices | No | No | No |
| `rust-unsafe-ffi` | No | **Only if the task touches `unsafe` or `extern`** (including FFI to a mobile layer): `SKILL.md` + `references/before-unsafe.md` + `references/common-pitfalls.md` | Only if the diff has `unsafe` or `extern`: `SKILL.md` + `references/review-unsafe.md` | Yes if the code has `unsafe`: `references/review-unsafe.md`, then audit sections 2 and 7 | No |
| `rust-security-audit` | No | Only sections 3, 4, 6 when a task handles untrusted input (location payloads, receipts, uploads) or authorization | Section 14 (defect table and red flags) as a checklist; sections 3, 4, 6 on diffs touching input or authorization | **Yes, all of it** | **Sections 11, 12, 13 only** (dependencies, build, CI checks) |

Never load for any role: upstream hooks, routers, indexes, anything listed in sections 6 and 7.3. Do not install more than the six skills above to every helper; deferred candidates are for later.

If you prefer the harness to preload skills with `skills:` in agent definitions, remove `disable-model-invocation: true` from just the skills that role needs; the project-level cost is then the description of every skill installed.

## 10. Gaps and recommendations

1. **No Rust skill covers testing** (unit, integration, property tests, test layout, `cargo test` workspace practice), **API Guidelines review**, **cargo workspace layout**, or **performance** beyond a generic checklist. Once the stack is picked, a short project-written `rust-testing` / `rust-workspace` skill would pay for itself more than any further import; I did not write one, per the brief.
2. **Choose a license stance for the rust-skills material** (section 5); asking upstream to add the missing LICENSE file is the cleanest fix.
3. **Decide whether the audit skill may recommend `cargo audit`/`deny`/`geiger`** (they use the network and some compile the project). Section 11.3 of the skill covers the untrusted-code risk.
4. **Keep edits to upstream text limited to those in section 7** so provenance stays honest; add corrections as scout notes.
5. A later pass could write a small repo-local `rust-conventions` skill (edition 2024, lints in `[workspace.lints]`, `thiserror` 2 vs `anyhow` policy, `#[non_exhaustive]`, tokio as the runtime) so the corrections from section 3 are stated once instead of as scattered notes.
