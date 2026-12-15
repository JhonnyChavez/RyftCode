#Requires -Version 7.4
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$SourceRoot,
    [string]$ManifestPath,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$ExpectedManifestSha256
)

$ErrorActionPreference = 'Stop'
if (![IO.Path]::IsPathFullyQualified($SourceRoot)) { throw 'Use an absolute source root.' }
$root = [IO.Path]::TrimEndingDirectorySeparator([IO.Path]::GetFullPath($SourceRoot))
if (!$ManifestPath) { $ManifestPath = Join-Path $root 'SOURCE-MANIFEST.csv' }
if (![IO.Path]::IsPathFullyQualified($ManifestPath) -or
    ![string]::Equals([IO.Path]::GetFullPath($ManifestPath), (Join-Path $root 'SOURCE-MANIFEST.csv'),
        [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Use the SOURCE-MANIFEST.csv inside the source root.'
}

$dir = Get-Item -LiteralPath $root -Force
if (!$dir.PSIsContainer) { throw 'Source root must be a directory.' }
for ($parent = $dir; $parent; $parent = $parent.Parent) {
    if ($parent.Attributes -band [IO.FileAttributes]::ReparsePoint) {
        throw "Source root contains a reparse point: $($parent.FullName)"
    }
}
$manifest = Get-Item -LiteralPath $ManifestPath -Force
if ($manifest.PSIsContainer -or ($manifest.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
    throw 'Manifest must be a regular file.'
}
$digest = (Get-FileHash -LiteralPath $manifest.FullName -Algorithm SHA256).Hash
if ($digest -ne $ExpectedManifestSha256) { throw 'Source manifest SHA-256 mismatch.' }

$expected = [Collections.Generic.Dictionary[string,object]]::new([StringComparer]::OrdinalIgnoreCase)
foreach ($row in (Import-Csv -LiteralPath $manifest.FullName)) {
    $path = $row.Path
    if (!$path -or $path -notmatch '^[a-zA-Z0-9_. /-]+$' -or
        ($path.Split('/') | Where-Object { !$_ -or $_ -in '.', '..' -or $_.EndsWith('.') -or $_.EndsWith(' ') }) -or
        $path -eq 'SOURCE-MANIFEST.csv' -or
        $row.Sha256 -notmatch '^[a-fA-F0-9]{64}$' -or $row.Bytes -notmatch '^[0-9]+$' -or
        !$expected.TryAdd($path, $row)) {
        throw "Invalid or duplicate manifest entry: $path"
    }
}
if (!$expected.ContainsKey('Cargo.lock') -or !$expected.ContainsKey('Cargo.toml') -or
    !$expected.ContainsKey('rust-toolchain.toml')) { throw 'Required Cargo inputs are missing.' }

$directories = [Collections.Generic.Stack[string]]::new()
$directories.Push($root)
$seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
while ($directories.Count) {
    foreach ($item in (Get-ChildItem -LiteralPath $directories.Pop() -Force)) {
        $relative = [IO.Path]::GetRelativePath($root, $item.FullName).Replace('\', '/')
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw "Reparse point inside source snapshot: $relative"
        }
        if ($item.PSIsContainer) {
            $directories.Push($item.FullName)
            continue
        }
        if ($relative -ceq 'SOURCE-MANIFEST.csv') { continue }
        if (!$expected.ContainsKey($relative)) { throw "Unlisted file: $relative" }
        $row = $expected[$relative]
        if ($relative -cne $row.Path -or !$seen.Add($relative) -or $item.Length -ne [long]$row.Bytes -or
            (Get-FileHash -LiteralPath $item.FullName -Algorithm SHA256).Hash -ne $row.Sha256) {
            throw "Source entry mismatch: $relative"
        }
    }
}
if ($expected.Count -ne $seen.Count) {
    throw "Missing source files: $(@($expected.Keys | Where-Object { !$seen.Contains($_) }) -join ', ')"
}
[pscustomobject]@{ SourceRoot = $root; ManifestSha256 = $digest; VerifiedFiles = $seen.Count }
