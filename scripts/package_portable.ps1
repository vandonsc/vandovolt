param(
    [string]$BinaryPath = "target\x86_64-pc-windows-msvc\release\VandoVolt.exe",
    [string]$OutputDir = "dist",
    [string]$TagName = ""
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $RepoRoot

try {
    if (-not (Test-Path $BinaryPath)) {
        if (Test-Path "target\release\VandoVolt.exe") {
            $BinaryPath = "target\release\VandoVolt.exe"
        } else {
            throw "VandoVolt.exe not found at '$BinaryPath'. Run 'cargo build --release --locked --target x86_64-pc-windows-msvc' first."
        }
    }

    $cargoToml = Get-Content "Cargo.toml" -Raw
    if ($cargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
        $version = $Matches[1]
    } else {
        throw "Could not parse package version from Cargo.toml."
    }

    $resolvedTag = if ([string]::IsNullOrWhiteSpace($TagName)) { "v$version" } else { $TagName }
    if ($resolvedTag -ne "v$version") {
        throw "Tag '$resolvedTag' does not match Cargo.toml version 'v$version'."
    }

    # Validate compiled executable metadata before packaging.
    $exeItem = Get-Item $BinaryPath
    $vi = $exeItem.VersionInfo
    if ($exeItem.Name -ne "VandoVolt.exe") {
        throw "Unexpected executable filename: '$($exeItem.Name)' (expected 'VandoVolt.exe')."
    }
    if ($vi.ProductName -ne "VandoVolt" -or $vi.FileDescription -ne "VandoVolt" -or $vi.OriginalFilename -ne "VandoVolt.exe") {
        throw "Invalid executable VersionInfo metadata: ProductName='$($vi.ProductName)', FileDescription='$($vi.FileDescription)', OriginalFilename='$($vi.OriginalFilename)'."
    }
    if ($vi.FileVersion -ne $version) {
        throw "Executable FileVersion '$($vi.FileVersion)' does not match Cargo.toml version '$version'."
    }

    foreach ($required in @("docs\PORTABLE_README.txt", "LICENSE", "THIRD_PARTY_NOTICES.md")) {
        if (-not (Test-Path $required)) {
            throw "Required distribution file missing: '$required'."
        }
    }

    $packageName = "VandoVolt-$resolvedTag-windows-x64"
    $stageDir = Join-Path $OutputDir $packageName
    $zipPath = Join-Path $OutputDir "$packageName.zip"
    $checksumPath = Join-Path $OutputDir "SHA256SUMS.txt"

    New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null
    if (Test-Path $stageDir) { Remove-Item -Recurse -Force $stageDir }
    if (Test-Path $zipPath) { Remove-Item -Force $zipPath }
    New-Item -ItemType Directory -Force -Path $stageDir | Out-Null

    Copy-Item $BinaryPath (Join-Path $stageDir "VandoVolt.exe")
    Copy-Item "docs\PORTABLE_README.txt" (Join-Path $stageDir "README.txt")
    Copy-Item "LICENSE" (Join-Path $stageDir "LICENSE")
    Copy-Item "THIRD_PARTY_NOTICES.md" (Join-Path $stageDir "THIRD_PARTY_NOTICES.md")

    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $resolvedZipPath = Join-Path (Resolve-Path $OutputDir).Path "$packageName.zip"
    [System.IO.Compression.ZipFile]::CreateFromDirectory(
        (Resolve-Path $stageDir).Path,
        $resolvedZipPath,
        [System.IO.Compression.CompressionLevel]::Optimal,
        $false
    )

    $zipHash = (Get-FileHash $resolvedZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
    "$zipHash  $packageName.zip" | Set-Content -Path $checksumPath -Encoding ascii

    Remove-Item -Recurse -Force $stageDir

    Write-Output "Portable package created: $resolvedZipPath"
    Write-Output "Checksums written: $checksumPath"
    Get-Content $checksumPath
}
finally {
    Pop-Location
}
