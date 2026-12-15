Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Resolve-ExistingFile([string]$Path, [string]$Name) {
    if (-not [IO.Path]::IsPathFullyQualified($Path) -or -not (Test-Path -LiteralPath $Path -PathType Leaf)) { throw "$Name must be an absolute existing file: $Path" }
    (Resolve-Path -LiteralPath $Path).Path
}

function Initialize-Validation([string]$SourceRoot, [string]$EvidenceDir, [string]$PythonPath, [string]$PwshPath, [string]$CargoPath, [bool]$IsolatedEnvironmentConfirmed) {
    if (-not $IsolatedEnvironmentConfirmed) { throw 'Explicit confirmation of an independent isolated Windows environment is required.' }
    if ($env:OS -ne 'Windows_NT' -or $env:PROCESSOR_ARCHITECTURE -ne 'AMD64') { throw 'Windows x64 is required.' }
    if (-not [IO.Path]::IsPathFullyQualified($SourceRoot) -or -not (Test-Path -LiteralPath $SourceRoot -PathType Container)) { throw 'SourceRoot must be an absolute existing directory.' }
    if (-not [IO.Path]::IsPathFullyQualified($EvidenceDir)) { throw 'EvidenceDir must be absolute.' }
    $root = (Resolve-Path -LiteralPath $SourceRoot).Path.TrimEnd('\')
    $destination = [IO.Path]::GetFullPath($EvidenceDir).TrimEnd('\')
    if ($destination.Equals($root, [StringComparison]::OrdinalIgnoreCase) -or $destination.StartsWith($root + '\', [StringComparison]::OrdinalIgnoreCase)) { throw 'EvidenceDir must be outside SourceRoot.' }
    if (-not (Test-Path -LiteralPath $destination -PathType Container)) { throw 'EvidenceDir must already exist outside SourceRoot.' }
    $destination = (Resolve-Path -LiteralPath $destination).Path.TrimEnd('\')
    if ($destination.Equals($root, [StringComparison]::OrdinalIgnoreCase) -or $destination.StartsWith($root + '\', [StringComparison]::OrdinalIgnoreCase)) { throw 'Resolved EvidenceDir is inside SourceRoot.' }
    # Reject junctions/symlinks in both paths: lexical checks alone cannot establish containment.
    foreach ($path in @($root, $destination)) {
        $item = Get-Item -LiteralPath $path -Force
        while ($null -ne $item) {
            if (($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { throw "Reparse point in validation path: $($item.FullName)" }
            $item = $item.Parent
        }
    }
    $python = Resolve-ExistingFile $PythonPath 'PythonPath'
    $pwsh = Resolve-ExistingFile $PwshPath 'PwshPath'
    $cargo = Resolve-ExistingFile $CargoPath 'CargoPath'
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = [Security.Principal.WindowsPrincipal]::new($identity)
    if ($principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { throw 'Run as a standard, non-administrator user.' }
    $defender = Get-MpComputerStatus -ErrorAction Stop
    if (-not $defender.AntivirusEnabled -or -not $defender.RealTimeProtectionEnabled -or -not $defender.AMServiceEnabled) { throw 'Defender antivirus, service, and real-time protection must be enabled.' }
    $threats = @(Get-MpThreat -ErrorAction Stop | Where-Object { $_.IsActive })
    if ($threats.Count -gt 0) { throw 'Active Defender threats require investigation before validation.' }
    $env:RUSTUP_AUTO_INSTALL = '0'
    $env:RUSTUP_NO_UPDATE_CHECK = '1'
    $env:CARGO_NET_OFFLINE = 'true'
    foreach ($name in @('RUSTC_WRAPPER','RUSTC_WORKSPACE_WRAPPER','RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS')) {
        if ([Environment]::GetEnvironmentVariable($name)) { throw "Inherited $name is not permitted." }
    }
    return @{ Root = $root; Evidence = $destination; Python = $python; Pwsh = $pwsh; Cargo = $cargo; Defender = $defender }
}

function Invoke-Logged([string]$File, [string[]]$Arguments, [string]$Log) {
    $invocation = [ordered]@{ Executable = $File; Arguments = @($Arguments) } | ConvertTo-Json -Compress
    Set-Content -LiteralPath $Log -Value "Command=$invocation" -Encoding utf8
    & $File @Arguments *>&1 | Out-File -LiteralPath $Log -Encoding utf8 -Append
    $code = $LASTEXITCODE
    Add-Content -LiteralPath $Log -Value "ExitCode=$code"
    if ($code -ne 0) { throw "Command failed ($code); see $Log" }
}

function Confirm-Sources($Context, [string]$ManifestPath, [string]$ExpectedManifestSha256) {
    $verify = Join-Path $Context.Root 'scripts/validation/windows/verify-sources.ps1'
    Invoke-Logged $Context.Pwsh @('-NoProfile','-NonInteractive','-File',$verify,'-SourceRoot',$Context.Root,'-ManifestPath',$ManifestPath,'-ExpectedManifestSha256',$ExpectedManifestSha256) (Join-Path $Context.Evidence 'verify-sources.log')
}
