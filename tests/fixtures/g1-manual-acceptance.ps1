#requires -Version 5.1
[CmdletBinding(DefaultParameterSetName = 'NewRun')]
param(
    [Parameter(ParameterSetName = 'NewRun')]
    [switch]$NoLaunch,

    [Parameter(ParameterSetName = 'NewRun')]
    [switch]$RefinedRelease,

    [Parameter(Mandatory, ParameterSetName = 'Record')]
    [string]$RunDirectory,

    [Parameter(Mandatory, ParameterSetName = 'Record')]
    [ValidatePattern('^G1-MA-(0[1-9]|1[0-7])$')]
    [string]$TestId,

    [Parameter(Mandatory, ParameterSetName = 'Record')]
    [ValidateSet('PASS', 'FAIL', 'BLOCKED', 'NOT TESTED')]
    [string]$Status,

    [Parameter(ParameterSetName = 'Record')]
    [string]$Observed,

    [Parameter(ParameterSetName = 'Record')]
    [string[]]$Evidence = @()
)

$ErrorActionPreference = 'Stop'
$releaseHashes = @{
    'g1-final' = '675C6BDAD65F672DBA90864EFBD81549C5019DD0E2E3693C4BAAAFB2F69D7793'
    'g1-ui' = 'DED83393DECB33663DDF1EF12A88A573038DCC7F4B428036E099EC61C51205B9'
}
$profile = if ($RefinedRelease) { 'g1-ui' } else { 'g1-final' }
$expectedHash = $releaseHashes[$profile]
$repo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
$release = Join-Path $repo "target/$profile/release/ryftcode.exe"
$runs = Join-Path $repo 'target/g1-evidence/manual'
$run = $null
$csvOptions = @{ Encoding = 'UTF8' }
if ($PSVersionTable.PSVersion.Major -lt 6) { $csvOptions.NoTypeInformation = $true }

function Get-RecordedUtc {
    [DateTime]::UtcNow.ToString('o')
}

