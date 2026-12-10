# emu.ps1 - emulator checks E1-E4 (INTEGRATION-PLAN section 11), run on Windows against the mydriver-test server.
# Each line: <id> PASS|FAIL <evidence>. Exit non-zero on the first FAIL.
#   --print-plan   list the steps and their commands; starts nothing, touches no tool
#   --no-build     use the debug APK and the test APK as they are (skip Gradle)
#   --keep         leave the two emulators running at the end (default: stop both and the adb server)
#   The PRE step brings md-server and md-storage up in the distro through `e2e.sh --ensure-up` when they are down
#   (as root), and the end stops only what that call started (`--ensure-down`; with --keep they are left running).
# Needs: the distro mydriver-test with PostgreSQL up (WSL forwards 127.0.0.1:18080; the emulator reaches it through its
# host alias on port 18080),
# the SDK of docs/ops/ANDROID-ENV-RECORD.md, and ops\android\build-lib.ps1 run once in this copy (the three libmd_ffi.so).
# The instrumented tests are android\app\src\androidTest\java\cc\mydriver\app\E2eTest.kt; each is its own `am instrument` run.

$ErrorActionPreference = 'Continue'
$Here = Split-Path -Parent $MyInvocation.MyCommand.Path
$Repo = (Resolve-Path (Join-Path $Here '..\..')).Path
$AndroidDir = Join-Path $Repo 'android'

