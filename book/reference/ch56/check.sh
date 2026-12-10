#!/bin/bash
# usage: check.sh [extra book-check args]   (syncs lane files into the dn1 run tree and runs bionet-book-check)
cd /mnt/c/code/BioNet-book-ch56
rsync -a components/cable_passive.bn components/cable_hh.bn dn1:code/BioNet-book-ch56-run/components/
rsync -a examples/book_ch05_* examples/book_ch06_* dn1:code/BioNet-book-ch56-run/examples/
[ -d lessons/14_book_ch5_cable ] && rsync -a lessons/14_book_ch5_cable lessons/15_book_ch6_compartments dn1:code/BioNet-book-ch56-run/lessons/ 2>/dev/null
ssh dn1 "bash -s -- $*" <<'EOF'
cd ~/code/BioNet-book-ch56-run
T=~/code/targets/BioNet-book-ch56-test/debug
export BIONET_JULIA=~/.juliaup/bin/julia BIONET_CODEGEN_JULIA=$T/bionet-codegen-julia
args="$@"
if [ -z "$args" ]; then for d in examples/book_ch05_* examples/book_ch06_*; do args="$args --only $(basename $d)"; done; args="$args --no-lessons"; fi
$T/bionet-book-check --root . $args --report /tmp/ch56r.json 2>&1 | grep -v "^\[book-check\]" | tail -60
EOF
