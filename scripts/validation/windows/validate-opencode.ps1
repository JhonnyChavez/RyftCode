#Requires -Version 7.4
param(
    [Parameter(Mandatory)][string]$CandidatePath,
    [Parameter(Mandatory)][string]$ExpectedCandidateSha256,
    [Parameter(Mandatory)][string]$FixtureRoot
)

$ErrorActionPreference = 'Stop'
foreach ($path in @($CandidatePath, $FixtureRoot)) {
    if (-not [IO.Path]::IsPathFullyQualified($path)) { throw 'All paths must be absolute.' }
}
if ($ExpectedCandidateSha256 -notmatch '^[0-9a-fA-F]{64}$') { throw 'ExpectedCandidateSha256 must contain 64 hex digits.' }
if (-not (Test-Path -LiteralPath $CandidatePath -PathType Leaf)) { throw 'Candidate not found.' }
if (-not (Test-Path -LiteralPath (Join-Path $FixtureRoot 'fixture-manifest.json') -PathType Leaf)) { throw 'Fixture manifest not found.' }
$hash = (Get-FileHash -LiteralPath $CandidatePath -Algorithm SHA256).Hash
if ($hash -ne $ExpectedCandidateSha256) { throw 'Candidate hash mismatch. Stop and investigate.' }
Write-Output "Candidate SHA-256: $hash"
Write-Output 'Identity check only. Provider and candidate were not started; permissions and isolation were not verified.'
Write-Output 'Follow the manual gates in docs/windows-validation-lab.md. A matching hash is not a security verdict or execution authorization.'
