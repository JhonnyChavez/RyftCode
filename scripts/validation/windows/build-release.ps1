[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$SourceRoot,
    [Parameter(Mandatory)][string]$ManifestPath,
    [Parameter(Mandatory)][string]$ExpectedManifestSha256,
    [Parameter(Mandatory)][string]$EvidenceDir,
    [Parameter(Mandatory)][string]$PythonPath,
    [Parameter(Mandatory)][string]$PwshPath,
    [Parameter(Mandatory)][string]$CargoPath,
    [Parameter(Mandatory)][string]$RustcPath,
    [Parameter(Mandatory)][string]$LinkPath,
    [Parameter(Mandatory)][string]$RcPath,
    [Parameter(Mandatory)][string]$FxcPath,
    [switch]$IsolatedEnvironmentConfirmed,
    [switch]$BuildAuthorized
)
$ErrorActionPreference = 'Stop'
try {
    if (-not $BuildAuthorized) { throw 'Explicit authorization for this independent build is required.' }
    . (Join-Path $PSScriptRoot 'validation-common.ps1')
    $ctx = Initialize-Validation $SourceRoot $EvidenceDir $PythonPath $PwshPath $CargoPath $IsolatedEnvironmentConfirmed.IsPresent
    Confirm-Sources $ctx $ManifestPath $ExpectedManifestSha256
    & $ctx.Pwsh -NoProfile -NonInteractive -File (Join-Path $PSScriptRoot 'preflight.ps1') -SourceRoot $ctx.Root -EvidenceDir $ctx.Evidence -PythonPath $ctx.Python -PwshPath $ctx.Pwsh -CargoPath $ctx.Cargo -RustcPath $RustcPath -LinkPath $LinkPath -RcPath $RcPath -FxcPath $FxcPath -IsolatedEnvironmentConfirmed
    if ($LASTEXITCODE -ne 0) { throw "Preflight failed with exit code $LASTEXITCODE." }
    $env:RUSTC = $RustcPath
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = $LinkPath
    $env:RC = $RcPath
    $env:GPUI_FXC_PATH = $FxcPath
    $target = Join-Path $ctx.Evidence 'build-target'
    if (Test-Path -LiteralPath $target) { throw 'build-target already exists; use a fresh evidence directory.' }
    $env:CARGO_TARGET_DIR = $target
    Push-Location -LiteralPath $ctx.Root
    try { Invoke-Logged $ctx.Cargo @('build','--workspace','--target','x86_64-pc-windows-msvc','--release','--locked','--offline') (Join-Path $ctx.Evidence 'build.log') }
    finally { Pop-Location }
    Write-Output 'Build completed. Candidate is not approved for execution.'
} catch { Write-Error $_; exit 1 }
