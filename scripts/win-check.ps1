# Checks a signed setup the way a user gets it: the signatures, a silent install, the installed app started with
# --version, and the uninstall. .github/workflows/binaries.yml runs it.
#
#   scripts/win-check.ps1 dist/InboxClassic-Setup.exe
param([Parameter(Mandatory)][string]$Setup)
$ErrorActionPreference = 'Stop'
$version = [regex]::Match((Get-Content -Raw core/Cargo.toml), '(?m)^version = "([0-9.]+)"').Groups[1].Value
$folder = Join-Path $env:LOCALAPPDATA 'Programs\Inbox Classic'

function Assert-Signed([string]$File) {
    $signature = Get-AuthenticodeSignature $File
    if ($signature.Status -ne 'Valid') { throw "$File is not signed: $($signature.StatusMessage)" }
    if ($signature.SignerCertificate.Subject -notmatch 'Postal Systems') { throw "$File is signed by $($signature.SignerCertificate.Subject)" }
    if (-not $signature.TimeStamperCertificate) { throw "The signature of $File has no timestamp" }
    "$File is signed by $($signature.SignerCertificate.Subject)"
}

Assert-Signed $Setup
Start-Process $Setup -ArgumentList '/S' -Wait
Assert-Signed "$folder\InboxClassic.exe"
Assert-Signed "$folder\uninstall.exe"

# a windowed app, its answer comes through the pipe only when something waits for it
$said = & "$folder\InboxClassic.exe" --version | Out-String
if ($said.Trim() -ne "Inbox Classic $version") { throw "The installed app says '$($said.Trim())', not Inbox Classic $version" }
$said.Trim()

Start-Process "$folder\uninstall.exe" -ArgumentList '/S', "_?=$folder" -Wait
if (Test-Path "$folder\InboxClassic.exe") { throw 'The uninstaller left the app' }
'PASS'