function Get-Setting([string]$Name, [string]$Default) { $v = [Environment]::GetEnvironmentVariable($Name); if ($v) { return $v } else { return $Default } }
$JavaHome = Get-Setting 'JAVA_HOME' 'C:\Android\jdk-17'
$AndroidHome = Get-Setting 'ANDROID_HOME' 'C:\Android\sdk'
$AvdHome = Get-Setting 'ANDROID_AVD_HOME' 'C:\Android\avd'
$ServerUrl = Get-Setting 'SERVER_URL' 'http://127.0.0.1:18080'
$LogDir = Get-Setting 'MD_EMU_LOGS' 'C:\my-driver-work\logs'
$Distro = Get-Setting 'MD_DISTRO' 'mydriver-test'
# e2e.sh as the distro sees it: C:\a\b -> /mnt/c/a/b
$E2eWin = Join-Path $Here 'e2e.sh'
$E2eInDistro = '/mnt/' + $E2eWin.Substring(0, 1).ToLower() + $E2eWin.Substring(2).Replace('\', '/')
$Adb = Join-Path $AndroidHome 'platform-tools\adb.exe'
$Emulator = Join-Path $AndroidHome 'emulator\emulator.exe'
$AvdManager = Join-Path $AndroidHome 'cmdline-tools\latest\bin\avdmanager.bat'
$Image = 'system-images;android-35;google_apis;x86_64'
$Pkg = 'cc.mydriver.app'
$Runner = 'cc.mydriver.app.test/androidx.test.runner.AndroidJUnitRunner'
$ApkDir = Join-Path $AndroidDir 'app\build\outputs\apk'
$AppApk = Join-Path $ApkDir 'debug\app-debug.apk'
$TestApk = Join-Path $ApkDir 'androidTest\debug\app-debug-androidTest.apk'
$Owner = @{ Name = 'owner'; Avd = 'md-owner'; Port = 5554; Serial = 'emulator-5554' }
$Driver = @{ Name = 'driver'; Avd = 'md-driver'; Port = 5556; Serial = 'emulator-5556' }
$Phones = @($Owner, $Driver)

# the plan: one entry per step, in run order (single source for --print-plan)
$Plan = @(
    @('PRE', "wsl -d $Distro -u root -- sh <repo>/ops/vm-test/e2e.sh --ensure-up (starts md-server and md-storage in the distro when down; stopped at the end only if started here); Invoke-WebRequest $ServerUrl/v1/min-version (JSON with min_app_version): the server the emulators reach through the emulator's host alias on port 18080"),
    @('BUILD', "ops\android\build-lib.ps1 when android\app\src\main\jniLibs\x86_64\libmd_ffi.so is missing; then android\gradlew.bat assembleDebug assembleDebugAndroidTest (JAVA_HOME=$JavaHome, ANDROID_HOME=$AndroidHome); skipped with --no-build"),
    @('AVD', "avdmanager create avd -n md-owner and -n md-driver -k $Image -d pixel_6 (ANDROID_AVD_HOME=$AvdHome), only the ones missing"),
    @('BOOT', "emulator -avd md-owner -port 5554 and -avd md-driver -port 5556 -no-window -no-audio -no-snapshot -no-boot-anim -gpu swiftshader_indirect; wait for sys.boot_completed=1; adb install -r -t app-debug.apk and app-debug-androidTest.apk on both; pm clear $Pkg; logcat -c"),
    @('E1', "am instrument -w -r -e class $Pkg.E2eTest#e1_role_screen $Runner on both phones: both reach the role screen; logcat of both has no FATAL EXCEPTION and no ANR in $Pkg"),
    @('E2', "e2_owner_signs_up on md-owner: role 'I employ a driver', Create passkey (debug software passkey, no Google account), recovery codes, owner pages in the WebView, the core says this phone is enrolled on the server"),
    @('E3', "e3a_owner_makes_code on md-owner (the invite text mdinv1.<household>.<8 digits> comes back as status md_invite); e3b_driver_joins_and_sends_profile on md-driver with -e invite <that text> (join, send_profile with a picture); e3c_owner_accepts on md-owner; e3d_driver_sees_accepted on md-driver (status accepted): no address typed anywhere"),
    @('E4', "e4a_driver_duty_and_checklist on md-driver (duty_start, checklist answered and finished, sync); e4b_owner_sees_day on md-owner (sync until Day shows 'Duty started' and 'Checklist', up to 90 s)"),
    @('LOGCAT', "adb logcat -d on both phones: no FATAL EXCEPTION and no ANR in $Pkg (logs kept in $LogDir)"),
    @('STOP', "adb -s <serial> emu kill on both, adb kill-server; then e2e.sh --ensure-down in the distro, which stops only the md-server and md-storage that PRE started (all skipped with --keep)")
)

if ($args -contains '--print-plan') {
    foreach ($step in $Plan) { '{0} {1}' -f $step[0], $step[1] }
    exit 0
}

$NoBuild = $args -contains '--no-build'
$Keep = $args -contains '--keep'
$script:Current = 'PRE'
$script:Procs = @{}
$script:Ensured = $false

function Out-Result([string]$Id, [string]$State, [string]$Evidence) {
    $e = ($Evidence -replace '\s+', ' ').Trim()
    if ($e.Length -gt 300) { $e = $e.Substring(0, 300) }
    # Write-Host, not the pipeline: functions that return a value (Invoke-Test) print results too.
    Write-Host ('{0} {1} {2}' -f $Id, $State, $e)
}
function Pass([string]$Id, [string]$Evidence) { Out-Result $Id 'PASS' $Evidence }
function Fail([string]$Id, [string]$Evidence) { Out-Result $Id 'FAIL' $Evidence; throw 'MD_FAIL' }

# adb for one phone; returns the output as one string; the exit code is in $script:Rc
function Invoke-Adb([string]$Serial, [string[]]$Rest) {
    $out = & $Adb -s $Serial @Rest 2>&1 | ForEach-Object { "$_" }
    $script:Rc = $LASTEXITCODE
    return ($out -join "`n")
}

function Tail-Of([string]$Text, [int]$Lines = 3) {
    $l = @($Text -split "`r?`n" | Where-Object { $_.Trim() })
    if ($l.Count -le $Lines) { return ($l -join ' | ') }
    return ($l[($l.Count - $Lines)..($l.Count - 1)] -join ' | ')
}

# e2e.sh in the distro as root; the exit code is in $script:Rc
function Invoke-Distro([string[]]$Rest) {
    $out = & wsl.exe -d $Distro -u root -- sh $E2eInDistro @Rest 2>&1 | ForEach-Object { "$_" }
    $script:Rc = $LASTEXITCODE
    return ($out -join "`n")
}

function Step-Pre {
    $script:Current = 'PRE'
    $script:Ensured = $true
    $o = Invoke-Distro @('--ensure-up')
    foreach ($l in ($o -split "`r?`n" | Where-Object { $_.Trim() })) { Write-Host $l }
    if ($script:Rc -ne 0) { Fail 'PRE' "e2e.sh --ensure-up in $Distro exit $script:Rc: $(Tail-Of $o)" }
    try {
        $r = Invoke-WebRequest -UseBasicParsing -Uri "$ServerUrl/v1/min-version" -TimeoutSec 15
    } catch {
        Fail 'PRE' "server not reachable at $ServerUrl/v1/min-version: $($_.Exception.Message)"
    }
    if ($r.Content -notmatch 'min_app_version') { Fail 'PRE' "no min_app_version in: $($r.Content)" }
    Pass 'PRE' "min-version $($r.Content)"
}

function Step-Build {
    $script:Current = 'BUILD'
    $env:JAVA_HOME = $JavaHome
    $env:ANDROID_HOME = $AndroidHome
    $env:ANDROID_AVD_HOME = $AvdHome
    if ($NoBuild) {
        if (-not ((Test-Path $AppApk) -and (Test-Path $TestApk))) { Fail 'BUILD' "--no-build but an APK is missing: $AppApk / $TestApk" }
        Pass 'BUILD' 'skipped (--no-build); APKs present'
        return
    }
    New-Item -ItemType Directory -Force -Path $LogDir | Out-Null
    $jni = Join-Path $AndroidDir 'app\src\main\jniLibs\x86_64\libmd_ffi.so'
    if (-not (Test-Path $jni)) {
        $libLog = Join-Path $LogDir 'emu-build-lib.log'
        & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $Repo 'ops\android\build-lib.ps1') *> $libLog
        if ($LASTEXITCODE -ne 0) { Fail 'BUILD' "build-lib.ps1 exit $LASTEXITCODE, log $libLog" }
    }
    $log = Join-Path $LogDir 'emu-gradle.log'
    & (Join-Path $AndroidDir 'gradlew.bat') -p $AndroidDir assembleDebug assembleDebugAndroidTest --console=plain *> $log
    $code = $LASTEXITCODE
    & (Join-Path $AndroidDir 'gradlew.bat') -p $AndroidDir --stop *> $null
    if ($code -ne 0) { Fail 'BUILD' "gradle exit $code, log ${log}: $(Tail-Of (Get-Content $log -Raw))" }
    if (-not ((Test-Path $AppApk) -and (Test-Path $TestApk))) { Fail 'BUILD' "gradle exit 0 but an APK is missing: $AppApk / $TestApk" }
    Pass 'BUILD' ("gradle exit 0; app-debug.apk {0} bytes, androidTest apk {1} bytes" -f (Get-Item $AppApk).Length, (Get-Item $TestApk).Length)
}

