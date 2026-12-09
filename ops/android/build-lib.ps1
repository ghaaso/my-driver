<#
.SYNOPSIS
  Builds the phone library (md-ffi, `phone` feature) for Android and generates the Kotlin bindings.

.DESCRIPTION
  1. cargo ndk, release profile, for arm64-v8a, armeabi-v7a and x86_64, into android/app/src/main/jniLibs/<abi>/libmd_ffi.so.
  2. Builds the host tool crates/md-ffi/src/bin/uniffi-bindgen.rs (md-ffi feature `bindgen`) and the host build of md-ffi,
     and runs the tool over that host library (library mode) to write the Kotlin bindings into android/app/src/main/java
     (package uniffi.md_ffi). The Android release libraries are stripped and carry no UniFFI metadata to read.
  3. With -Check: clippy (-D warnings) and the md-ffi tests.

  Every cargo call runs --offline --locked (nothing is downloaded; ndk_inv_004) and, unless -NoQueue is given, through the
  kit queue (.harness/bin/kit-queue.exe) so it shares the heavy-job slots. The outputs (the .so files and the bindings) are
  build outputs; nothing in this script commits them.

  Tool locations come from JAVA_HOME, ANDROID_HOME and ANDROID_NDK_HOME; when one is unset the path recorded in
  docs/ops/ANDROID-ENV-RECORD.md is used. No emulator is started and nothing is installed.

.PARAMETER TargetDir
  Cargo target folder (default: CARGO_TARGET_DIR, else C:\my-driver-work\target-android-lib; keep it outside OneDrive).

.PARAMETER NoQueue
  Run cargo directly, not through the kit queue.

.PARAMETER SkipBindings
  Build the three libraries only.

.PARAMETER Check
  Also run clippy -D warnings and the md-ffi tests (both --offline --locked).

.PARAMETER QueueLabel
  The label given to the kit queue (default md-x-android-lib).
#>
[CmdletBinding()]
param(
    [string]$TargetDir = $env:CARGO_TARGET_DIR,
    [switch]$NoQueue,
    [switch]$SkipBindings,
    [switch]$Check,
    [string]$QueueLabel = 'md-x-android-lib'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$Abis = @('arm64-v8a', 'armeabi-v7a', 'x86_64')
$JniLibs = Join-Path $RepoRoot 'android\app\src\main\jniLibs'
$KotlinOut = Join-Path $RepoRoot 'android\app\src\main\java'

# Tool locations: the environment first, the recorded paths otherwise.
if (-not $env:JAVA_HOME) { $env:JAVA_HOME = 'C:\Android\jdk-17' }
if (-not $env:ANDROID_HOME) { $env:ANDROID_HOME = 'C:\Android\sdk' }
if (-not $env:ANDROID_NDK_HOME) { $env:ANDROID_NDK_HOME = 'C:\Android\sdk\ndk\28.2.13676358' }
if (-not $TargetDir) { $TargetDir = 'C:\my-driver-work\target-android-lib' }
$env:CARGO_TARGET_DIR = $TargetDir

$CargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if ((Test-Path $CargoBin) -and ($env:PATH -notlike "*$CargoBin*")) { $env:PATH = "$CargoBin;$env:PATH" }

foreach ($need in @(
        @{ Name = 'JAVA_HOME'; Path = (Join-Path $env:JAVA_HOME 'bin\java.exe') },
        @{ Name = 'ANDROID_HOME'; Path = (Join-Path $env:ANDROID_HOME 'platform-tools') },
        @{ Name = 'ANDROID_NDK_HOME'; Path = (Join-Path $env:ANDROID_NDK_HOME 'toolchains') })) {
    if (-not (Test-Path $need.Path)) { throw "$($need.Name) is set but $($need.Path) does not exist" }
}
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'cargo is not on PATH' }
& cargo ndk --version | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'cargo-ndk is not installed (docs/ops/ANDROID-ENV-RECORD.md)' }

