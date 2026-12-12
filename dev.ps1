# Voice-to-Text IME — Development environment setup script
# Run this script instead of calling cargo directly:
#   .\dev.ps1 build
#   .\dev.ps1 check
#   .\dev.ps1 run
#   .\dev.ps1 clippy

param([Parameter(ValueFromRemainingArguments)][string[]]$CargoArgs)

$VS_ROOT = "C:\Program Files\Microsoft Visual Studio\18\Community"
$MSVC_VER = "14.44.35207"  # VS 2022 17.14 era — CUDA 12.8 rejects MSVC 14.50+ (VS 2026)
$WIN_SDK = "10.0.26100.0"
$CUDA_VER = "v12.8"

$env:CUDA_PATH = "C:\Program Files\NVIDIA GPU Computing Toolkit\CUDA\$CUDA_VER"
$env:LIB = "$VS_ROOT\VC\Tools\MSVC\$MSVC_VER\lib\x64;" +
           "C:\Program Files (x86)\Windows Kits\10\Lib\$WIN_SDK\ucrt\x64;" +
           "C:\Program Files (x86)\Windows Kits\10\Lib\$WIN_SDK\um\x64"
$env:INCLUDE = "$VS_ROOT\VC\Tools\MSVC\$MSVC_VER\include;" +
               "C:\Program Files (x86)\Windows Kits\10\Include\$WIN_SDK\ucrt;" +
               "C:\Program Files (x86)\Windows Kits\10\Include\$WIN_SDK\um;" +
               "C:\Program Files (x86)\Windows Kits\10\Include\$WIN_SDK\shared"

# Add nvcc and cl.exe to PATH
$cudaBin = "$env:CUDA_PATH\bin"
$msvsBin = "$VS_ROOT\VC\Tools\MSVC\$MSVC_VER\bin\HostX64\x64"
$vcAux   = "$VS_ROOT\Common7\IDE\VC\VCPackages"  # auxiliary VS tools
foreach ($p in @($cudaBin, $msvsBin, $vcAux)) {
    if ($env:PATH -notlike "*$p*") { $env:PATH = "$p;$env:PATH" }
}

Write-Host "[dev.ps1] CUDA_PATH = $env:CUDA_PATH" -ForegroundColor Cyan
Write-Host "[dev.ps1] Running: cargo $CargoArgs" -ForegroundColor Cyan

cargo @CargoArgs
