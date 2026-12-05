# Tools and disk inventory (2026-12-05, 17:43 +05:00)

History: this is a snapshot of the original PC, not of the teammate's. A teammate runs the same commands on their own PC; the Rust build needs the tools listed here (see `tools\kit-src\BUILD.md`).

Deliverable: `docs\harness\TOOLS-INVENTORY.md`. Commands run as listed; output copied as returned (first 3 lines, or the error). Nothing installed, downloaded or changed. "where.exe" printing `INFO: Could not find files` means the tool is not on PATH, which is recorded as found no.

| command | output (first 3 lines) | found yes/no |
|---|---|---|
| `Get-PSDrive -PSProvider FileSystem` | `C  UsedGB 867.6  FreeGB 62.8  TotalGB 930.4` (only drive listed) | yes (C: only) |
| `$env:USERPROFILE\.cargo\registry` size | `592.8 MB` | yes |
| `rustup show` | `Default host: x86_64-pc-windows-msvc` / `1.100.0-x86_64-pc-windows-msvc (active, default)` | yes |
| `rustup target list --installed` | `wasm32-unknown-unknown` / `x86_64-pc-windows-msvc` | yes |
| `cargo --list` (nextest) | not in list | no |
| `cargo --list` (mutants) | not in list | no |
| `cargo --list` (audit) | not in list | no |
| `cargo --list` (deny) | not in list | no |
| `cargo --list` (other of note) | `tauri` and `miri` listed as installed commands | yes (tauri, miri) |
| vswhere (VC x86/x64 tools) | `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools` | yes |
| `where.exe link.exe` | `INFO: Could not find files for the given pattern(s).` | no (on PATH; the BuildTools install above is present) |
| `$env:ANDROID_HOME` | empty | no |
| `$env:ANDROID_SDK_ROOT` | empty | no |
| `$env:ANDROID_NDK_HOME` | empty | no |
| `where.exe adb` | `INFO: Could not find files for the given pattern(s).` | no |
| `where.exe sdkmanager` | `INFO: Could not find files for the given pattern(s).` | no |
| `%LOCALAPPDATA%\Android\Sdk` | `no Sdk folder` (no ndk folder either) | no |
| `java -version` | `The term 'java' is not recognized ...` | no |
| `where.exe gradle` | `INFO: Could not find files for the given pattern(s).` | no |
| `docker --version` | `Docker version 29.9.2, build a82e528` | yes |
| `where.exe psql` | `INFO: Could not find files for the given pattern(s).` | no |
| `psql --version` | `The term 'psql' is not recognized ...` | no |
| `where.exe sqlite3` | `INFO: Could not find files for the given pattern(s).` | no |
| `where.exe redis-server` | `INFO: Could not find files for the given pattern(s).` | no |
| `node --version` | `v24.22.1` | yes |
| `npm --version` | `11.19.1` | yes |
| `git --version` | `git version 2.56.0.windows.4` | yes |
| `python --version` | `Python was not found; run without arguments to install from the Microsoft Store ...` (Store alias only) | no |
| `where.exe flutter` | `INFO: Could not find files for the given pattern(s).` | no |
| `where.exe cargo-tauri` | `cargo-tauri.exe` in the user's `.cargo\bin` folder (path from `where`) | yes |

## Summary for the orchestrator

- **Disk:** C: has 62.8 GB free of 930.4 GB. At up to 16 GB per builder compile folder, that is room for about three full builders before the disk is out. Target folders need space planned before parallel builds.
- **Rust:** toolchain 1.100.0 (MSVC), with the wasm32 and x86_64 MSVC targets. Not installed: cargo-nextest, cargo-mutants, cargo-audit, cargo-deny.
- **Linker:** Visual Studio 2022 Build Tools with VC tools is present, but `link.exe` is not on PATH (needs a developer shell or PATH setup before Rust builds).
- **Android:** not present (no SDK, no NDK, no adb, no sdkmanager, no environment variables).
- **Java and Gradle:** not present.
- **Server and data:** Docker present; PostgreSQL (psql), SQLite and Redis not present.
- **Other:** Node, npm, git present; Python not present (Store alias only); Flutter not present; cargo-tauri present.

DONE 2026-12-05 17:43
