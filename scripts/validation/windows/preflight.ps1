[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$SourceRoot,
    [Parameter(Mandatory)][string]$EvidenceDir,
    [Parameter(Mandatory)][string]$PythonPath,
    [Parameter(Mandatory)][string]$PwshPath,
    [Parameter(Mandatory)][string]$CargoPath,
    [Parameter(Mandatory)][string]$RustcPath,
    [Parameter(Mandatory)][string]$LinkPath,
    [Parameter(Mandatory)][string]$RcPath,
    [Parameter(Mandatory)][string]$FxcPath,
    [switch]$IsolatedEnvironmentConfirmed
)
$ErrorActionPreference = 'Stop'
try {
    . (Join-Path $PSScriptRoot 'validation-common.ps1')
    $ctx = Initialize-Validation $SourceRoot $EvidenceDir $PythonPath $PwshPath $CargoPath $IsolatedEnvironmentConfirmed.IsPresent
    if ([string]::IsNullOrWhiteSpace($env:INCLUDE) -or [string]::IsNullOrWhiteSpace($env:LIB)) { throw 'Use a reviewed MSVC developer environment with INCLUDE and LIB set.' }
    foreach ($entry in @(($env:INCLUDE -split ';') + ($env:LIB -split ';') | Where-Object { $_ })) {
        if (-not [IO.Path]::IsPathFullyQualified($entry) -or -not (Test-Path -LiteralPath $entry -PathType Container)) { throw "MSVC INCLUDE/LIB entry must be an absolute existing directory: $entry" }
    }
    $toolFiles = @{}
    foreach ($pair in @(@('rustc',$RustcPath),@('link',$LinkPath),@('rc',$RcPath),@('fxc',$FxcPath))) {
        $file = Resolve-ExistingFile $pair[1] $pair[0]
        $toolFiles[$pair[0]] = @{ Path=$file; Sha256=(Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash; FileVersion=(Get-Item -LiteralPath $file).VersionInfo.FileVersion }
    }
    $status = [ordered]@{
        Utc = [DateTime]::UtcNow.ToString('o'); Computer = $env:COMPUTERNAME; User = [Security.Principal.WindowsIdentity]::GetCurrent().Name
        OS = [Environment]::OSVersion.VersionString; Architecture = $env:PROCESSOR_ARCHITECTURE
        AntivirusEnabled = $ctx.Defender.AntivirusEnabled; RealTimeProtectionEnabled = $ctx.Defender.RealTimeProtectionEnabled
        AMServiceEnabled = $ctx.Defender.AMServiceEnabled; AntivirusSignatureVersion = $ctx.Defender.AntivirusSignatureVersion.ToString()
        PythonPath = $ctx.Python; PythonSha256 = (Get-FileHash -LiteralPath $ctx.Python -Algorithm SHA256).Hash
        PowerShellPath = $ctx.Pwsh; PowerShellSha256 = (Get-FileHash -LiteralPath $ctx.Pwsh -Algorithm SHA256).Hash
        CargoPath = $ctx.Cargo; CargoSha256 = (Get-FileHash -LiteralPath $ctx.Cargo -Algorithm SHA256).Hash
        ToolFiles = $toolFiles; Include = $env:INCLUDE; Lib = $env:LIB; ActiveDefenderThreats = 0; Isolation = 'operator attested; network, credentials, SDK, linker selection and ACLs require independent verification'
    }
    $status | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $ctx.Evidence 'preflight.json') -Encoding utf8
    Invoke-Logged $ctx.Python @('--version') (Join-Path $ctx.Evidence 'python-version.log')
    Invoke-Logged $ctx.Pwsh @('-NoProfile','-NonInteractive','-Command','$PSVersionTable | Out-String') (Join-Path $ctx.Evidence 'powershell-version.log')
    Invoke-Logged $ctx.Cargo @('--version','--verbose') (Join-Path $ctx.Evidence 'cargo-version.log')
    Invoke-Logged $toolFiles.rustc.Path @('--version','--verbose') (Join-Path $ctx.Evidence 'rustc-version.log')
    if (-not ((Get-Content -LiteralPath (Join-Path $ctx.Evidence 'rustc-version.log') -Raw) -match '(?m)^release: 1\.100\.1\s*$')) { throw 'rustc does not match the pinned 1.100.1 toolchain.' }
    if (-not [string]::Equals([IO.Path]::GetDirectoryName($ctx.Cargo), [IO.Path]::GetDirectoryName($toolFiles.rustc.Path), [StringComparison]::OrdinalIgnoreCase)) { throw 'Cargo and rustc must be from the same pinned toolchain directory.' }
    Write-Output 'Preflight passed; operator attestation is not proof of isolation.'
} catch { Write-Error $_; exit 1 }
