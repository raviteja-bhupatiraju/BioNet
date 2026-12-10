#!/usr/bin/env bash
# Headless run on dn1: scripts/run-headless.sh <network.json> <steps> [out.json]
# Needs the bionet-cli crate from the host lane.
source "$(dirname "$0")/env.sh"
NET="${1:?network.json}"; STEPS="${2:?steps}"; OUT="${3:-result.json}"
cd "$ROOT"; dn1-build check >/dev/null
scp -q "$NET" "dn1:$REMOTE_DIR/.net.json"
ssh dn1 'bash -s' "$PROJ" "$STEPS" "$OUT" <<'REMOTE'
source ~/rs-env.sh; PROJ="$1"; STEPS="$2"; OUT="$3"; cd ~/code/"$PROJ"
CARGO_TARGET_DIR=~/code/$PROJ/target cargo run -q -p bionet-host --bin bionet-cli -- run .net.json --steps "$STEPS" --out "$OUT"
REMOTE
scp -q "dn1:$REMOTE_DIR/$OUT" "./$OUT" && echo "wrote $OUT"
