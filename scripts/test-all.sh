#!/usr/bin/env bash
# One batch verification on dn1: sync+check, then clippy and the full test suite concurrently
# (separate target dirs, one lane each, as the dn1 rules require). Julia engine tests run alongside.
source "$(dirname "$0")/env.sh"
cd "$ROOT"
dn1-build check
ssh dn1 'bash -s' "$PROJ" "${NOGRADE:-0}" <<'REMOTE'
source ~/rs-env.sh
PROJ="$1"; NOGRADE="$2"; cd ~/code/"$PROJ"
export PATH=$HOME/tools/nextest:$PATH
(CARGO_TARGET_DIR=~/code/targets/$PROJ-clippy nice -n 19 cargo clippy --workspace --all-targets --no-deps --message-format=short > /tmp/$PROJ-clippy.log 2>&1; grep -E '^(warning|error)' /tmp/$PROJ-clippy.log | sort | uniq -c | tail -15) &
( # The Julia grading tests print 'SKIPPED' and still PASS when Julia is not configured, so configure it
  # (QUICK=1 leaves it off) and always report how many tests skipped themselves.
  TD=~/code/targets/$PROJ-test
  EXCL=""; [ "$NOGRADE" = 1 ] && EXCL="-E not(test(julia_lessons_pass)|test(julia_bosses_pass))"  # NOGRADE=1 skips the two ~40 min grading tests
  if [ -z "$QUICK" ]; then
    export BIONET_JULIA=$HOME/.juliaup/bin/julia BIONET_ENGINE_DIR=$HOME/code/$PROJ/engine-julia
    export BIONET_CODEGEN_JULIA=$TD/debug/bionet-codegen-julia
  fi
  CARGO_TARGET_DIR=$TD nice -n 19 cargo build -q -p bionet-codegen-julia > /dev/null 2>&1
  CARGO_TARGET_DIR=$TD nice -n 19 cargo nextest run --workspace --no-fail-fast --no-capture $EXCL > /tmp/$PROJ-nextest.log 2>&1
  grep -E 'Summary|^ +(FAIL|SIGABRT|TIMEOUT)' /tmp/$PROJ-nextest.log | sort -u | tail -30
  echo "self-skipped tests (SKIPPED lines): $(grep -c ' SKIPPED' /tmp/$PROJ-nextest.log)"
  grep ' SKIPPED' /tmp/$PROJ-nextest.log | sort -u | head -5
) &
if [ -f engine-julia/Project.toml ]; then
  (nice -n 19 $HOME/.juliaup/bin/julia -t 4 --project=engine-julia engine-julia/test/runtests.jl > /tmp/$PROJ-julia.log 2>&1; grep -E 'Test Summary|BioNetEngine +\||Test Failed|Some tests did not pass' /tmp/$PROJ-julia.log | tail -5) &
fi
wait
REMOTE
