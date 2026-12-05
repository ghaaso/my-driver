# wake-on-idle.ps1: exits as soon as ANY helper session of this project ends a turn.
# Why: the desktop app wakes the orchestrator only when ALL the sessions it started are idle. With two or more
# sessions running, one finishing early went unnoticed until the last one stopped (2026-12-05). The orchestrator
# runs this script as a background command; a background command that exits re-invokes the orchestrator at once.
# Usage (background): powershell -NoProfile -File tools\wake-on-idle.ps1 -Exclude <orchestrator session uuid>
# It reads the tails of the app's transcripts only and writes nothing.
param(
  [string]$Exclude = "",
  # Comma-separated Claude Code session uuids to watch. Empty = every recent session except -Exclude.
  # Use it when a watched session starts sessions of its own, whose turn ends would otherwise wake the orchestrator.
  [string]$Only = "",
  [int]$MaxHours = 8,
  [int]$QuietSeconds = 20,
  [int]$RecentHours = 12,
  [int]$PollSeconds = 15
)
# Claude Code names the transcript folder by replacing every non-alphanumeric character of the project path with "-".
$projectRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot "..")).Path
$dir = Join-Path (Join-Path (Join-Path $HOME ".claude") "projects") ($projectRoot -replace "[^A-Za-z0-9]", "-")
$started = Get-Date

# A turn has ended when, after the last assistant/user line, the assistant stopped with end_turn
# or the app wrote its stop_hook_summary line.
function Test-TurnEnded([string]$path) {
  $tail = Get-Content -LiteralPath $path -Tail 12 -ErrorAction SilentlyContinue
  if (-not $tail) { return $false }
  $ended = $false
  foreach ($line in $tail) {
    if (-not $line) { continue }
    try { $o = $line | ConvertFrom-Json } catch { continue }
    if ($o.type -eq 'assistant') { $ended = ($o.message.stop_reason -eq 'end_turn') }
    elseif ($o.type -eq 'user') { $ended = $false }
    elseif ($o.type -eq 'system' -and $o.subtype -eq 'stop_hook_summary') { $ended = $true }
  }
  return $ended
}

$onlyIds = @($Only -split ',' | ForEach-Object { $_.Trim() } | Where-Object { $_ })
$state = @{}
$first = $true
while (((Get-Date) - $started).TotalHours -lt $MaxHours) {
  $files = Get-ChildItem -LiteralPath $dir -Filter *.jsonl -File -ErrorAction SilentlyContinue |
    Where-Object { $_.BaseName -ne $Exclude -and ((Get-Date) - $_.LastWriteTime).TotalHours -lt $RecentHours } |
    Where-Object { $onlyIds.Count -eq 0 -or $onlyIds -contains $_.BaseName }
  foreach ($f in $files) {
    $quiet = ((Get-Date) - $f.LastWriteTime).TotalSeconds -ge $QuietSeconds
    # A session that ended its turn while a helper of its own is still working will be woken by that helper;
    # it is not idle. Its helpers' transcripts live in <uuid>\subagents\.
    $sub = Join-Path (Join-Path $dir $f.BaseName) 'subagents'
    $helperBusy = $false
    if (Test-Path -LiteralPath $sub) {
      $helperBusy = @(Get-ChildItem -LiteralPath $sub -Filter *.jsonl -File -ErrorAction SilentlyContinue |
        Where-Object { ((Get-Date) - $_.LastWriteTime).TotalSeconds -lt 120 }).Count -gt 0
    }
    $ended = $quiet -and (-not $helperBusy) -and (Test-TurnEnded $f.FullName)
    if (-not $state.ContainsKey($f.BaseName)) {
      # First sight. At start-up an already ended session is old news; a session that appeared later and is
      # already ended is news.
      if ($ended -and -not $first) { "IDLE $($f.BaseName) at $((Get-Date).ToString('s'))"; exit 0 }
      $state[$f.BaseName] = $ended
      continue
    }
    if ($ended -and -not $state[$f.BaseName]) { "IDLE $($f.BaseName) at $((Get-Date).ToString('s'))"; exit 0 }
    $state[$f.BaseName] = $ended
  }
  $first = $false
  Start-Sleep -Seconds $PollSeconds
}
"wake-on-idle timed out after $MaxHours hours with no session ending a turn"
