param(
    [string]$ExePath = 'target/release/ryftcode.exe',
    [string]$EvidenceDir = 'target/g0-evidence',
    [string]$CodexPath
)

$ErrorActionPreference = 'Stop'
$exe = (Resolve-Path -LiteralPath $ExePath).Path
$out = (New-Item -ItemType Directory -Force $EvidenceDir).FullName
$log = Join-Path $out 'app-smoke.stdout.txt'
$errors = Join-Path $out 'app-smoke.stderr.txt'
$elapsed = [Diagnostics.Stopwatch]::StartNew()
$arguments = '--g0-smoke'
if ($CodexPath) {
    $resolvedCodex = (Resolve-Path -LiteralPath $CodexPath).Path
    $arguments = '--g0-codex-smoke "' + $resolvedCodex + '"'
}
$launch = @{
    FilePath = $exe
    ArgumentList = $arguments
    WorkingDirectory = (Get-Location).Path
    RedirectStandardOutput = $log
    RedirectStandardError = $errors
    PassThru = $true
}
$app = Start-Process @launch
$shells = @()

function Get-ResourceSample($Process) {
    $Process.Refresh()
    [pscustomobject]@{
        Pid = $Process.Id
        PrivateMiB = [Math]::Round($Process.PrivateMemorySize64 / 1MB, 2)
        WorkingSetMiB = [Math]::Round($Process.WorkingSet64 / 1MB, 2)
        CpuSeconds = $Process.TotalProcessorTime.TotalSeconds
    }
}

try {
    $ready = $null
    do {
        Start-Sleep -Milliseconds 50
        $ready = Select-String -LiteralPath $log -Pattern '^G0_READY .*pids=(\d+),(\d+)' |
            Select-Object -First 1
    } until ($ready -or $app.HasExited -or $elapsed.Elapsed.TotalSeconds -ge 18)
    if (!$ready) { throw "No G0_READY event. Check $log and $errors" }
    $groups = $ready.Matches[0].Groups
    $shells = @(Get-Process -Id ([int]$groups[1].Value), ([int]$groups[2].Value))

    $app.Refresh()
    if ($app.MainWindowHandle -eq [IntPtr]::Zero) { throw 'RyftCode did not expose a main window' }
    $app.MainWindowHandle.ToInt64() | Set-Content -LiteralPath (Join-Path $out 'app-smoke.hwnd.txt')
    $before = Get-ResourceSample $app
    $start = $elapsed.Elapsed.TotalSeconds
    Start-Sleep -Seconds 5
    $after = Get-ResourceSample $app
    $idleInterval = $elapsed.Elapsed.TotalSeconds - $start
    $cpu = ($after.CpuSeconds - $before.CpuSeconds) / $idleInterval / [Environment]::ProcessorCount * 100
    $metrics = [pscustomobject]@{
        LogicalProcessors = [Environment]::ProcessorCount
        IdleSampleSeconds = [Math]::Round($idleInterval, 3)
        App = $after
        AppIdleCpuPctOfHost = [Math]::Round($cpu, 4)
        Children = @($shells | ForEach-Object { Get-ResourceSample $_ })
    }
    $metrics | ConvertTo-Json -Depth 4 | Tee-Object -FilePath (Join-Path $out 'app-smoke.metrics.json')

    if (!$app.WaitForExit(14000) -or $app.ExitCode -ne 0) { throw 'RyftCode failed to exit cleanly' }
    if (!(Select-String -LiteralPath $log -Pattern '^G0_CLOSED ready=true$')) {
        throw 'RyftCode did not report completed shutdown'
    }
    foreach ($child in $shells) {
        if (!$child.WaitForExit(2000)) { throw "PowerShell $($child.Id) remained alive" }
    }
    Get-Content -LiteralPath $log
} finally {
    if (!$app.HasExited) { $app.Kill(); $app.WaitForExit(5000) | Out-Null }
    foreach ($child in $shells) {
        if (!$child.HasExited) { $child.Kill(); $child.WaitForExit(5000) | Out-Null }
    }
}