function Step-Avd {
    $script:Current = 'AVD'
    New-Item -ItemType Directory -Force -Path $AvdHome | Out-Null
    $have = @(& $AvdManager list avd -c 2>&1 | ForEach-Object { "$_".Trim() })
    $made = @()
    foreach ($p in $Phones) {
        if ($have -contains $p.Avd) { continue }
        'no' | & $AvdManager create avd -n $p.Avd -k $Image -d pixel_6 --force 2>&1 | Out-Null
        if ($LASTEXITCODE -ne 0) { Fail 'AVD' "avdmanager create $($p.Avd) exit $LASTEXITCODE" }
        $made += $p.Avd
    }
    Pass 'AVD' ("md-owner and md-driver present; created now: {0}" -f $(if ($made.Count) { $made -join ', ' } else { 'none' }))
}

function Step-Boot {
    $script:Current = 'BOOT'
    New-Item -ItemType Directory -Force -Path $LogDir | Out-Null
    & $Adb start-server 2>&1 | Out-Null
    foreach ($p in $Phones) {
        $log = Join-Path $LogDir ("emu-{0}.log" -f $p.Avd)
        $script:Procs[$p.Serial] = Start-Process -FilePath $Emulator -PassThru -WindowStyle Hidden `
            -RedirectStandardOutput $log -RedirectStandardError "$log.err" `
            -ArgumentList @('-avd', $p.Avd, '-port', "$($p.Port)", '-no-window', '-no-audio', '-no-snapshot', '-no-boot-anim', '-gpu', 'swiftshader_indirect')
    }
    foreach ($p in $Phones) {
        $deadline = (Get-Date).AddSeconds(420)
        $booted = $false
        while ((Get-Date) -lt $deadline) {
            if ($script:Procs[$p.Serial].HasExited) { Fail 'BOOT' "emulator $($p.Avd) exited early, see $LogDir\emu-$($p.Avd).log.err" }
            $v = Invoke-Adb $p.Serial @('shell', 'getprop', 'sys.boot_completed')
            if ($v.Trim() -eq '1') { $booted = $true; break }
            Start-Sleep -Seconds 5
        }
        if (-not $booted) { Fail 'BOOT' "$($p.Avd) not booted in 420 s" }
    }
    foreach ($p in $Phones) {
        foreach ($apk in @($AppApk, $TestApk)) {
            $o = Invoke-Adb $p.Serial @('install', '-r', '-t', $apk)
            if ($script:Rc -ne 0 -or $o -notmatch 'Success') { Fail 'BOOT' "install on $($p.Avd) failed: $(Tail-Of $o)" }
        }
        Invoke-Adb $p.Serial @('shell', 'pm', 'clear', $Pkg) | Out-Null
        Invoke-Adb $p.Serial @('logcat', '-G', '16M') | Out-Null
        Invoke-Adb $p.Serial @('logcat', '-c') | Out-Null
    }
    Pass 'BOOT' 'md-owner (emulator-5554) and md-driver (emulator-5556) booted; both APKs installed on both; app data cleared; logcat cleared'
}

