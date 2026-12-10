#!/usr/bin/env bash
# Usage: tools/dn1.sh instantiate | test [stems...] | bench [cases...] | julia [args...]
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
REMOTE="${BIONET_DN1_DIR:-code/BioNet-julia}/engine-julia"
THREADS="${THREADS:-4}"
ssh dn1 "mkdir -p ~/$REMOTE"
rsync -a --delete --exclude 'Manifest.toml' --exclude 'bench/results-*' "$HERE/" "dn1:$REMOTE/"
mode="${1:-test}"; shift || true
ARGS="$*"
ssh dn1 'bash -s' <<EOS
set -euo pipefail
cd ~/$REMOTE
export JULIA_PKG_OFFLINE=true
J=\$HOME/.juliaup/bin/julia
case "$mode" in
  instantiate) \$J --project=. --startup-file=no -e 'using Pkg; Pkg.instantiate(); Pkg.precompile()' ;;
  test)        \$J --project=. --startup-file=no -t $THREADS test/runtests.jl $ARGS ;;
  bench)       nice -n 19 \$J --project=. --startup-file=no -t $THREADS bench/bench.jl $ARGS ;;
  julia)       \$J --project=. --startup-file=no -t $THREADS $ARGS ;;
  *) echo "unknown mode $mode"; exit 2 ;;
esac
EOS
