[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$CandidatePath,
    [Parameter(Mandatory)][string]$SourceRoot,
    [Parameter(Mandatory)][string]$EvidenceDir
)
$ErrorActionPreference = 'Stop'
try {
    if (-not [IO.Path]::IsPathFullyQualified($CandidatePath) -or -not (Test-Path -LiteralPath $CandidatePath -PathType Leaf)) { throw 'CandidatePath must be an absolute existing file.' }
    if (-not [IO.Path]::IsPathFullyQualified($EvidenceDir) -or -not (Test-Path -LiteralPath $EvidenceDir -PathType Container)) { throw 'EvidenceDir must be an absolute existing directory.' }
    if (-not [IO.Path]::IsPathFullyQualified($SourceRoot) -or -not (Test-Path -LiteralPath $SourceRoot -PathType Container)) { throw 'SourceRoot must be an absolute existing directory.' }
    $root = (Resolve-Path -LiteralPath $SourceRoot).Path.TrimEnd('\')
    $evidence = (Resolve-Path -LiteralPath $EvidenceDir).Path.TrimEnd('\')
    foreach ($path in @($root, $evidence)) {
        $item = Get-Item -LiteralPath $path -Force
        while ($null -ne $item) {
            if (($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { throw "Reparse point in validation path: $($item.FullName)" }
            $item = $item.Parent
        }
    }
    if ($evidence.Equals($root, [StringComparison]::OrdinalIgnoreCase) -or $evidence.StartsWith($root + '\', [StringComparison]::OrdinalIgnoreCase)) { throw 'EvidenceDir must be outside SourceRoot.' }
    $candidate = (Resolve-Path -LiteralPath $CandidatePath).Path
    $buildRoot = Join-Path $evidence 'build-target'
    if (-not (Test-Path -LiteralPath $buildRoot -PathType Container)) { throw 'Evidence build-target does not exist.' }
    $buildRoot = (Resolve-Path -LiteralPath $buildRoot).Path.TrimEnd('\')
    if (-not $candidate.StartsWith($buildRoot + '\', [StringComparison]::OrdinalIgnoreCase)) { throw 'Candidate must be inside this evidence directory build-target.' }
    $candidateItem = Get-Item -LiteralPath $candidate -Force
    while ($null -ne $candidateItem) {
        if (($candidateItem.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { throw "Reparse point in candidate path: $($candidateItem.FullName)" }
        $candidateItem = $candidateItem.Parent
    }
    $file = [IO.File]::Open($candidate, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
    $reader = [IO.BinaryReader]::new($file)
    try {
        if ($file.Length -lt 64 -or $reader.ReadUInt16() -ne 0x5a4d) { throw 'Not an MZ file.' }
        $file.Position = 0x3c; $peOffset = $reader.ReadUInt32()
        if ($peOffset -gt ($file.Length - 24)) { throw 'Invalid PE header offset.' }
        $file.Position = $peOffset
        if ($reader.ReadUInt32() -ne 0x00004550) { throw 'Invalid PE signature.' }
        $machine = $reader.ReadUInt16(); $count = $reader.ReadUInt16(); $timestamp = $reader.ReadUInt32()
        if ($machine -ne 0x8664) { throw 'Expected AMD64 PE image.' }
        $file.Position += 8; $optionalSize = $reader.ReadUInt16(); $characteristics = $reader.ReadUInt16()
        $optionalStart = $file.Position
        if ($count -gt 96 -or $optionalSize -lt 70 -or ($optionalStart + $optionalSize + 40 * $count) -gt $file.Length) { throw 'Invalid or truncated PE headers.' }
        $magic = $reader.ReadUInt16()
        if ($magic -ne 0x20b) { throw 'Expected a PE32+ image.' }
        $file.Position = $optionalStart + 68; $subsystem = $reader.ReadUInt16()
        $file.Position = $optionalStart + $optionalSize
        $sections = @()
        for ($i = 0; $i -lt $count; $i++) {
            $name = [Text.Encoding]::ASCII.GetString($reader.ReadBytes(8)).TrimEnd([char]0)
            $virtualSize = $reader.ReadUInt32(); $virtualAddress = $reader.ReadUInt32(); $rawSize = $reader.ReadUInt32(); $rawOffset = $reader.ReadUInt32()
            $file.Position += 12; $flags = $reader.ReadUInt32()
            $sections += [ordered]@{ Name=$name; VirtualSize=$virtualSize; VirtualAddress=$virtualAddress; RawSize=$rawSize; RawOffset=$rawOffset; Characteristics=('0x{0:X8}' -f $flags); Executable=[bool]($flags -band 0x20000000); Writable=[bool]($flags -band 0x80000000) }
        }
        $result = [ordered]@{ Utc=[DateTime]::UtcNow.ToString('o'); Path=$candidate; Bytes=$file.Length; Sha256=(Get-FileHash -LiteralPath $candidate -Algorithm SHA256).Hash; Machine=('0x{0:X4}' -f $machine); PeMagic=('0x{0:X4}' -f $magic); TimeDateStamp=$timestamp; Subsystem=$subsystem; Characteristics=('0x{0:X4}' -f $characteristics); Sections=$sections; Authenticode=(Get-AuthenticodeSignature -LiteralPath $candidate).Status.ToString(); Limitations='Headers only; imports, resources, Defender scan and independent comparison require separate review.' }
        $result | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $evidence 'pe-inspection.json') -Encoding utf8
        Write-Output 'PE header inspection recorded; this does not approve execution.'
    } finally { $reader.Dispose(); $file.Dispose() }
} catch { Write-Error $_; exit 1 }
