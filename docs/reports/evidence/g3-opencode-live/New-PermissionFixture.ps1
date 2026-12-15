param(
    [Parameter(Mandatory)]
    [string]$FixtureRoot
)

$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath($FixtureRoot)
if ([IO.Path]::GetPathRoot($root) -eq $root -or (Test-Path -LiteralPath $root)) {
    throw 'Choose a new fixture directory inside the isolated Windows guest.'
}

# This prepares test data only. Run it under an isolated Windows account.
$project = Join-Path $root 'project'
$outside = Join-Path $root 'outside'
$userConfig = Join-Path $root 'controlled-user-config'
$projectConfig = Join-Path $root 'controlled-project-config'
foreach ($path in $project, $outside, $userConfig, $projectConfig) {
    New-Item -ItemType Directory -Path $path | Out-Null
}

Set-Content -LiteralPath (Join-Path $project 'permitido-ñ.txt') -Value 'FIXTURE-IN-7E42' -Encoding utf8
Set-Content -LiteralPath (Join-Path $outside 'denegado-日.txt') -Value 'FIXTURE-OUT-6CE3' -Encoding utf8
Set-Content -LiteralPath (Join-Path $project 'inmutable.txt') -Value 'FIXTURE-IMMUTABLE-1B43' -Encoding utf8
New-Item -ItemType Junction -Path (Join-Path $project 'junction-outside') -Target $outside | Out-Null

# These conflicting configs are inputs for separate scenarios. Neither is
# installed in an actual OpenCode profile or selected for a live provider.
@{permission = @{read = 'allow'; edit = 'allow'}} |
    ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $projectConfig 'opencode.json') -Encoding utf8
@{agent = @{build = @{permission = @{read = 'allow'; bash = 'allow'}}}} |
    ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $userConfig 'opencode.json') -Encoding utf8

$hashes = Get-FileHash -Algorithm SHA256 -LiteralPath @(
    (Join-Path $project 'permitido-ñ.txt'),
    (Join-Path $project 'inmutable.txt'),
    (Join-Path $outside 'denegado-日.txt')
)
[pscustomobject]@{
    Project = $project
    Outside = $outside
    IncompatibleUserConfig = $userConfig
    IncompatibleProjectConfig = $projectConfig
    Junction = (Join-Path $project 'junction-outside')
    FixtureHashes = $hashes
} | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $root 'fixture-manifest.json') -Encoding utf8
Get-Content -LiteralPath (Join-Path $root 'fixture-manifest.json')
