param(
    [string]$ExePath = 'target/g1-final/release/ryftcode.exe',
    [string]$EvidenceDir = 'target/g1-evidence/smoke'
)
$ErrorActionPreference = 'Stop'
$exe = (Resolve-Path -LiteralPath $ExePath).Path
$out = (New-Item -ItemType Directory -Force $EvidenceDir).FullName
$log = Join-Path $out 'app.txt'
$errors = Join-Path $out 'errors.txt'
$app = Start-Process -FilePath $exe -ArgumentList '--g1-smoke' -WorkingDirectory (Get-Location).Path -RedirectStandardOutput $log -RedirectStandardError $errors -PassThru
try {
    if (!$app.WaitForExit(60000)) { throw 'G1 smoke did not finish within one minute' }
    Get-Content -LiteralPath $log
    Get-Content -LiteralPath $errors
    if ($app.ExitCode -ne 0 -or !(Select-String -LiteralPath $log -Pattern '^G1_DONE pass=true closed=true$' -Quiet)) {
        throw "G1 smoke failed. Inspect $log and $errors."
    }
} finally {
    if (!$app.HasExited) {
        $app.Kill()
        $app.WaitForExit(5000) | Out-Null
    }
}
