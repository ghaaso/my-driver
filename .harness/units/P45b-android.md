# P45b-android: Android line facts (discovery only, no verdicts)

Marks: [code] read in a file; [cmd] shell command run in this session. Read of docs\orchestration\ORCHESTRATION.md in full done first (read-gate).

## 1. The four unlanded rows

### md-x-android-lib  (.harness\build-plan\md-x-android-lib.json)
- Row [code]: phase "B", kind build, model sonnet, needs ["md-ffi"], expected_M 4, limit_M 10, skills [], lane "android", basis "r57-0173", "gated": true.
- owns: "cargo-ndk build of md-ffi for arm64-v8a, armeabi-v7a, x86_64".
- check: tests crate md-ffi, file `crates/md-ffi/tests/it/x_android_lib.rs`, ids ndk_inv_001..004.
- Test meanings, docs\architecture\MODULE-MAP.md:534-537: 001 "yields one `.so` for each of arm64-v8a, armeabi-v7a and x86_64 (gated: `MD_ANDROID=1`)"; 002 "`align 2**14` on each LOAD segment by `llvm-objdump -p` (gated: `MD_ANDROID=1`)"; 003 "archive holding the libraries passes `zipalign -c -P 16` (gated: `MD_ANDROID=1`)"; 004 "The build runs `--offline --locked` with the `phone` feature set only".
- Exists in crates\: nothing for this row. `crates\md-ffi\tests\it\` holds ffi.rs, main.rs, surface.snap, x_core_consent.rs, x_core_records.rs, x_core_workflow.rs; no x_android_lib.rs [cmd ls]. No `phone` feature in crates\md-ffi\Cargo.toml (read in full; no [features] table).
- Git [cmd]: branches `build`, `main`, remotes origin/build, origin/main. `git log --all --oneline | grep -iE "android-lib|face-litert|x-size|md-suite"` returned no commit. The row JSON first appears in commit cb22ee2 "Save point: planning, architecture, build plan and hand-off work in progress".

### md-face-litert  (.harness\build-plan\md-face-litert.json)
- Row [code]: phase B, build, sonnet, needs ["md-face","md-c-ports"], expected 4, limit 10, skills ["W","M"] (W = unsafe-ffi, M = error-handling per docs\plan\BUILD-PLAN.md:69), lane android, basis r57-0173, gated true.
- owns: "LiteRT FFI adapter". tests: crate md-face-litert, file `crates/md-face-litert/tests/it/face_litert.rs`, ids litert_inv_001..004.
- Test meanings, MODULE-MAP.md:500-503: 001 "implements `FaceMatcher` (embedding in, score out) and passes the port's contract-test suite against a stub C API on the host"; 002 one crate-level `unsafe` statement and a SAFETY comment on every block; 003 "A model that fails to load returns a typed error, not a panic and not an unwind across the C boundary"; 004 "An embedding of the wrong length is refused with a typed error".
- Exists in crates\: a skeleton crate only. Files: Cargo.toml (deps md-types, thiserror; `[lints.rust] unsafe_code = "deny"`), src\lib.rs (4 lines: `pub mod litert; pub mod matcher;`), src\litert.rs and src\matcher.rs (2 lines each: "Module `litert` of md-face-litert: empty until its owning unit writes it."). No tests\ folder. Cargo.toml has no md-face or md-core dependency.
- `UNSAFE_ALLOWED = ["md-ffi", "md-store-sqlite", "md-face-litert"]` at crates\xtask\src\workspace.rs:44 (quoted from .harness\units\P45-int-core.md:151; not re-read in xtask).
- Git [cmd]: skeleton commits 9505bf3 "md-skeleton step A: workspace manifests", 8becf85 "md-skeleton step B: md-types, xtask, module files" touch crates\md-face-litert. No litert-specific commit.

### md-x-size  (.harness\build-plan\md-x-size.json)
- Row [code]: phase B, build, sonnet, needs ["md-x-android-lib","md-face-litert"], expected 4, limit 10, skills [], lane android, basis r57-0173, gated true.
- owns: "measures base install, LiteRT runtime, model; fails above 40 MB". tests: crate xtask, file `crates/xtask/tests/it/x_size.rs`, ids size_inv_001..004.
- Test meanings, MODULE-MAP.md:538-541: 001 fails for 40 MB plus one byte and passes for exactly 40 MB on synthetic files, "with no Android tools"; 002 report prints three figures apart: base install, LiteRT runtime, face model; 003 face model and map packs not counted in base install; 004 "measured base install of the built Android artefacts is at most 40 MB (gated: `MD_ANDROID=1`)".
- Exists in crates\: nothing for this row. crates\xtask\tests\it\ has invariants.rs, main.rs, skeleton.rs; crates\xtask\src has lib.rs, lock.rs, main.rs, manifest.rs, modules.rs, source.rs, workspace.rs. No x_size.rs, no size module.
- Git [cmd]: no commit names it.
- docs\plan\BUILD-PLAN.md:171: "`md-x-size` (base install, LiteRT, model; 16 KB alignment by `llvm-objdump` and `zipalign`)". BUILD-PLAN.md:26: "fallback is ONNX Runtime behind the same port (OPEN-RISKS AS-6)".

### md-suite  (.harness\build-plan\md-suite.json)
- Row [code]: phase "A", kind "run", model sonnet, needs ["md-ffi","md-server-api"], expected_M 1.4, limit_M 2.6, skills [], lane "suite", owns [], tests {note "runs the full suite, P9-11", ids []}, basis "hc1-0110". No "gated" field.
- BUILD-PLAN.md:44: "`md-suite` (kind run, phase A, Sonnet judged): the full suite | everything above". BUILD-PLAN.md:95: full suite is `node tools\landing-check.mjs --all` through `kit-queue`, then `MD_SLOW=1 MD_PG_URL=<docker postgres> cargo test --workspace --offline --locked` (ignored fixture tests reported), then more (line cut at 400 chars here).
- Exists in crates\: no crate (it is a run row). Git [cmd]: no commit.
- docs\plan\INTEGRATION-PLAN.md:122: "`md-suite` | full suite on the merged tip | operations: the teammate's final run | this plan runs its own full suite once (C1, C7); nothing waits".

### Why they did not land
- All three Android rows: BUILD-PLAN.md:45 "| held | `md-x-android-lib`, `md-face-litert`, `md-x-size`, `md-x-load` | Hold until the user's install OK (D3, D4) |". BUILD-PLAN.md:171 "(Hold `all-android` until the user's install OK, S2 Q3 ruling) ... They need D3 and D4". Same Hold line in docs\plan\staged\build\BUILD-STATE.md:14 and merge-note.md:26 ("Remove or edit it only on the user's install OK (download list item D3)").
- BUILD-PLAN.md:131 D3 and :132 D4 quoted in section 2 below; :129 "Nothing below is downloaded without the user's word".
- md-suite: no hold text found naming it; .harness\ORCHESTRATOR-STATE.md:33 "Backend: 73 of 77 rows landed; not landed `md-face-litert`, `md-suite`, `md-x-android-lib`, `md-x-size` (ours now)". .harness\P45-STATE.md:28 quotes the user: "my teammate wont be doing shit we'll have to handle everything thats left".
- docs\plan\INTEGRATION-PLAN.md:119-121 entry conditions: face-litert "evidence/decision: the face-checks view only ... face-checks stays `not_built`"; android-lib "operations/deploy: a real driver phone only"; x-size "none".
- INTEGRATION-PLAN.md:17 (user, 2026-12-08 22:50): Android only, iPhone parked.
- Searched archive\ : only archive\.harness\units\P40-h3-rows.md and P40-h6-index.md mention the rows (row definitions, no landing reason read).

## 2. Toolchain facts pinned in repo files

- Rust: rust-toolchain.toml `channel = "1.100.0"`, components clippy, rustfmt; Cargo.toml `rust-version = "1.100"` (:9).
- UniFFI: Cargo.toml:79 `uniffi = { version = "0.33", default-features = false }`; md-ffi adds `features = ["macro-scaffolding"]` (crates\md-ffi\Cargo.toml). ADR-001 D2 (line 67): "UniFFI (proc-macros, library mode, one pinned version). Generate Kotlin and Swift bindings ... Pin one version for the crate and the generated code".
- md-ffi crate-type: crates\md-ffi\Cargo.toml `crate-type = ["lib", "cdylib", "staticlib"]`; `[lints.rust] unsafe_code = "deny"` while lib.rs:6 has `#![allow(unsafe_code)]`.
- Release profile: Cargo.toml:97-102 `lto = true`, `codegen-units = 1`, `strip = true`, `opt-level = "s"`, `panic = "unwind"` (ADR-001:121: abort would turn core panics into process kills).
- ABIs / targets: ADR-001:116 "cargo-ndk to `jniLibs` for arm64-v8a and armeabi-v7a (low-cost 32-bit phones); x86_64 for the emulator only". BUILD-PLAN.md:131 D3: "`rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android`; Android NDK r28 or later with SDK command-line tools and platform-tools/adb; `cargo install cargo-ndk`".
- NDK / AGP: ADR-001:117 "NDK r28 or later and AGP 8.5.1 or later for the 16 KB rule, which blocks Play updates from 1 Feb 2027. A CI check runs `llvm-objdump -p` for `align 2**14` and `zipalign -c -P 16`". docs\learning\P29-learning-record.md:84-85: "NDK r28+ aligns by default. Otherwise pass `-Wl,-z,max-page-size=16384`." "AGP 8.5.1+ zip-aligns the APK."
- JDK / Gradle: BUILD-PLAN.md:133 D5 "Java 17 and Gradle" (version of Gradle not pinned; "the Android shell (UI work, parked)"). No Gradle version, no AGP pin other than "8.5.1 or later".
- API levels (minSdk/targetSdk/compileSdk): NOT pinned anywhere found. .harness\units\P42-arch.md:182 "Minimum Android and iOS versions ... no figure in these documents". Only policy facts: ADR-001:92 "Since API 31 a background start is banned, and since API 34 a location FGS created in the background throws without background location"; Slint minSdk 26 (docs\learning\P29-learning-record.md:90, an All-Rust UI option, rejected).
- Size lines: ADR-001:125 "on-device size under 40 MB, PSS under 90 MB, cold start under 5 s"; :126 ruling "the 40 MB line applies to the base install. The face model and the map tiles download after install".
- LiteRT runtime: ADR-001:224 OR-14 "FACE-04 and FACE-05 name LiteRT through its C API from the Rust core ... LiteRT is a second native library"; BUILD-PLAN.md:132 D4 "LiteRT C API prebuilt for Android, with its model". No version, file name, source URL, size or licence for the runtime in repo files searched. .harness\units\P39-read-R2-runtimes-rust.md:40 "Build from source: `scripts/build_android_library.sh`; the page names NDK r28c as the CI version. No minimum Android API is stated." (a scout report, data).
- Face model: no file name pinned. docs\product\design\FACE-CHECKS.md:67 "One MobileFaceNet-class embedding model trained with an angular-margin loss: 112x112 aligned input, 128-512 dimensions, int8 or fp16, a target of no more than 5 MB"; DEFINITION.md:355 FACE-05 "<= 5 MB"; ADR-001 CLI-11 / EDGE-AI-SOLUTIONS.md:543 "about 15 MB" model bundle (FACE-14, FACE-CHECKS.md:239). FACE-CHECKS.md:318: "MobileFaceNet) not studied: D4's model class is inferred". Licence: none stated. Model version const at crates\md-face\src\records.rs:6.
- Fallback runtime: ONNX Runtime behind the same port (AS-6); EDGE-AI-SOLUTIONS.md:162 "Its official AAR's armeabi-v7a support was **not confirmed** (H1 Q4), while LiteRT's armeabi-v7a support is documented".
- Earlier EMS toolchain record (data, not this repo): docs\orchestration\work\checklist-ship-plan.md:93 "S89 Android toolchain in the user folder `C:/Users/User/.fixflow-cache/android` ... a JDK 17.0.21 (Temurin), adb 1.0.41 (platform-tools), apksigner" (line cut at 400 chars; whether that folder exists now not checked).
- Installed-state: nothing installed was checked (no cmd run for rustup targets or SDK).

