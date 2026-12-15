param(
    [Parameter(Mandatory)]
    [ValidateSet('single', 'horizontal', 'vertical', 'three', 'tabs', 'collapsed', 'codex')]
    [string]$Case,
    [string]$ExePath = 'target/g1-ui/release/ryftcode.exe',
    [string]$EvidenceDir = 'target/g1-ui-evidence/gallery'
)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
$exe = (Resolve-Path -LiteralPath $ExePath).Path
$out = (New-Item -ItemType Directory -Force (Join-Path $EvidenceDir $Case)).FullName
$log = Join-Path $out 'app.txt'
$errors = Join-Path $out 'errors.txt'
$arguments = "--g1-ui-preview $Case"
if ($Case -eq 'codex') {
    $cli = (Get-Command codex.exe -CommandType Application -ErrorAction Stop | Select-Object -First 1).Source
    $arguments = '--g0-codex-smoke "' + $cli + '"'
}
$launch = @{
    FilePath = $exe
    ArgumentList = $arguments
    WorkingDirectory = $root
    RedirectStandardOutput = $log
    RedirectStandardError = $errors
    PassThru = $true
}
$app = Start-Process @launch
$deadline = [DateTime]::UtcNow.AddSeconds(12)
do {
    Start-Sleep -Milliseconds 100
    $app.Refresh()
    $ready = Select-String -LiteralPath $log -Pattern '^G0_READY .*pids=' -Quiet
} until (($ready -and $app.MainWindowHandle -ne [IntPtr]::Zero) -or $app.HasExited -or [DateTime]::UtcNow -ge $deadline)
if (!$ready -or $app.HasExited -or $app.MainWindowHandle -eq [IntPtr]::Zero) {
    throw "RyftCode did not reach the preview marker. See $log and $errors"
}

$result = [pscustomobject]@{
    Case = $Case
    ProcessId = $app.Id
    Hwnd = $app.MainWindowHandle.ToInt64()
    ClientLog = $log
}
$result | ConvertTo-Json -Compress | Tee-Object -FilePath (Join-Path $out 'capture.json')