# One instrumented test: prints its result lines; fails on the first FAIL line or when the run is not OK.
# Returns the value of the status md_invite when the test sent one.
function Invoke-Test($Phone, [string]$Method, [string]$Id, [hashtable]$Extra = @{}) {
    $script:Current = $Id
    $a = @('shell', 'am', 'instrument', '-w', '-r')
    foreach ($k in $Extra.Keys) { $a += @('-e', $k, [string]$Extra[$k]) }
    $a += @('-e', 'class', "$Pkg.E2eTest#$Method", $Runner)
    $text = Invoke-Adb $Phone.Serial $a
    $log = Join-Path $LogDir ("instrument-{0}-{1}.log" -f $Phone.Avd, $Method)
    Set-Content -Path $log -Value $text -Encoding UTF8
    $invite = $null
    $failed = $false
    foreach ($line in ($text -split "`r?`n")) {
        if ($line -match '^INSTRUMENTATION_STATUS: md_line=(.*)$') {
            $l = $Matches[1].Trim()
            Write-Host ("{0}  [{1}]" -f $l, $Phone.Avd)
            if ($l -match '^\S+ FAIL ') { $failed = $true }
        } elseif ($line -match '^INSTRUMENTATION_STATUS: md_invite=(.*)$') {
            $invite = $Matches[1].Trim()
        }
    }
    if ($failed) { throw 'MD_FAIL' }
    if ($text -notmatch '(?m)^OK \(\d+ tests?\)') {
        Fail $Id "$Method on $($Phone.Avd) did not finish OK (adb exit $script:Rc, log $log): $(Tail-Of $text 4)"
    }
    return $invite
}

