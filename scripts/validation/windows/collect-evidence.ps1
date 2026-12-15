#Requires -Version 7.4
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$EvidenceDir,
    [Parameter(Mandatory)][string]$CollectionDir
)

$ErrorActionPreference = 'Stop'
foreach ($path in @($EvidenceDir, $CollectionDir)) {
    if (![IO.Path]::IsPathFullyQualified($path)) { throw 'Use absolute evidence paths.' }
}
$source = Get-Item -LiteralPath $EvidenceDir -Force
$destination = [IO.Path]::GetFullPath($CollectionDir)
if (!$source.PSIsContainer -or (Test-Path -LiteralPath $destination)) {
    throw 'Use an existing evidence directory and a new collection directory.'
}
$parent = Get-Item -LiteralPath ([IO.Path]::GetDirectoryName($destination)) -Force
foreach ($directory in @($source, $parent)) {
    for ($entry = $directory; $entry; $entry = $entry.Parent) {
        if ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw "Evidence path contains a reparse point: $($entry.FullName)"
        }
    }
}
$allowed = @(
    'preflight.json', 'python-version.log', 'powershell-version.log',
    'cargo-version.log', 'rustc-version.log', 'verify-sources.log', 'build.log', 'tests.log',
    'optional-native_vt_client_receives_bracketed_paste_and_mouse.log',
    'optional-native_vt_composer_recovers_after_consecutive_interrupts.log',
    'optional-twenty_sessions_stay_live_and_exit.log', 'optional-installed_pwsh_round_trip.log',
    'pe-inspection.json', 'opencode-pre-execution.json'
)
$inputs = @(
    foreach ($name in $allowed) {
        $path = Join-Path $source.FullName $name
        if (!(Test-Path -LiteralPath $path)) { continue }
        $item = Get-Item -LiteralPath $path -Force
        if ($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw "Unsafe evidence entry: $name"
        }
        $item
    }
)
if (!$inputs.Count) { throw 'No recognized validation evidence was found.' }
$null = New-Item -ItemType Directory -Path $destination
$records = foreach ($item in $inputs) {
    $target = Join-Path $destination $item.Name
    $original = (Get-FileHash -LiteralPath $item.FullName -Algorithm SHA256).Hash
    Copy-Item -LiteralPath $item.FullName -Destination $target
    $digest = (Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash
    if ($digest -ne $original) { throw "Evidence changed while copying: $($item.Name)" }
    [pscustomobject]@{ Path = $item.Name; Sha256 = $digest; Bytes = (Get-Item -LiteralPath $target).Length }
}
$records | Export-Csv -LiteralPath (Join-Path $destination 'EVIDENCE-MANIFEST.csv')
Write-Output "Local collection: $destination"
Write-Output 'Review logs for private paths or other sensitive data before any authorized transfer.'
