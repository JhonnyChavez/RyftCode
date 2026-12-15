# Offline fixture for a real Windows PowerShell PTY.
# It emits terminal protocol sequences and exits without network or user input.
[CmdletBinding()]
param(
    [ValidateRange(1, 100000)]
    [int]$StressLines = 0
)

$utf8 = [System.Text.UTF8Encoding]::new($false)
[Console]::OutputEncoding = $utf8
$stdout = [Console]::OpenStandardOutput()
$escape = [char]27
$csi = [string]::Concat($escape, [char]91)

function Write-TerminalBytes {
    param([Parameter(Mandatory)][byte[]]$Bytes)
    $stdout.Write($Bytes, 0, $Bytes.Length)
    $stdout.Flush()
}

function Write-TerminalText {
    param([Parameter(Mandatory)][string]$Text)
    Write-TerminalBytes -Bytes $utf8.GetBytes($Text)
}

# Send a multi-byte character across separate writes to verify incremental UTF-8 decoding.
$unicodeText = [string]::Concat(
    'fragmented: caf', [char]0x00E9, ' ',
    [char]0x6F22, [char]0x5B57, ' ',
    [char]0xD83D, [char]0xDE00, "`r`n"
)
$splitUnicode = $utf8.GetBytes($unicodeText)
Write-TerminalBytes -Bytes $splitUnicode[0..15]
Write-TerminalBytes -Bytes $splitUnicode[16..($splitUnicode.Length - 1)]

Write-TerminalText ([string]::Concat($csi, '38;2;255;87;34mtruecolor-orange', $csi, '0m '))
Write-TerminalText ([string]::Concat($csi, '48;2;16;42;26m', $csi, '38;2;250;250;250mrgb-background', $csi, "0m`r`n"))
$boxDrawing = [string]::Concat(
    'box: ', [char]0x250C, [char]0x2500, [char]0x252C, [char]0x2500, [char]0x2510, "`r`n",
    '     ', [char]0x2502, ' ', [char]0x2502, ' ', [char]0x2502, "`r`n",
    '     ', [char]0x2514, [char]0x2500, [char]0x2534, [char]0x2500, [char]0x2518, "`r`n"
)
Write-TerminalText $boxDrawing

# Alternate-screen enter, redraw, and exit exercise the corresponding emulator mode.
Write-TerminalText ([string]::Concat($csi, '?1049h', $csi, '2J', $csi, "Halternate-screen`r`n", $csi, '?1049l'))
Write-TerminalText "returned-from-alternate-screen`r`n"

for ($line = 1; $line -le $StressLines; $line++) {
    Write-TerminalText ("stress:{0:D6} payload=0123456789abcdef`r`n" -f $line)
}

Write-TerminalText "fixture-complete`r`n"
