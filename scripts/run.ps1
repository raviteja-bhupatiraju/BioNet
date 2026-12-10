<#
 Launch BioNet locally on the Windows host from a built binary. Always runs current code: unless -Binary or -NoBuild is given it first runs an incremental local build (MSVC, fast profile; a no-op when nothing changed).
 If no toolchain is available it falls back to an existing binary only when that binary is newer than every source file, else it stops. Binary sources, in order: -Binary, the local target-win build,
 dist\dn1\windows-release\bionet-app.exe (scripts/fetch-windows-dev.sh).
 Julia (optional): -Julia, else $env:BIONET_JULIA, else <app dir>\julia\bin\julia.exe (bundled installer), else julia on PATH.
 Without Julia the app still starts and uses its built-in engine.
 Engine: BIONET_ROOT is set to the folder that contains engine-julia\ (the app's folder when it has one, else the repo root).
#>
param([string]$Binary, [string]$Julia, [switch]$Headless, [switch]$Build, [switch]$NoBuild)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$stale = {
  param($exe)
  if (-not (Test-Path $exe)) { return $true }
  $t = (Get-Item $exe).LastWriteTime
  $src = @(Get-ChildItem "$root\crates", "$root\engine-julia", "$root\components" -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $_.FullName -notmatch '\\target\\' }) + @(Get-Item "$root\Cargo.toml")
  return [bool]($src | Where-Object { $_.LastWriteTime -gt $t } | Select-Object -First 1)
}
$localExe = "$root\target-win\x86_64-pc-windows-msvc\release\bionet-app.exe"
if (-not $Binary -and -not $NoBuild) {
  try { & "$PSScriptRoot\build-release.ps1" -Fast; if ($LASTEXITCODE -ne 0) { throw "local build failed" } }
  catch {
    Write-Warning "Could not build current code: $($_.Exception.Message)"
    if (& $stale $localExe) { throw "No current binary: build failed or no toolchain, and the existing build is older than the sources. Fix the build, or pass -NoBuild / -Binary to run an older one on purpose." }
  }
}
if (-not $Binary) {
  foreach ($c in @("$root\target-win\x86_64-pc-windows-msvc\release\bionet-app.exe", "$root\dist\dn1\windows-release\bionet-app.exe")) {
    if (Test-Path $c) { $Binary = $c; break }
  }
}
if (-not $Binary -or -not (Test-Path $Binary)) { throw "No bionet-app.exe found. Run scripts/fetch-windows-dev.sh in WSL or scripts\build-release.ps1." }
if (-not $Julia) { $Julia = $env:BIONET_JULIA }
if (-not $Julia) {
  $b = Join-Path (Split-Path -Parent $Binary) 'julia\bin\julia.exe'
  if (Test-Path $b) { $Julia = $b } else { $cmd = Get-Command julia -ErrorAction SilentlyContinue; if ($cmd) { $Julia = $cmd.Source } }
}
if ($Julia) { $env:BIONET_JULIA = $Julia }
else { Write-Host "note:   Julia not found (pass -Julia or set BIONET_JULIA); BioNet starts on its built-in engine." }
$appDir = Split-Path -Parent $Binary
$engineRoot = if (Test-Path (Join-Path $appDir 'engine-julia\src\main.jl')) { $appDir } else { $root }
$env:BIONET_ROOT = $engineRoot               # read by hostclient::locate_engine_root (<root>\engine-julia\src\main.jl)
$cg = Join-Path (Split-Path -Parent $Binary) 'bionet-codegen-julia.exe'
if (-not $env:BIONET_CODEGEN_JULIA -and (Test-Path $cg)) { $env:BIONET_CODEGEN_JULIA = $cg }   # host also finds the sibling exe itself
if (-not $env:JULIA_NUM_THREADS) { $env:JULIA_NUM_THREADS = [string][Math]::Min(8, [Environment]::ProcessorCount) }   # engine threads (host passes no -t)
$jl = if ($Julia) { "$Julia ($env:JULIA_NUM_THREADS threads)" } else { '(none: built-in engine)' }
Write-Host "app:    $Binary`njulia:  $jl`nengine: $engineRoot\engine-julia`ncodegen: $env:BIONET_CODEGEN_JULIA"
$args2 = @(); if ($Headless) { $args2 += @('--headless', '--frames', '120') }
# the release app is a GUI-subsystem program (no terminal of its own): -Wait keeps this script until it closes, -NoNewWindow lets --headless print here
if ($args2.Count) { $p = Start-Process -FilePath $Binary -ArgumentList $args2 -Wait -PassThru -NoNewWindow } else { $p = Start-Process -FilePath $Binary -Wait -PassThru }
exit $p.ExitCode