try {
    if ($PSCmdlet.ParameterSetName -eq 'Record') {
        $resolvedRuns = (Resolve-Path -LiteralPath $runs).Path
        $candidate = Get-Item -LiteralPath $RunDirectory
        if (!$candidate.PSIsContainer -or $candidate.Parent.FullName -ne $resolvedRuns) {
            throw 'Seleccione una carpeta de corrida directa dentro de target/g1-evidence/manual.'
        }
        $run = $candidate.FullName
        $manifest = Get-Content -LiteralPath (Join-Path $run 'environment.json') -Raw | ConvertFrom-Json
        if ($manifest.ReleaseSha256 -notin $releaseHashes.Values) {
            throw 'La corrida no corresponde al release de la matriz G1.'
        }

        $Status = $Status.ToUpperInvariant()
        if ($Status -ne 'NOT TESTED' -and [string]::IsNullOrWhiteSpace($Observed)) {
            throw 'Indique lo que observó o el motivo concreto del bloqueo con -Observed.'
        }
        if ($Status -in @('PASS', 'FAIL') -and !$Evidence.Count) {
            throw 'Guarde evidencia dentro de evidence y pase al menos un archivo mediante -Evidence.'
        }
        $evidenceRoot = Join-Path $run 'evidence'
        $evidencePrefix = $evidenceRoot + [IO.Path]::DirectorySeparatorChar
        $relativeEvidence = @(foreach ($file in $Evidence) {
            if ([IO.Path]::IsPathRooted($file)) {
                throw 'Use rutas relativas a la carpeta evidence de la corrida.'
            }
            $fullPath = [IO.Path]::GetFullPath((Join-Path $evidenceRoot $file))
            if (!$fullPath.StartsWith($evidencePrefix, [StringComparison]::OrdinalIgnoreCase) -or
                !(Test-Path -LiteralPath $fullPath -PathType Leaf)) {
                throw "No existe el archivo de evidencia dentro de la corrida: $file"
            }
            'evidence/' + ($fullPath.Substring($evidencePrefix.Length) -replace '\\', '/')
        })

        $resultsFile = Join-Path $run 'results.csv'
        $rows = @(Import-Csv -LiteralPath $resultsFile)
        $result = $rows | Where-Object Id -EQ $TestId
        if (@($result).Count -ne 1) {
            throw "El identificador $TestId no aparece de forma unica en results.csv."
        }
        $result.Status = $Status
        $result.Observed = $Observed
        $result.Evidence = $relativeEvidence -join ' | '
        $result.RecordedUtc = Get-RecordedUtc
        $temp = Join-Path $run ([guid]::NewGuid().ToString('N') + '.tmp')
        $backup = "$temp.bak"
        try {
            $rows | Export-Csv -LiteralPath $temp @csvOptions
            [IO.File]::Replace($temp, $resultsFile, $backup)
        } finally {
            if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp }
        }
        $result | ConvertTo-Json -Compress | Add-Content -LiteralPath (Join-Path $run 'history.jsonl') -Encoding UTF8
        Remove-Item -LiteralPath $backup
        Write-Output "$TestId $Status -> $resultsFile"
        return
    }

    $name = (Get-Date).ToUniversalTime().ToString('yyyyMMdd-HHmmss') + '-' + [guid]::NewGuid().ToString('N').Substring(0, 8)
    $run = (New-Item -ItemType Directory -Force (Join-Path $runs $name)).FullName
    New-Item -ItemType Directory (Join-Path $run 'evidence') | Out-Null
    $ids = 1..17 | ForEach-Object { 'G1-MA-{0:D2}' -f $_ }
    $ids | ForEach-Object {
        [pscustomobject]@{ Id = $_; Status = 'NOT TESTED'; Observed = ''; Evidence = ''; RecordedUtc = '' }
    } | Export-Csv -LiteralPath (Join-Path $run 'results.csv') @csvOptions

    if (!(Test-Path -LiteralPath $release -PathType Leaf)) {
        throw "Release G1 ausente: $release"
    }
    $actualHash = (Get-FileHash -LiteralPath $release -Algorithm SHA256).Hash
    if ($actualHash -ne $expectedHash) {
        throw "SHA-256 incompatible con el release G1: $actualHash"
    }
    $windows = Get-ItemProperty -LiteralPath 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
    $environment = [ordered]@{
        CreatedUtc = Get-RecordedUtc
        WindowsDisplayVersion = $windows.DisplayVersion
        WindowsBuild = "$($windows.CurrentBuild).$($windows.UBR)"
        Is64BitOS = [Environment]::Is64BitOperatingSystem
        PowerShell = $PSVersionTable.PSVersion.ToString()
        Culture = (Get-Culture).Name
        Release = $release
        ReleaseSha256 = $actualHash
        ReleaseProfile = $profile
        WorkingDirectory = $repo
        PythonAvailable = $null -ne (Get-Command python.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1)
        CodexAvailable = $null -ne (Get-Command codex.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1)
        LaunchPid = $null
    }
    $environmentFile = Join-Path $run 'environment.json'
    $environment | ConvertTo-Json | Set-Content -LiteralPath $environmentFile -Encoding UTF8
    if (!$NoLaunch) {
        $app = Start-Process -FilePath $release -WorkingDirectory $repo -PassThru
        $environment.LaunchPid = $app.Id
        $environment | ConvertTo-Json | Set-Content -LiteralPath $environmentFile -Encoding UTF8
    }
    Write-Output $run
} catch {
    if ($run) {
        $message = '{0} {1}' -f (Get-RecordedUtc), $_.Exception.Message
        Add-Content -LiteralPath (Join-Path $run 'errors.log') -Value $message -Encoding UTF8
        throw "$message. Corrida: $run"
    }
    throw
}
