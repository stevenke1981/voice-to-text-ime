#!/usr/bin/env pwsh
# Local packaging script for voice-to-text-ime
# Builds release, stages the .exe in dist/, and creates a versioned zip archive.

$ErrorActionPreference = "Stop"

# ── Load MSVC environment (required by nvcc / CUDA build and slint-build cc) ───
$vsWhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
if (Test-Path $vsWhere) {
    $vsPath = & $vsWhere -latest -property installationPath 2>$null
    if ($vsPath) {
        $vcvars = Join-Path $vsPath "VC\Auxiliary\Build\vcvars64.bat"
        if (Test-Path $vcvars) {
            Write-Host "[ENV] Loading MSVC environment from $vcvars" -ForegroundColor DarkGray
            $envLines = cmd /c "`"$vcvars`" > nul 2>&1 && set" 2>$null
            foreach ($line in $envLines) {
                if ($line -match "^([^=]+)=(.*)$") {
                    [System.Environment]::SetEnvironmentVariable($matches[1], $matches[2], "Process")
                }
            }
            Write-Host "[ENV] MSVC ready." -ForegroundColor DarkGray
        } else {
            Write-Warning "vcvars64.bat not found at $vcvars"
        }
    }
} else {
    Write-Warning "vswhere.exe not found — build may fail if cl.exe is not in PATH"
}

# ── Cargo PATH ────────────────────────────────────────────────────────────────
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

# ── Build ─────────────────────────────────────────────────────────────────────
Write-Host ""
Write-Host "[PACKAGE] Building voice-to-text-ime (release)..." -ForegroundColor Cyan
cargo build --release
if ($LASTEXITCODE -ne 0) {
    Write-Host "[FAIL] Release build failed." -ForegroundColor Red
    exit 1
}
Write-Host "[OK] Release build succeeded." -ForegroundColor Green

# ── Read VERSION from Cargo.toml using Select-String ──────────────────────────
$versionMatch = Select-String -Path "Cargo.toml" -Pattern '^\s*version\s*=\s*"([^"]+)"' | Select-Object -First 1
if (-not $versionMatch) {
    Write-Error "Could not parse version from Cargo.toml"
    exit 1
}
$version = $versionMatch.Matches[0].Groups[1].Value
Write-Host "[VERSION] $version" -ForegroundColor Yellow

# ── Create dist/ and copy .exe ────────────────────────────────────────────────
$distDir = "dist"
if (Test-Path $distDir) {
    Write-Host "[CLEAN] Removing existing $distDir/" -ForegroundColor DarkGray
    Remove-Item $distDir -Recurse -Force
}
New-Item -ItemType Directory -Path $distDir | Out-Null

$exeName = "voice-to-text-ime.exe"
$exeSrc  = Join-Path "target" "release" $exeName
$exeDst  = Join-Path $distDir $exeName

if (-not (Test-Path $exeSrc)) {
    Write-Error "Expected binary not found: $exeSrc"
    exit 1
}

Copy-Item $exeSrc $exeDst -Force
Write-Host "[COPY] $exeName -> $distDir/" -ForegroundColor Green

# ── Create versioned zip ──────────────────────────────────────────────────────
$zipName = "voice-to-text-ime-v$version.zip"
$zipPath = Join-Path $distDir $zipName

Write-Host "[ZIP] Creating $zipName ..." -ForegroundColor Cyan
Compress-Archive -Path $exeDst -DestinationPath $zipPath -Force

Write-Host "[OK] Packaged successfully: $zipPath" -ForegroundColor Green
Write-Host ""
Get-ChildItem $distDir | Format-Table -AutoSize
