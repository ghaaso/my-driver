//! Invariant tests of md-x-android-lib (MODULE-MAP section 5): ndk_inv_001..004.
//!
//! 001-003 look at the built Android libraries and need the NDK and the build tools, so they are `#[ignore]` with their reason
//! and counted; run them after `ops\android\build-lib.ps1` with `MD_ANDROID=1 cargo test -p md-ffi --offline --locked -- --include-ignored`.
//! 004 reads the build script and Cargo.toml and always runs.
//!
//! Where the tools are: `ANDROID_NDK_HOME` (llvm-objdump) and `ANDROID_HOME` (zipalign), else the paths of docs/ops/ANDROID-ENV-RECORD.md.
//! Where the libraries are: `MD_ANDROID_JNILIBS`, else `android/app/src/main/jniLibs` of the workspace.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const ABIS: [&str; 3] = ["arm64-v8a", "armeabi-v7a", "x86_64"];
const BUILD_SCRIPT: &str = include_str!("../../../../ops/android/build-lib.ps1");
const MD_FFI_MANIFEST: &str = include_str!("../../Cargo.toml");

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn gate() -> Result<(), String> {
    match std::env::var("MD_ANDROID") {
        Ok(v) if v == "1" => Ok(()),
        _ => Err("MD_ANDROID=1 is not set".to_owned()),
    }
}

fn env_or(name: &str, fallback: &str) -> PathBuf {
    std::env::var_os(name).map_or_else(|| PathBuf::from(fallback), PathBuf::from)
}

fn jni_libs() -> PathBuf {
    env_or("MD_ANDROID_JNILIBS", &root().join("android/app/src/main/jniLibs").to_string_lossy())
}

fn lib_of(abi: &str) -> PathBuf {
    jni_libs().join(abi).join("libmd_ffi.so")
}

/// `llvm-objdump` of the NDK's host toolchain.
fn llvm_objdump() -> Result<PathBuf, String> {
    let ndk = env_or("ANDROID_NDK_HOME", r"C:\Android\sdk\ndk\28.2.13676358");
    let prebuilt = ndk.join("toolchains/llvm/prebuilt");
    let hosts = fs::read_dir(&prebuilt).map_err(|e| format!("{}: {e}", prebuilt.display()))?;
    for host in hosts.flatten() {
        for name in ["llvm-objdump.exe", "llvm-objdump"] {
            let p = host.path().join("bin").join(name);
            if p.is_file() {
                return Ok(p);
            }
        }
    }
    Err(format!("no llvm-objdump under {}", prebuilt.display()))
}

/// `zipalign` of the newest build-tools folder.
fn zipalign() -> Result<PathBuf, String> {
    let sdk = env_or("ANDROID_HOME", r"C:\Android\sdk");
    let tools = sdk.join("build-tools");
    let mut versions: Vec<PathBuf> = fs::read_dir(&tools).map_err(|e| format!("{}: {e}", tools.display()))?.flatten().map(|d| d.path()).collect();
    versions.sort();
    for dir in versions.iter().rev() {
        for name in ["zipalign.exe", "zipalign"] {
            let p = dir.join(name);
            if p.is_file() {
                return Ok(p);
            }
        }
    }
    Err(format!("no zipalign under {}", tools.display()))
}