$Queue = Join-Path $RepoRoot '.harness\bin\kit-queue.exe'
$UseQueue = (-not $NoQueue) -and (Test-Path $Queue)
if ((-not $NoQueue) -and (-not $UseQueue)) { Write-Warning "kit-queue not found at $Queue; running cargo directly" }

# Runs a command (the first element is the program) through the queue when there is one; stops on a non-zero exit.
function Invoke-Step {
    param([string]$What, [string[]]$Command, [int]$TimeoutS = 1500)
    Write-Host "== $What"
    Write-Host ("   " + ($Command -join ' '))
    Push-Location $RepoRoot
    try {
        if ($UseQueue) {
            & $Queue --label $QueueLabel --timeout-s $TimeoutS -- @Command
        } else {
            & $Command[0] @($Command | Select-Object -Skip 1)
        }
        $code = $LASTEXITCODE
    } finally {
        Pop-Location
    }
    if ($code -ne 0) { throw "$What failed with exit code $code" }
}

# 1. The three libraries.
$ndk = @('cargo', 'ndk')
foreach ($abi in $Abis) { $ndk += @('-t', $abi) }
$ndk += @('-o', $JniLibs, 'build', '--release', '-p', 'md-ffi', '--no-default-features', '--features', 'phone', '--offline', '--locked')
# NDK r28 aligns the 64-bit libraries to 16 KB by default but armeabi-v7a stays at 4 KB, so every ABI is told (ADR-001 D9, ndk_inv_002).
$savedRustFlags = $env:RUSTFLAGS
$env:RUSTFLAGS = ((@($savedRustFlags, '-C link-arg=-Wl,-z,max-page-size=16384') | Where-Object { $_ }) -join ' ')
try {
    Invoke-Step 'cargo ndk build (release, phone feature)' $ndk
} finally {
    $env:RUSTFLAGS = $savedRustFlags
}

foreach ($abi in $Abis) {
    $so = Join-Path $JniLibs "$abi\libmd_ffi.so"
    if (-not (Test-Path $so)) { throw "missing $so" }
}

# 2. The Kotlin bindings.
if (-not $SkipBindings) {
    # The release libraries are stripped (workspace profile.release strip = true), which removes the UniFFI metadata symbols
    # library mode reads. The interface does not depend on the target (`phone` adds no code), so the metadata is read from the
    # host build of the same crate (a debug md_ffi.dll, which keeps its symbols).
    Invoke-Step 'build the bindgen tool and the host library' @('cargo', 'build', '-p', 'md-ffi', '--features', 'bindgen', '--lib', '--bin', 'uniffi-bindgen', '--offline', '--locked')
    $bindgen = Join-Path $TargetDir 'debug\uniffi-bindgen.exe'
    $hostLib = Join-Path $TargetDir 'debug\md_ffi.dll'
    foreach ($p in @($bindgen, $hostLib)) { if (-not (Test-Path $p)) { throw "missing $p" } }
    New-Item -ItemType Directory -Force -Path $KotlinOut | Out-Null
    Invoke-Step 'generate the Kotlin bindings' @($bindgen, 'generate', '--library', $hostLib, '--language', 'kotlin', '--no-format', '--out-dir', $KotlinOut)
    $kt = Join-Path $KotlinOut 'uniffi\md_ffi\md_ffi.kt'
    if (-not (Test-Path $kt)) { throw "missing $kt" }
}

# 3. The checks of the unit.
if ($Check) {
    Invoke-Step 'clippy md-ffi' @('cargo', 'clippy', '-p', 'md-ffi', '--all-targets', '--offline', '--locked', '--', '-D', 'warnings')
    Invoke-Step 'test md-ffi' @('cargo', 'test', '-p', 'md-ffi', '--offline', '--locked')
}

Write-Host '== outputs'
foreach ($abi in $Abis) {
    $so = Get-Item (Join-Path $JniLibs "$abi\libmd_ffi.so")
    Write-Host ("   {0}  {1} bytes" -f $so.FullName, $so.Length)
}
if (-not $SkipBindings) { Write-Host "   $(Join-Path $KotlinOut 'uniffi\md_ffi\md_ffi.kt')" }
Write-Host 'build-lib: OK'
