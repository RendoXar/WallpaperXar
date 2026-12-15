# Windows PowerShell 5.1+; interactive, local, no trimming or process injection.
[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)]
    [ValidateSet('A','B','C','D')]
    [string]$Mode
)
$ErrorActionPreference = 'Stop'
if (Get-Process -Name 'WallpaperXar*' -ErrorAction SilentlyContinue) {
    throw 'Exit every WallpaperXar instance via its tray menu before starting.'
}
$variant = if ($Mode -in @('C','D')) { 'mimalloc' } else { 'system' }
$destroy = $Mode -in @('B','D')
$exe = Join-Path $PSScriptRoot "$variant\WallpaperXar.exe"
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { throw "Missing $exe" }
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss-fff'
$runDir = Join-Path $PSScriptRoot "measurements\$Mode-$stamp"
$configRoot = Join-Path $runDir 'appdata'
$configDir = Join-Path $configRoot 'RendoXar\WallpaperXar'
New-Item -ItemType Directory -Path $configDir | Out-Null
# Each run starts with a fresh local copy of the same installed settings.
# APPDATA is overridden in the child process only. No original settings are edited.
$source = Join-Path $env:APPDATA 'RendoXar\WallpaperXar\settings.json'
if (Test-Path -LiteralPath $source -PathType Leaf) {
    Copy-Item -LiteralPath $source -Destination (Join-Path $configDir 'settings.json')
}
Write-Host "Mode $Mode | allocator $variant | destroy native surface $destroy"
Write-Host 'Use the same monitor setup, wallpaper folders, scaling and 760x540 window for all runs.'
Write-Host 'Do not change Windows startup, reset settings or install updates outside an isolated Windows account/VM.'
Write-Host 'The real slideshow changes desktop wallpaper; use disposable images if needed.'
$null = Read-Host 'Press Enter to launch the full application'
$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = $exe
$psi.WorkingDirectory = Split-Path -Parent $exe
$psi.UseShellExecute = $false
$psi.EnvironmentVariables['APPDATA'] = $configRoot
$psi.EnvironmentVariables.Remove('SLINT_DESTROY_WINDOW_ON_HIDE')
# Avoid inherited allocator tuning; test only the selected allocator and surface policy.
@($psi.EnvironmentVariables.Keys) | Where-Object { $_ -like 'MIMALLOC_*' } | ForEach-Object { $psi.EnvironmentVariables.Remove($_) }
if ($destroy) { $psi.EnvironmentVariables['SLINT_DESTROY_WINDOW_ON_HIDE'] = '1' }
$process = [System.Diagnostics.Process]::Start($psi)
$processId = $process.Id
$csv = Join-Path $runDir 'memory.csv'
$clock = [Diagnostics.Stopwatch]::StartNew()
$cores = [Environment]::ProcessorCount
function Assert-Running {
    $process.Refresh()
    if ($process.HasExited) { throw "Test process exited (code $($process.ExitCode)); retain the CSV and report the failing phase." }
}
function Measure-Phase([string]$Phase) {
    Assert-Running
    Write-Host "Phase $Phase : settling 30 seconds; do not interact."
    Start-Sleep -Seconds 30
    Assert-Running
    $beforeTime = $clock.Elapsed.TotalSeconds
    $beforeCpu = $process.TotalProcessorTime.TotalSeconds
    for ($i=0; $i -lt 5; $i++) {
        Start-Sleep -Seconds 2
        Assert-Running
        $data = Get-CimInstance -ClassName Win32_PerfRawData_PerfProc_Process -Filter "IDProcess = $processId"
        if ($null -eq $data -or $null -eq $data.WorkingSetPrivate -or $null -eq $data.PrivateBytes) {
            throw 'Windows performance counters unavailable. Use the same VMMap CSV snapshots instead.'
        }
        $now = $clock.Elapsed.TotalSeconds
        $cpu = $process.TotalProcessorTime.TotalSeconds
        $cpuPct = [Math]::Max(0,100*($cpu-$beforeCpu)/($now-$beforeTime)/$cores)
        [pscustomobject]@{
            mode = $Mode
            allocator = $variant
            destroy_surface = $destroy
            phase = $Phase
            pid = $processId
            sample = $i+1
            elapsed_s = [Math]::Round($now,3)
            working_set_bytes = [uint64]$data.WorkingSet
            private_working_set_bytes = [uint64]$data.WorkingSetPrivate
            private_commit_bytes = [uint64]$data.PrivateBytes
            cpu_percent_machine = [Math]::Round($cpuPct,4)
        } | Export-Csv -LiteralPath $csv -NoTypeInformation -Append -Encoding UTF8
        $beforeTime = $now
        $beforeCpu = $cpu
    }
    Write-Host "Saved $Phase"
}
try {
    $null = Read-Host 'Open the main window (normal size), ensure slideshow and tray behavior match other runs, then Enter'
    Measure-Phase 'GUI'
    $null = Read-Host 'Close to tray (not Exit), then Enter'
    Measure-Phase 'TRAY'
    $null = Read-Host 'Open from tray, verify all pixels and controls, close again; repeat 10 times, end in tray, then Enter'
    Measure-Phase 'TRAY_REPEAT'
    $null = Read-Host 'Open from tray again, confirm the whole window is drawn and usable, then Enter'
    Measure-Phase 'REOPEN'
    $null = Read-Host 'Close to tray again, then Enter'
    Measure-Phase 'TRAY_FINAL'
    $null = Read-Host 'Exit through the tray menu, then Enter'
    if (!$process.WaitForExit(15000)) { throw 'Process did not exit; inspect manually, no forced termination.' }
    if ($process.ExitCode -ne 0) { throw "Nonzero exit: $($process.ExitCode)" }
    Write-Host "Complete: $csv"
} catch {
    Write-Warning "Run incomplete: $($_.Exception.Message)"
    Write-Host "Keep partial results at $runDir. If still running, close via tray manually."
    throw
}
