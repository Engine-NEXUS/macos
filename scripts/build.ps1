# scripts/build.ps1 — cross-platform build helper (run on each OS).
# Usage:
#   pwsh ./scripts/build.ps1              # build frontend + tauri (release)
#   pwsh ./scripts/build.ps1 -Target aarch64-apple-darwin
#   pwsh ./scripts/build.ps1 -Bundles "nsis,msi"

param(
  [string]$Target = "",
  [string]$Bundles = ""
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$provenanceScript = Join-Path $root "scripts/build-provenance.mjs"

# Ensure Cargo bin is in PATH if present. Use platform separators: a literal
# backslash path and ';' PATH separator silently do nothing on macOS/Linux.
$cargoBinHome = if ($env:USERPROFILE) { $env:USERPROFILE } else { $env:HOME }
$cargoBin = Join-Path $cargoBinHome (Join-Path ".cargo" "bin")
$pathSep = if ($IsWindows -or $env:OS -eq "Windows_NT") { ";" } else { ":" }
if ($cargoBinHome -and (Test-Path $cargoBin) -and ($env:PATH -notlike "*$cargoBin*")) {
  $env:PATH = "$cargoBin$pathSep$env:PATH"
}

# Ensure LIBCLANG_PATH is set (needed for bindgen-based crates on Windows).
if (-not $env:LIBCLANG_PATH) {
  $llvmCandidates = @(
    "C:\Program Files\LLVM\bin",
    "C:\LLVM\bin",
    "C:\ProgramData\chocolatey\lib\llvm\tools\bin",
    "$env:USERPROFILE\scoop\apps\llvm\current\bin"
  )
  foreach ($cand in $llvmCandidates) {
    if (Test-Path "$cand\libclang.dll") {
      $env:LIBCLANG_PATH = $cand
      Write-Host "==> Set LIBCLANG_PATH=$cand" -ForegroundColor DarkGray
      break
    }
  }
}

# Check for MSVC linker on Windows
if ($IsWindows -or $env:OS -eq "Windows_NT") {
  if (-not (Get-Command "link.exe" -ErrorAction SilentlyContinue)) {
    Write-Host "==> Note: MSVC C++ Build Tools (link.exe) not found in PATH." -ForegroundColor Yellow
    Write-Host "    If linking fails, install via: winget install Microsoft.VisualStudio.2022.BuildTools --override `"--passive --wait --add Microsoft.VisualStudio.Workload.VCTools`"" -ForegroundColor Yellow
  }
}

Write-Host "==> Installing frontend deps" -ForegroundColor Cyan
npm --prefix frontend install
if ($LASTEXITCODE -ne 0) { throw "Frontend dependency install failed" }
$buildSource = node $provenanceScript source
if ($LASTEXITCODE -ne 0) { exit 1 }

Write-Host "==> Building frontend" -ForegroundColor Cyan
npm --prefix frontend run build

Write-Host "==> Building Tauri app" -ForegroundColor Cyan

# Resolve the npm-installed Tauri CLI by absolute path (CI installs
# @tauri-apps/cli via frontend/package.json). Do NOT rely on PATH.
$tauriCli = $null
$cliNames = @("tauri")
if ($IsWindows -or $env:OS -eq "Windows_NT") { $cliNames = @("tauri.cmd", "tauri") }
foreach ($cliName in $cliNames) {
  $candidate = Join-Path $root "frontend/node_modules/.bin/$cliName"
  if (Test-Path $candidate) { $tauriCli = $candidate; break }
}

$tauriBuildArgs = @("build", "--features", "custom-protocol,admin-brain")
if ($Target)  { $tauriBuildArgs += "--target"; $tauriBuildArgs += $Target }
if ($Bundles) { $tauriBuildArgs += "--bundles"; $tauriBuildArgs += $Bundles }

if ($tauriCli) {
  Write-Host "==> Using local Tauri CLI: $tauriCli" -ForegroundColor DarkGray
  Push-Location src-tauri
    & $tauriCli @tauriBuildArgs
  Pop-Location
} elseif (Get-Command "cargo-tauri" -ErrorAction SilentlyContinue) {
  Push-Location src-tauri
    cargo tauri @tauriBuildArgs
  Pop-Location
} else {
  Write-Host "==> Building release binary via Cargo (features: custom-protocol,admin-brain)" -ForegroundColor DarkGray
  Push-Location src-tauri
    $cargoBuildArgs = @("build", "--release", "--features", "custom-protocol,admin-brain")
    if ($Target) { $cargoBuildArgs += "--target"; $cargoBuildArgs += $Target }
    cargo @cargoBuildArgs
  Pop-Location
}
if ($LASTEXITCODE -ne 0) { throw "Release build failed; build record was not updated" }
if (-not $Target) {
  node $provenanceScript record $buildSource
  if ($LASTEXITCODE -ne 0) { throw "Release identity could not be recorded" }
}

Write-Host "==> Artifacts:" -ForegroundColor Green
if ($IsWindows -or $env:OS -eq "Windows_NT") {
  Get-ChildItem -Recurse src-tauri\target\release\bundle -Include *.exe,*.msi -ErrorAction SilentlyContinue | Select-Object FullName
} elseif ($IsMacOS) {
  Get-ChildItem -Recurse src-tauri/target/release/bundle -Include *.dmg,*.app -ErrorAction SilentlyContinue | Select-Object FullName
} else {
  Get-ChildItem -Recurse src-tauri/target/release/bundle -Include *.AppImage,*.deb -ErrorAction SilentlyContinue | Select-Object FullName
}

# --- Signing (Windows NSIS) ---
# Set these env vars in CI secrets to enable authenticode signing:
#   TAURI_SIGNING_PRIVATE_KEY (base64 of EV cert pfx)
#   TAURI_SIGNING_PRIVATE_KEY_PASSWORD
# Tauri's NSIS bundler auto-signs when TAURI_SIGNING_PRIVATE_KEY is present.

# --- macOS notarization ---
# export APPLE_ID, APPLE_PASSWORD (app-specific), APPLE_TEAM_ID, APPLE_CERTIFICATE (p12 base64),
# APPLE_CERTIFICATE_PASSWORD in CI; `tauri build` invokes notarytool automatically.
