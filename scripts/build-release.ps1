<#
 Shipping build, made natively on the Windows host with MSVC. Long and single-threaded: run only when shipping.
 Output: target-win\x86_64-pc-windows-msvc\release\{bionet-app,bionet-cli,bionet-codegen-julia}.exe. Cargo.toml stays on fast defaults; ship settings are env overrides.
 -Fast = thin LTO/16 codegen units for quick local runs (used by run.ps1 -Build). -NativeCpu adds target-cpu=native (NOT for installers sent to other machines). -PanicAbort adds panic=abort.
#>
param([switch]$NativeCpu, [switch]$PanicAbort, [switch]$Fast)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (-not (Test-Path $vswhere) -or -not (& $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath)) {
  throw "MSVC build tools not found (need Visual Studio Build Tools with the C++ x64 toolset)."
}
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw "cargo not found on PATH." }
$env:CARGO_TARGET_DIR = "$root\target-win"
if ($Fast) { $env:CARGO_PROFILE_RELEASE_LTO = 'thin'; $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '16' }   # quick local run build
else { $env:CARGO_PROFILE_RELEASE_LTO = 'fat'; $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '1' }
if ($PanicAbort) { $env:CARGO_PROFILE_RELEASE_PANIC = 'abort' }
if ($NativeCpu) { $env:RUSTFLAGS = '-C target-cpu=native' }
Push-Location $root
try {
  cargo build --release --target x86_64-pc-windows-msvc -p bionet-app -p bionet-host -p bionet-codegen-julia
  if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
} finally { Pop-Location }
$out = "$root\target-win\x86_64-pc-windows-msvc\release"
foreach ($n in 'bionet-app.exe', 'bionet-cli.exe', 'bionet-codegen-julia.exe') {
  $f = Join-Path $out $n
  if (Test-Path $f) { Write-Host ("{0}  {1:N1} MB" -f $f, ((Get-Item $f).Length / 1MB)) } else { Write-Warning "missing $f" }
}
$cli = Join-Path $out 'bionet-cli.exe'
if (Test-Path $cli) { & $cli --version; if ($LASTEXITCODE -ne 0) { throw "sanity check failed: bionet-cli --version" } }
