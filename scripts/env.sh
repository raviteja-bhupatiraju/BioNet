# Shared by scripts/*.sh. Source it, don't run it.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROJ="$(basename "$ROOT")"            # dn1-build keys the remote dir on this name
REMOTE_DIR="~/code/$PROJ"
JULIA_DN1='$HOME/.juliaup/bin/julia'
