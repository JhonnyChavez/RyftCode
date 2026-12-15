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
    [switch]$FunctionalExecutionAuthorized,
    [switch]$RunOptionalFixtures
)
$ErrorActionPreference = 'Stop'
try {
    if (-not $FunctionalExecutionAuthorized) { throw 'Explicit authorization for executing test binaries is required.' }
    . (Join-Path $PSScriptRoot 'validation-common.ps1')
    $ctx = Initialize-Validation $SourceRoot $EvidenceDir $PythonPath $PwshPath $CargoPath $IsolatedEnvironmentConfirmed.IsPresent
    Confirm-Sources $ctx $ManifestPath $ExpectedManifestSha256
    & $ctx.Pwsh -NoProfile -NonInteractive -File (Join-Path $PSScriptRoot 'preflight.ps1') -SourceRoot $ctx.Root -EvidenceDir $ctx.Evidence -PythonPath $ctx.Python -PwshPath $ctx.Pwsh -CargoPath $ctx.Cargo -RustcPath $RustcPath -LinkPath $LinkPath -RcPath $RcPath -FxcPath $FxcPath -IsolatedEnvironmentConfirmed
    if ($LASTEXITCODE -ne 0) { throw "Preflight failed with exit code $LASTEXITCODE." }
    $env:RUSTC = $RustcPath
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = $LinkPath
    $env:RC = $RcPath
    $env:GPUI_FXC_PATH = $FxcPath
    $target = Join-Path $ctx.Evidence 'test-target'
    if (Test-Path -LiteralPath $target) { throw 'test-target already exists; use a fresh evidence directory.' }
    $env:CARGO_TARGET_DIR = $target
    Push-Location -LiteralPath $ctx.Root
    try {
        Invoke-Logged $ctx.Cargo @('test','--workspace','--target','x86_64-pc-windows-msvc','--locked','--offline') (Join-Path $ctx.Evidence 'tests.log')
        if ($RunOptionalFixtures) {
            $env:RYFTCODE_G0_PYTHON = $ctx.Python; $env:RYFTCODE_G0_PWSH = $ctx.Pwsh
            foreach ($case in @(@('interaction','native_vt_composer_recovers_after_consecutive_interrupts'),@('interaction','native_vt_client_receives_bracketed_paste_and_mouse'),@('conpty','twenty_sessions_stay_live_and_exit'),@('conpty','installed_pwsh_round_trip'))) {
                Invoke-Logged $ctx.Cargo @('test','-p','ryftcode-terminal','--test',$case[0],'--target','x86_64-pc-windows-msvc','--locked','--offline',$case[1],'--','--ignored','--exact') (Join-Path $ctx.Evidence ("optional-" + $case[1] + '.log'))
            }
        }
    }
    finally { Pop-Location }
    Write-Output 'Workspace tests completed; inspect optional and manual test evidence separately.'
} catch { Write-Error $_; exit 1 }