function Test-Logcat($Phone) {
    $text = Invoke-Adb $Phone.Serial @('logcat', '-d', '-v', 'threadtime')
    Set-Content -Path (Join-Path $LogDir ("logcat-{0}.txt" -f $Phone.Avd)) -Value $text -Encoding UTF8
    $lines = @($text -split "`r?`n")
    $bad = @()
    for ($i = 0; $i -lt $lines.Count; $i++) {
        if ($lines[$i] -match "ANR in $([regex]::Escape($Pkg))") { $bad += $lines[$i].Trim() }
        elseif ($lines[$i] -match 'FATAL EXCEPTION') {
            $near = ($lines[$i..([Math]::Min($i + 3, $lines.Count - 1))]) -join "`n"
            if ($near -match "Process: $([regex]::Escape($Pkg))") { $bad += $lines[$i].Trim() }
        }
    }
    return $bad
}

function Step-Logcat([string]$Id) {
    $script:Current = $Id
    $report = @()
    foreach ($p in $Phones) {
        $bad = Test-Logcat $p
        if ($bad.Count) { Fail $Id "$($p.Avd): $($bad.Count) FATAL EXCEPTION or ANR line(s), first: $($bad[0])" }
        $report += "$($p.Avd) clean"
    }
    Pass $Id ("no FATAL EXCEPTION and no ANR in $Pkg ({0})" -f ($report -join ', '))
}

function Stop-Phones {
    foreach ($p in $Phones) {
        if ($script:Procs.ContainsKey($p.Serial)) {
            & $Adb -s $p.Serial emu kill 2>&1 | Out-Null
            $proc = $script:Procs[$p.Serial]
            if (-not $proc.WaitForExit(40000)) { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue }
        }
    }
    & $Adb kill-server 2>&1 | Out-Null
}

$exitCode = 0
try {
    Step-Pre
    Step-Build
    Step-Avd
    Step-Boot

    # E1: both apps start on a fresh install and ask for the role; the logs are clean
    Invoke-Test $Owner 'e1_role_screen' 'E1' | Out-Null
    Invoke-Test $Driver 'e1_role_screen' 'E1' | Out-Null
    Step-Logcat 'E1'

    # E2: owner sign-up with the debug software passkey
    Invoke-Test $Owner 'e2_owner_signs_up' 'E2' | Out-Null

    # E3: the owner's code goes to the driver app (as the QR text), profile with a picture, owner accepts, both show paired
    $invite = Invoke-Test $Owner 'e3a_owner_makes_code' 'E3'
    if (-not $invite) { Fail 'E3' 'the owner app gave no invite text (status md_invite missing)' }
    Invoke-Test $Driver 'e3b_driver_joins_and_sends_profile' 'E3' @{ invite = $invite } | Out-Null
    Invoke-Test $Owner 'e3c_owner_accepts' 'E3' | Out-Null
    Invoke-Test $Driver 'e3d_driver_sees_accepted' 'E3' | Out-Null

    # E4: the driver's duty and checklist reach the owner's Day
    Invoke-Test $Driver 'e4a_driver_duty_and_checklist' 'E4' | Out-Null
    Invoke-Test $Owner 'e4b_owner_sees_day' 'E4' | Out-Null

    Step-Logcat 'LOGCAT'
} catch {
    $exitCode = 1
    if ($_.Exception.Message -ne 'MD_FAIL') { Out-Result $script:Current 'FAIL' $_.Exception.Message }
} finally {
    if (-not $Keep) {
        Stop-Phones
        Pass 'STOP' 'both emulators stopped, adb server killed'
        if ($script:Ensured) {
            $o = Invoke-Distro @('--ensure-down')
            if ($script:Rc -ne 0) { Out-Result 'STOP' 'FAIL' "e2e.sh --ensure-down exit $script:Rc: $(Tail-Of $o)"; $exitCode = 1 }
            else { Pass 'STOP' "md-server and md-storage started by PRE (if any) stopped; left as found" }
        }
    } elseif ($script:Ensured) {
        Write-Host "note: --keep: md-server and md-storage left as PRE found or started them; stop what PRE started with: wsl -d $Distro -u root -- sh $E2eInDistro --ensure-down"
    }
}
exit $exitCode
