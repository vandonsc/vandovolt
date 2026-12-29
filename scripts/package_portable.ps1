param(
    [string]$BinaryPath = "target\x86_64-pc-windows-msvc\release\VandoVolt.exe",
    [string]$OutputDir = "dist"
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
            throw "VandoVolt.exe not found at '$BinaryPath'. Run 'cargo build --release --locked' first."
        }
    }

    $cargoToml = Get-Content "Cargo.toml" -Raw
    if ($cargoToml -match 'version\s*=\s*"([^"]+)"') {
        $version = $Matches[1]
    } else {
        throw "Could not parse package version from Cargo.toml."
    }

    $packageName = "VandoVolt-$version-win64-portable"
    $stageDir = Join-Path $OutputDir $packageName
    $zipPath = Join-Path $OutputDir "$packageName.zip"
    $checksumPath = Join-Path $OutputDir "SHA256SUMS.txt"

    if (Test-Path $stageDir) { Remove-Item -Recurse -Force $stageDir }
    if (Test-Path $zipPath) { Remove-Item -Force $zipPath }
    New-Item -ItemType Directory -Force -Path $stageDir | Out-Null

    Copy-Item $BinaryPath (Join-Path $stageDir "VandoVolt.exe")
    foreach ($extra in @("instalar.cmd", "desinstalar.cmd", "README.md", "README.pt-BR.md", "LICENSE", "THIRD_PARTY_NOTICES.md", "SECURITY.md")) {
        if (Test-Path $extra) {
            Copy-Item $extra (Join-Path $stageDir $extra)
        }
    }

    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [System.IO.Compression.ZipFile]::CreateFromDirectory(
        (Resolve-Path $stageDir).Path,
        (Join-Path (Resolve-Path $OutputDir).Path "$packageName.zip"),
        [System.IO.Compression.CompressionLevel]::Optimal,
        $false
    )

    $exeHash = (Get-FileHash (Join-Path $stageDir "VandoVolt.exe") -Algorithm SHA256).Hash.ToLowerInvariant()
    $zipHash = (Get-FileHash $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()

    @(
        "$zipHash  $packageName.zip"
        "$exeHash  VandoVolt.exe"
    ) | Set-Content -Path $checksumPath -Encoding ascii

    Remove-Item -Recurse -Force $stageDir

    Write-Output "Portable package created: $zipPath"
    Write-Output "Checksums written: $checksumPath"
    Get-Content $checksumPath
}
finally {
    Pop-Location
}