fn run(cmd: &mut Command) -> Result<(bool, String), String> {
    let out = cmd.output().map_err(|e| format!("{cmd:?}: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    Ok((out.status.success(), text))
}

/// A scratch folder that goes away with the test, also when it fails.
struct Scratch(PathBuf);
impl Scratch {
    fn new(tag: &str) -> Result<Self, String> {
        let dir = std::env::temp_dir().join(format!("md-x-android-lib-{tag}-{}", std::process::id()));
        fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(Self(dir))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn crc32(data: &[u8]) -> u32 {
    let table: Vec<u32> = (0..256u32).map(|n| (0..8).fold(n, |c, _| if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 })).collect();
    !data.iter().fold(!0u32, |c, b| table[usize::from((c as u8) ^ b)] ^ (c >> 8))
}

/// A zip archive of stored (uncompressed) entries: what an APK holds for native libraries.
fn stored_zip(entries: &[(String, Vec<u8>)]) -> Result<Vec<u8>, String> {
    fn u16le(out: &mut Vec<u8>, v: usize) -> Result<(), String> {
        out.extend_from_slice(&u16::try_from(v).map_err(|e| e.to_string())?.to_le_bytes());
        Ok(())
    }
    fn u32le(out: &mut Vec<u8>, v: usize) -> Result<(), String> {
        out.extend_from_slice(&u32::try_from(v).map_err(|e| e.to_string())?.to_le_bytes());
        Ok(())
    }
    let (mut out, mut central) = (Vec::new(), Vec::new());
    for (name, data) in entries {
        let (offset, crc) = (out.len(), crc32(data) as usize);
        // local header, then the data
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        for v in [20, 0, 0, 0, 0x21] {
            u16le(&mut out, v)?;
        }
        u32le(&mut out, crc)?;
        u32le(&mut out, data.len())?;
        u32le(&mut out, data.len())?;
        u16le(&mut out, name.len())?;
        u16le(&mut out, 0)?;
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        // central directory entry
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        for v in [20, 20, 0, 0, 0, 0x21] {
            u16le(&mut central, v)?;
        }
        u32le(&mut central, crc)?;
        u32le(&mut central, data.len())?;
        u32le(&mut central, data.len())?;
        u16le(&mut central, name.len())?;
        for v in [0, 0, 0, 0] {
            u16le(&mut central, v)?;
        }
        u32le(&mut central, 0)?;
        u32le(&mut central, offset)?;
        central.extend_from_slice(name.as_bytes());
    }
    let cd_offset = out.len();
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    for v in [0, 0, entries.len(), entries.len()] {
        u16le(&mut out, v)?;
    }
    u32le(&mut out, central.len())?;
    u32le(&mut out, cd_offset)?;
    u16le(&mut out, 0)?;
    Ok(out)
}

fn ndk_inv_001_body() -> Result<(), String> {
    gate()?;
    // (ELF class byte, e_machine) of each ABI: 32-bit ARM, 64-bit ARM, x86-64.
    let expect = |abi: &str| match abi {
        "arm64-v8a" => (2u8, 183u16),
        "armeabi-v7a" => (1, 40),
        _ => (2, 62),
    };
    for abi in ABIS {
        let dir = jni_libs().join(abi);
        let sos: Vec<String> = fs::read_dir(&dir)
            .map_err(|e| format!("{}: {e}", dir.display()))?
            .flatten()
            .map(|d| d.file_name().to_string_lossy().into_owned())
            .filter(|n| Path::new(n).extension().is_some_and(|x| x == "so"))
            .collect();
        if sos != ["libmd_ffi.so"] {
            return Err(format!("{abi}: expected exactly libmd_ffi.so, found {sos:?}"));
        }
        let bytes = fs::read(lib_of(abi)).map_err(|e| format!("{abi}: {e}"))?;
        if bytes.len() < 64 || bytes[..4] != [0x7f, b'E', b'L', b'F'] {
            return Err(format!("{abi}: not an ELF file"));
        }
        let (class, machine) = (bytes[4], u16::from_le_bytes([bytes[18], bytes[19]]));
        if (class, machine) != expect(abi) {
            return Err(format!("{abi}: ELF class {class} machine {machine}, expected {:?}", expect(abi)));
        }
    }
    Ok(())
}

fn ndk_inv_002_body() -> Result<(), String> {
    gate()?;
    let objdump = llvm_objdump()?;
    for abi in ABIS {
        let (ok, text) = run(Command::new(&objdump).arg("-p").arg(lib_of(abi)))?;
        if !ok {
            return Err(format!("{abi}: llvm-objdump failed: {text}"));
        }
        let loads: Vec<&str> = text.lines().filter(|l| l.trim_start().starts_with("LOAD")).collect();
        if loads.is_empty() {
            return Err(format!("{abi}: no LOAD segment in the llvm-objdump output"));
        }
        for line in loads {
            let exp: u32 = line
                .rsplit("align 2**")
                .next()
                .and_then(|s| s.trim().parse().ok())
                .filter(|_| line.contains("align 2**"))
                .ok_or_else(|| format!("{abi}: no alignment in `{}`", line.trim()))?;
            if exp < 14 {
                return Err(format!("{abi}: LOAD segment aligned 2**{exp}, below 2**14: `{}`", line.trim()));
            }
        }
    }
    Ok(())
}

fn ndk_inv_003_body() -> Result<(), String> {
    gate()?;
    let tool = zipalign()?;
    // The archive holding the libraries: the APK of MD_ANDROID_APK when the shell has built one, else an archive of the three
    // libraries as an APK stores them (uncompressed), aligned the way the packager does with `zipalign -P 16`.
    if let Some(apk) = std::env::var_os("MD_ANDROID_APK") {
        let (ok, text) = run(Command::new(&tool).args(["-c", "-P", "16", "4"]).arg(&apk))?;
        return if ok { Ok(()) } else { Err(format!("zipalign -c -P 16 failed on {}: {text}", Path::new(&apk).display())) };
    }
    let scratch = Scratch::new("zip")?;
    let mut entries = Vec::new();
    for abi in ABIS {
        entries.push((format!("lib/{abi}/libmd_ffi.so"), fs::read(lib_of(abi)).map_err(|e| format!("{abi}: {e}"))?));
    }
    let (raw, aligned) = (scratch.0.join("libs-raw.zip"), scratch.0.join("libs.zip"));
    fs::write(&raw, stored_zip(&entries)?).map_err(|e| e.to_string())?;
    // The check discriminates: the archive as written, with no alignment, fails it.
    let (raw_ok, _) = run(Command::new(&tool).args(["-c", "-P", "16", "4"]).arg(&raw))?;
    if raw_ok {
        return Err("zipalign -c -P 16 passed an unaligned archive, so it proves nothing here".to_owned());
    }
    let (ok, text) = run(Command::new(&tool).args(["-f", "-P", "16", "4"]).arg(&raw).arg(&aligned))?;
    if !ok {
        return Err(format!("zipalign -P 16 failed: {text}"));
    }
    let (ok, text) = run(Command::new(&tool).args(["-c", "-P", "16", "4"]).arg(&aligned))?;
    if ok { Ok(()) } else { Err(format!("zipalign -c -P 16 failed on the archive of the libraries: {text}")) }
}

fn ndk_inv_004_body() -> Result<(), String> {
    // The script builds with `phone` only: no default features, one feature list, `--offline --locked` on every cargo call.
    let build = BUILD_SCRIPT.lines().map(str::trim).find(|l| l.contains("'ndk', '-o'") || l.contains("'build', '--release'")).ok_or("no cargo ndk build line in build-lib.ps1")?;
    for need in ["'--no-default-features'", "'--features', 'phone'", "'--offline'", "'--locked'", "'--release'", "'-p', 'md-ffi'"] {
        if !build.contains(need) {
            return Err(format!("the cargo ndk build line lacks {need}: {build}"));
        }
    }
    if build.matches("'--features'").count() != 1 || build.contains("bindgen") || build.contains("--all-features") {
        return Err(format!("the cargo ndk build line enables more than `phone`: {build}"));
    }
    // The other cargo calls (the bindgen tool, clippy, the tests) are offline and locked too.
    let calls: Vec<&str> = BUILD_SCRIPT.lines().map(str::trim).filter(|l| l.starts_with("Invoke-Step") && l.contains("@('cargo'")).collect();
    if calls.len() < 3 {
        return Err(format!("expected the cargo calls of the script (bindgen, clippy, test), found {}", calls.len()));
    }
    for line in calls {
        for flag in ["'--offline'", "'--locked'"] {
            if !line.contains(flag) {
                return Err(format!("a cargo call lacks {flag}: {line}"));
            }
        }
    }
    // Cargo.toml: `phone` exists, adds nothing, and no default feature turns the generator (or anything) on.
    let manifest: Vec<&str> = MD_FFI_MANIFEST.lines().map(str::trim).collect();
    let features = manifest.iter().position(|l| *l == "[features]").ok_or("md-ffi has no [features] table")?;
    let table: Vec<&&str> = manifest[features + 1..].iter().take_while(|l| !l.starts_with('[')).filter(|l| !l.starts_with('#') && !l.is_empty()).collect();
    if !table.iter().any(|l| **l == "phone = []") {
        return Err(format!("`phone = []` is not in md-ffi's [features]: {table:?}"));
    }
    if table.iter().any(|l| l.starts_with("default")) {
        return Err(format!("md-ffi must have no default features: {table:?}"));
    }
    Ok(())
}

/// The cargo-ndk build of `md-ffi` yields one `.so` for each of arm64-v8a, armeabi-v7a and x86_64 (gated: `MD_ANDROID=1`).
#[test]
#[ignore = "gated: needs MD_ANDROID=1, the libraries built by ops/android/build-lib.ps1 and the Android tools (--include-ignored)"]
fn ndk_inv_001() {
    ndk_inv_001_body().expect("ndk_inv_001");
}

/// Every `.so` has `align 2**14` on each LOAD segment by `llvm-objdump -p` (gated: `MD_ANDROID=1`).
#[test]
#[ignore = "gated: needs MD_ANDROID=1, the libraries built by ops/android/build-lib.ps1 and the Android tools (--include-ignored)"]
fn ndk_inv_002() {
    ndk_inv_002_body().expect("ndk_inv_002");
}

/// The archive holding the libraries passes `zipalign -c -P 16` (gated: `MD_ANDROID=1`).
#[test]
#[ignore = "gated: needs MD_ANDROID=1, the libraries built by ops/android/build-lib.ps1 and the Android tools (--include-ignored)"]
fn ndk_inv_003() {
    ndk_inv_003_body().expect("ndk_inv_003");
}

/// The build runs `--offline --locked` with the `phone` feature set only.
#[test]
fn ndk_inv_004() {
    ndk_inv_004_body().expect("ndk_inv_004");
}