## 3. md-ffi export surface

- Pattern [code]: free function `#[uniffi::export]` at crates\md-ffi\src\bindings.rs:55-56 `pub fn echo_id128(id: Vec<u8>) -> Result<Vec<u8>, FfiError>` whose body is `guard(|| ...)` (panic catch). Objects: `#[derive(uniffi::Object)]` + `#[uniffi::export] impl` with `#[uniffi::constructor]` (Core, bindings.rs:136-142; Store :95-100; Session :235-241). Records/enums: `#[derive(uniffi::Record)]` / `uniffi::Enum` (bindings.rs:60, :176; bridge.rs:21). Foreign traits (shell implements): `#[uniffi::export(with_foreign)] pub trait LocationSourceFfi: Send + Sync { ... }` at bridge.rs:97-100; errors via `foreign_error!(...)` and `bridge!(...)` macro lines. `lib.rs:17` `uniffi::setup_scaffolding!();` (proc-macro mode, no UDL). Extension units add own `x_<area>.rs` (lib.rs:11-15 `pub mod x_consent/x_fuel/x_location/x_pay/x_workflow;`).
- Pinning test: crates\md-ffi\tests\it\ffi.rs:48-80 `ffi_inv_002`. It scans the source text of SRC (ffi.rs:10-16, `include_str!` of exactly 5 files: lib.rs, bindings.rs, bridge.rs, errors.rs, x_location.rs) for lines starting `#[uniffi::export`, `#[derive(` containing `uniffi::`, `foreign_error!(`, `bridge!(`, and the following `pub`/`impl` lines plus `    pub fn` inside an export impl; joins them and asserts equality with `include_str!("surface.snap")`. Message ffi.rs:79: "the binding surface changed: review it, then update tests/it/surface.snap".
- surface.snap: 83 lines, lines of the form `bindings.rs: pub fn echo_id128`, `bindings.rs:   pub fn new`.
- Adding an export requires [code, inferred from the above]: (a) a new line pair in surface.snap in file order, if the export is in one of those 5 files; (b) the files x_consent.rs, x_fuel.rs, x_pay.rs, x_workflow.rs are NOT in SRC, so exports in them are not seen by the snapshot (the x_pay.rs header notes other pay actions "stay md-core calls"); a new file would need a SRC entry and `const SRC: [(&str, &str); 5]` length change. Also ffi_inv_004 requires lib.rs to contain "UNSAFE STATEMENT" and forbids hand-written `unsafe` ("no hand-written `unsafe`" per md-x-core-consent row).
- Kotlin bindings generation: none. `find` for uniffi*.toml, `[[bin]]`/uniffi-bindgen across Cargo.toml files and tools\: no hit [cmd]; no uniffi.toml at root or in md-ffi. Matches .harness\units\P42b-backend-surface.md:205 "no Kotlin, Swift, Gradle file and no uniffi-bindgen binary or generated binding. md-ffi has no `[[bin]]`". No `uniffi` build-dependency; `uniffi` has `default-features = false` and the `cli` feature is not enabled.

## 4. Android / Kotlin / Gradle files in the repo

- `find` (excluding target, node_modules, .git) for `*.kt`, `*.gradle*`, `AndroidManifest.xml`, `uniffi*.toml`: zero results [cmd]. (`*.kts` covered by `*.gradle*` only if named build.gradle.kts; a settings.gradle.kts would also match; none.) docs\plan\INTEGRATION-PLAN.md:113 "No driver UI exists in the repo (U§5: no Kotlin, Swift, Dart, Android or second HTML app)".
- Android mentions are only in docs, scout reports and row JSONs.

DONE 22:58
