#!/usr/bin/env bash
# Usage: tools/dn1-gpu.sh instantiate | test [stems...] | gputest | fulltest | bench [cases...] | check
#                        | latency | latency-gpu | julia [args...] | smi
# Syncs engine-julia/ to dn1:~/code/BioNet-gpu/engine-julia (never the julia lane's directory).
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
REMOTE="code/BioNet-gpu/engine-julia"
THREADS="${THREADS:-4}"
ssh dn1 "mkdir -p ~/$REMOTE"
rsync -a --delete --exclude 'Manifest.toml' --exclude 'bench/results-*' "$HERE/" "dn1:$REMOTE/"
mode="${1:-test}"; shift || true
ARGS="$*"
ssh dn1 'bash -s' <<EOF
set -euo pipefail
cd ~/$REMOTE
J=\$HOME/.juliaup/bin/julia
case "$mode" in
  instantiate)
    JULIA_PKG_OFFLINE=true \$J --project=. --startup-file=no -e 'using Pkg; Pkg.instantiate(); Pkg.precompile()'
    if [ -f gpu/Project.toml ]; then
      \$J --project=gpu --startup-file=no -e 'using Pkg; Pkg.instantiate(); Pkg.precompile()'
      \$J --project=. --startup-file=no -e 'push!(LOAD_PATH, joinpath(pwd(), "gpu")); using BioNetEngine; using CUDA; Base.get_extension(BioNetEngine, :BioNetEngineCUDAExt) === nothing && error("extension not loaded"); println("ext ok functional=", CUDA.functional())'
    fi ;;
  test)        BIONET_GPU_ENV=/nonexistent JULIA_PKG_OFFLINE=true \$J --project=. --startup-file=no -t $THREADS test/runtests.jl $ARGS ;;
  gputest)     JULIA_PKG_OFFLINE=true \$J --project=. --startup-file=no -t $THREADS test/runtests.jl gpu ;;
  fulltest)    JULIA_PKG_OFFLINE=true \$J --project=. --startup-file=no -t $THREADS test/runtests.jl ;;
  bench)       nice -n 19 \$J --project=. --startup-file=no -t 8 bench/bench_gpu.jl $ARGS ;;
  check)       \$J --project=. --startup-file=no tools/gpu_check.jl ;;
  latency)     BIONET_BACKEND=cpu \$J --project=. --startup-file=no tools/latency.jl ;;
  latency-gpu) BIONET_BACKEND=gpu \$J --project=. --startup-file=no tools/latency.jl || true ;;
  julia)       \$J --project=. --startup-file=no -t $THREADS $ARGS ;;
  smi)         nvidia-smi --query-gpu=name,memory.used,memory.total,utilization.gpu --format=csv; nvidia-smi --query-compute-apps=pid,used_memory --format=csv ;;
  *) echo "unknown mode $mode"; exit 2 ;;
esac
EOF
