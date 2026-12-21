param(
    [string]$WorkspaceRoot = (Resolve-Path "$PSScriptRoot/../../..").Path
)

$ErrorActionPreference = 'Stop'
$target = Join-Path $WorkspaceRoot 'target/g3-targeted-stabilization'
New-Item -ItemType Directory -Force -Path $target | Out-Null
$fixture = Join-Path $target ('Review Fixture ' + [guid]::NewGuid().ToString('N'))
$source = Join-Path $fixture 'src'
New-Item -ItemType Directory -Path $fixture | Out-Null
New-Item -ItemType Directory -Path $source | Out-Null

function Write-FixtureFile([string]$path, [string[]]$lines) {
    [IO.File]::WriteAllText($path, (($lines -join "`n") + "`n"), [Text.UTF8Encoding]::new($false))
}

function Invoke-FixtureGit([string[]]$arguments) {
    & git -C $fixture @arguments
    if ($LASTEXITCODE -ne 0) { throw "Git terminó con código $LASTEXITCODE." }
}

Write-FixtureFile (Join-Path $source 'small.rs') @(
    "pub fn greeting() -> &'static str {",
    '    "Álamo · 日本語"',
    '}'
)
$medium = @(1..100 | ForEach-Object { "// Medium $_" })
$medium[1] = '// ' + ('abcdefghijklmnopqrstuvwxyz ' * 53) + ' → FIN'
Write-FixtureFile (Join-Path $source 'medium.rs') $medium
$large = @(1..10000 | ForEach-Object { "// Large $_" })
Write-FixtureFile (Join-Path $source 'large.rs') $large

Invoke-FixtureGit @('init', '--quiet', '--template=')
Invoke-FixtureGit @('config', '--local', 'core.autocrlf', 'false')
Invoke-FixtureGit @('-c', 'core.attributesFile=NUL', 'add', '--', 'src')
$medium[9] = '// First hunk · Álamo'
$medium[49] = '// Second hunk · 日本語'
$medium[89] = '// Third hunk'
Write-FixtureFile (Join-Path $source 'medium.rs') $medium
Write-FixtureFile (Join-Path $fixture 'README.md') @('# Untracked fixture')
Invoke-FixtureGit @('status', '--short')
Invoke-FixtureGit @('diff', '--numstat', '--', 'src/medium.rs')
Write-Output $fixture
