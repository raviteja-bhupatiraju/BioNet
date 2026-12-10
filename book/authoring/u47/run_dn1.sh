#!/bin/bash
# usage: run_dn1.sh <unit-dir-glob e.g. u04_conductance_models> [lesson slugs...]
set -e
UNIT=$1; shift
rsync -a --delete /mnt/c/code/BioNet-tut-u47/Tutorial/ dn1:code/BioNet-tut-u47/Tutorial/
ssh dn1 "UNIT=$UNIT SLUGS='$*' bash -s" <<'REMOTE'
source ~/rs-env.sh
export BIONET_JULIA=$HOME/.juliaup/bin/julia
T=~/code/targets/BioNet-tut-u47-test/debug
export BIONET_CODEGEN_JULIA=$T/bionet-codegen-julia
R=~/code/BioNet-tut-u47
B=~/code/tut-u47-bcroot
rm -rf $B; mkdir -p $B/lessons $B/examples
for d in components engine-julia book; do ln -s $R/$d $B/$d; done
cd $R/Tutorial/$UNIT
S=${SLUGS:-$(ls -d t*/ | tr -d /)}
ONLY=""; DIRS=""
for s in $S; do cp -r $R/Tutorial/$UNIT/$s $B/lessons/19_book_$s; ONLY="$ONLY --only 19_book_$s"; DIRS="$DIRS $R/Tutorial/$UNIT/$s"; done
cd $R
echo "######## tutrun (full runner, deferred steps included)"
nice -n 5 $T/tutrun --root $R --deferred $DIRS || true
echo "######## bionet-book-check (official)"
cd $B && nice -n 5 $T/bionet-book-check --root $B $ONLY --quiet --report $B/report.json || echo "book-check exit $?"
REMOTE
