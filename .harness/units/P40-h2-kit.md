# P40-h2-kit notes (build helper of P40)

Copied from HE `harness-kit/rust` (commit 131a78c679814c853c2ae2a4255aba7540a021c2) into `tools/kit-src/`: crates kit-core, kit-queue, kit-unit; Cargo.lock and rust-toolchain.toml unchanged; root Cargo.toml: members limited, header comment rewritten, lint/profile tables unchanged. Three comments edited (kit-core context.rs line 33, lib.rs line 28, tokens.rs line 1); no code. The NOTICE string in kit-queue/src/kit.rs names an HE path but is code (program output), left unchanged.

Commands (CARGO_TARGET_DIR=C:/my-driver-work/target-kit, log C:/my-driver-work/build.log):
- `cargo build --release --offline --locked` -> exit 0, 21 s. --locked accepted the unchanged HE lock (extra HE crates ignored); Cargo.lock byte-identical to HE's.
- `cargo test --offline --locked` -> 59 passed, 0 failed (44 kit-core, 12 kit-queue, 0+0 main, 2 + 1 other targets).

Hashes: built kit-unit 0b8501e2acc9ebcbb63f3ef2896ee6df4fee4643f1209006fec04780e824a53a; built kit-queue d8095da1a744c19089b77d5e241f129219d58e5e06d81a12e4ad759875c9019c. Shipped 03026163... / 6389f0bb... (as in the brief), confirmed equal to HE target\release. Mismatch cause tested: HE's unchanged source built into two other target folders gave two other hashes (ba09a4d4.../1d5c78f7... with -p; 0540b09c.../fe88c4bf... full workspace), so the hash follows the target folder path. Those temp target folders were deleted.

No-argument runs, all four exes: exit 64; kit-unit prints "unit: usage: kit-unit start <name> | land ..."; kit-queue prints its two-line usage. Built equals shipped.

Open points: none blocking. Debug test artefacts remain in C:/my-driver-work/target-kit (outside repo). Nothing committed; .harness/bin untouched; HE unchanged (its target folder not written).

DONE 21:16
