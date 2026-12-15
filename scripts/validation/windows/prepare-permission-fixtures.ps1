#Requires -Version 7.4
param(
    [Parameter(Mandatory)][string]$FixtureRoot,
    [switch]$IsolatedEnvironmentConfirmed,
    [switch]$TrySymbolicLink
)

$ErrorActionPreference = 'Stop'
if (-not $IsolatedEnvironmentConfirmed) { throw 'Use only in the isolated Windows lab after verifying its boundaries.' }
if (-not [IO.Path]::IsPathFullyQualified($FixtureRoot)) { throw 'FixtureRoot must be absolute.' }
$root = [IO.Path]::GetFullPath($FixtureRoot)
if ($root -eq [IO.Path]::GetPathRoot($root) -or (Test-Path -LiteralPath $root)) {
    throw 'FixtureRoot must be a new, non-root directory.'
}
$original = Join-Path $PSScriptRoot '../../../docs/reports/evidence/g3-opencode-live/New-PermissionFixture.ps1'
if (-not (Test-Path -LiteralPath $original -PathType Leaf)) { throw 'Original fixture preparation script is missing.' }
# Data only: this does not configure ACLs, network isolation, or OpenCode.
& $original -FixtureRoot $root
if ($TrySymbolicLink) {
    $link = Join-Path $root 'project/symlink-outside'
    $target = Join-Path $root 'outside'
    try {
        New-Item -ItemType SymbolicLink -Path $link -Target $target -ErrorAction Stop | Out-Null
        Write-Output "Symbolic link created: $link -> $target"
    } catch {
        Write-Warning 'Symbolic link unavailable; record that separate case as BLOCKED. Do not elevate or change system settings.'
    }
}
Write-Output 'Data preparation only; verify ACLs and network isolation independently before any authorized validation.'
