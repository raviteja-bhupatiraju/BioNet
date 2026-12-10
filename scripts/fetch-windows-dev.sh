#!/usr/bin/env bash
# Quick (non-shipping) Windows cross-build on dn1 -> dist/dn1/windows-release/. Run scripts/run.ps1 on the host after.
source "$(dirname "$0")/env.sh"
cd "$ROOT" && dn1-build release
ls -la dist/dn1/windows-release/
