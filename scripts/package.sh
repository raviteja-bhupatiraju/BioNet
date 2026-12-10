#!/usr/bin/env bash
# WSL wrapper: build the shipping binaries and the installer on the Windows host (long, single-threaded).
# e.g. scripts/package.sh   or   scripts/package.sh -SkipBuild   (builds slim + with-julia installers; -Flavor slim|bundled|both, -JuliaDir <path>, -WithGpu to ship CUDA.jl pre-instantiated)
exec powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$(wslpath -w "$(dirname "$0")/make-installer.ps1")" "$@"
