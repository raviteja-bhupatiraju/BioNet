#!/usr/bin/env bash
# Start the Julia engine standalone on dn1 for protocol debugging. It prints "LISTENING <port>".
# Talk to it from another ssh session, e.g. with `nc 127.0.0.1 <port>` and JSON-lines commands.
source "$(dirname "$0")/env.sh"
cd "$ROOT"; dn1-build check >/dev/null   # syncs the source
ssh -t dn1 "cd $REMOTE_DIR && $JULIA_DN1 --project=engine-julia -t auto engine-julia/src/main.jl"
