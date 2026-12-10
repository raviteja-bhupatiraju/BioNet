#!/usr/bin/env bash
# WSL wrapper: run BioNet on the Windows host. Extra args pass through, e.g. scripts/run.sh -Build
exec powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$(wslpath -w "$(dirname "$0")/run.ps1")" "$@"
