# TinyFX installer for Windows.
#
#   irm https://github.com/Mo7sen007/tinyfx/releases/latest/download/install.ps1 | iex
#
# Environment variables:
#   TINYFX_INSTALL_DIR   install destination (default: %LOCALAPPDATA%\TinyFX\bin)
#   TINYFX_VERSION       release tag to install (default: latest)

[CmdletBinding()]
param(
    [string]$InstallDir = $(if ($env:TINYFX_INSTALL_DIR) { $env:TINYFX_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "TinyFX\bin" }),
    [string]$Version = $(if ($env:TINYFX_VERSION) { $env:TINYFX_VERSION } else { "latest" })
)

$ErrorActionPreference = "Stop"

$Repo = "Mo7sen007/tinyfx"
$Bin = "tinyfx"

# Only x86_64 Windows binaries are published. ARM64 Windows runs them through
# emulation, which works but is not separately built.
$Arch = switch ($env:PROCESSOR_ARCHITECTURE) {
    "AMD64" { "x86_64" }
    "ARM64" { "x86_64" }
    default { throw "Unsupported architecture: $env:PROCESSOR_ARCHITECTURE" }
}

$Target = "$Arch-pc-windows-msvc"
$Archive = "$Bin-$Target.zip"

$Base = if ($Version -eq "latest") {
    "https://github.com/$Repo/releases/latest/download"
} else {
    "https://github.com/$Repo/releases/download/$Version"
}

Write-Host "Installing $Bin ($Target) ..."

$Temp = Join-Path ([System.IO.Path]::GetTempPath()) ("tinyfx-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $Temp -Force | Out-Null

try {
    $ArchivePath = Join-Path $Temp $Archive
    try {
        Invoke-WebRequest -Uri "$Base/$Archive" -OutFile $ArchivePath -UseBasicParsing
    } catch {
        throw "Failed to download $Base/$Archive — no prebuilt binary for $Target?"
    }

    # Verify the checksum when the release publishes one.
    $ChecksumsPath = Join-Path $Temp "checksums.txt"
    try {
        Invoke-WebRequest -Uri "$Base/checksums.txt" -OutFile $ChecksumsPath -UseBasicParsing

        $line = Get-Content $ChecksumsPath | Where-Object { $_ -match [regex]::Escape(" $Archive") } | Select-Object -First 1
        if ($line) {
            $expected = ($line -split '\s+')[0]
            $actual = (Get-FileHash -Path $ArchivePath -Algorithm SHA256).Hash.ToLower()
            if ($expected.ToLower() -ne $actual) {
                throw "Checksum mismatch for $Archive (expected $expected, got $actual)"
            }
            Write-Host "  checksum verified"
        }
    } catch [System.Net.WebException] {
        # No checksums published; skip verification.
    }

    Expand-Archive -Path $ArchivePath -DestinationPath $Temp -Force

    $binary = Get-ChildItem -Path $Temp -Filter "$Bin.exe" -Recurse | Select-Object -First 1
    if (-not $binary) {
        throw "Could not find $Bin.exe in $Archive"
    }

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    Copy-Item -Path $binary.FullName -Destination (Join-Path $InstallDir "$Bin.exe") -Force

    Write-Host "  installed to $(Join-Path $InstallDir "$Bin.exe")"

    # Add to the *user* PATH so we never need administrator rights.
    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $entries = @()
    if ($userPath) { $entries = $userPath -split ';' | Where-Object { $_ } }

    if ($entries -notcontains $InstallDir) {
        $newPath = (($entries + $InstallDir) -join ';')
        [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
        Write-Host ""
        Write-Host "Added $InstallDir to your user PATH."
        Write-Host "Open a NEW terminal for the change to take effect."
    }

    Write-Host ""
    Write-Host "Done. Verify with: $Bin --version"
} finally {
    Remove-Item -Path $Temp -Recurse -Force -ErrorAction SilentlyContinue
}
