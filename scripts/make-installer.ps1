<#
 Package the build-release.ps1 output into dist\installer\ with Inno Setup (iscc).
 Layout installed: app + cli exe, engine-julia\, components\, lessons\, examples\, book\reference\out\, docs\html\ (HTML guides; run scripts/build-docs.sh in WSL after editing docs/guide), the font licence,
 and (default) a bundled Julia runtime as {app}\julia. Runtime data (tutorial, game, lessons, examples, components) is
 embedded in bionet-app.exe. Never the book PDF or SimTut.html.

 Installers (dist\installer\):
   BioNet-Setup-<ver>.exe        default: bundles a Julia 1.13 runtime (large; every lesson works offline)
   BioNet-Setup-<ver>-slim.exe   slim: uses Julia 1.13 from PATH / BIONET_JULIA; the installer offers (checked by default) to
                                 install or update Julia with winget, and warns when neither Julia nor winget exists;
                                 without Julia the app runs the built-in engine
 -Flavor bundled|slim|both (default bundled). The runtime comes from -JuliaDir (an unpacked Julia install containing
 bin\julia.exe), else is detected from the julia on PATH (Sys.BINDIR). 'bundled' fails without a runtime (use
 -Flavor slim); 'both' then builds the slim installer only, with a warning.
 -WithGpu (bundled only, needs internet on the build machine): instantiates engine-julia\gpu (CUDA.jl) with the bundled
 Julia into dist\gpu-stage and ships its Manifest.toml plus the packages in {app}\julia\local\share\julia (on the
 bundled Julia's default DEPOT_PATH), so GPU support works on student machines without a download or admin rights.
 Adds roughly 1-3 GB. Without it, GPU users instantiate once themselves (docs/guide/install-and-troubleshooting.md).
 -SkipBuild repackages an existing build. Version comes from Cargo.toml [workspace.package].
#>
param([switch]$SkipBuild, [ValidateSet('slim','bundled','both')][string]$Flavor = 'bundled', [string]$JuliaDir = '', [switch]$WithGpu)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if ($WithGpu -and $Flavor -eq 'slim') { throw "-WithGpu needs the bundled flavour (-Flavor bundled or both)." }
if (-not $SkipBuild) { & "$PSScriptRoot\build-release.ps1"; if ($LASTEXITCODE -ne 0) { throw "build failed" } }
$ver = (Select-String -Path "$root\Cargo.toml" -Pattern '^\s*version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches.Groups[1].Value
if (-not $ver) { throw "version not found in Cargo.toml" }
$html = "$root\docs\html\index.html"
if (-not (Test-Path $html)) { throw "docs\html is missing: run scripts/build-docs.sh (WSL, needs pandoc) first." }
$staleMd = Get-ChildItem "$root\docs\guide\*.md" | Where-Object { $_.LastWriteTime -gt (Get-Item $html).LastWriteTime } | Select-Object -First 1
if ($staleMd) { Write-Warning "docs\html is older than $($staleMd.Name): run scripts/build-docs.sh to refresh the HTML guides." }
$iscc = (Get-Command iscc -ErrorAction SilentlyContinue).Source
if (-not $iscc) { foreach ($p in "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe", "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe") { if (Test-Path $p) { $iscc = $p; break } } }
if (-not $iscc) { throw "Inno Setup (iscc) not found; install Inno Setup 6, then rerun." }
New-Item -ItemType Directory -Force "$root\dist\installer" | Out-Null
$buildDir = "$root\target-win\x86_64-pc-windows-msvc\release"
function Invoke-Iscc([string[]]$extra) {
  & $iscc "/DAppVersion=$ver" "/DSrcDir=$root" "/DBuildDir=$buildDir" "/O$root\dist\installer" @extra "$root\installer\bionet.iss"
  if ($LASTEXITCODE -ne 0) { throw "iscc failed" }
}
if ($Flavor -in 'slim','both') { Invoke-Iscc @("/DSlim=1", "/DOutName=BioNet-Setup-$ver-slim") }
if ($Flavor -in 'bundled','both') {
  if (-not $JuliaDir) {
    $j = Get-Command julia -ErrorAction SilentlyContinue
    if ($j) { $JuliaDir = (& $j.Source -e 'print(dirname(Sys.BINDIR))' 2>$null) }
  }
  if (-not $JuliaDir -or -not (Test-Path "$JuliaDir\bin\julia.exe")) {
    if ($Flavor -eq 'bundled') { throw "No Julia runtime found; pass -JuliaDir <unpacked Julia 1.13 install>, or -Flavor slim for the slim installer." }
    Write-Warning "Julia runtime not found; built the slim installer only (pass -JuliaDir to also build the bundled one)."
  } else {
    $jv = & "$JuliaDir\bin\julia.exe" --version
    if ($jv -notmatch 'julia version 1\.13\.') { throw "Expected Julia 1.13.x in $JuliaDir, found: $jv" }
    Write-Host "Bundling $jv from $JuliaDir"
    $wg = Get-Command winget -ErrorAction SilentlyContinue
    if ($wg) {
      $cur = (& winget show --id Julialang.Julia -e --source winget 2>$null | Select-String '^Version:\s*(\S+)' | Select-Object -First 1).Matches.Groups[1].Value
      if ($cur -and $jv -notmatch [regex]::Escape($cur)) { Write-Warning "Bundled Julia is not the current release ($jv; winget has $cur). Update it (winget upgrade --id Julialang.Julia) and pass the new -JuliaDir to ship the current one." }
    }
    $extra = @("/DJuliaDir=$JuliaDir", "/DOutName=BioNet-Setup-$ver")
    if ($WithGpu) {
      $stage = "$root\dist\gpu-stage"
      if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
      New-Item -ItemType Directory -Force "$stage\env", "$stage\depot" | Out-Null
      Copy-Item "$root\engine-julia\gpu\Project.toml" "$stage\env\"
      if (Test-Path "$root\engine-julia\gpu\Manifest.toml") { Copy-Item "$root\engine-julia\gpu\Manifest.toml" "$stage\env\" }
      $oldDepot = $env:JULIA_DEPOT_PATH
      $env:JULIA_DEPOT_PATH = "$stage\depot"
      try {
        Write-Host "Instantiating the GPU environment (CUDA.jl) into $stage (downloads; takes a while)"
        & "$JuliaDir\bin\julia.exe" "--project=$stage\env" -e 'using Pkg; Pkg.instantiate(); Pkg.precompile(); try; using CUDA; @show CUDA.functional(); catch e; @warn e; end'   # no double quotes: PowerShell 5.1 mangles them for native exes; a build machine without a GPU only warns
        if ($LASTEXITCODE -ne 0) { throw "GPU environment instantiate failed" }
      } finally { $env:JULIA_DEPOT_PATH = $oldDepot }
      if (-not (Test-Path "$stage\env\Manifest.toml")) { throw "no Manifest.toml after instantiate in $stage\env" }
      $extra += "/DGpuStage=$stage"
    }
    Invoke-Iscc $extra
  }
}
Get-ChildItem "$root\dist\installer\*.exe" | ForEach-Object { Write-Host ("{0}  {1:N1} MB" -f $_.FullName, ($_.Length / 1MB)) }
