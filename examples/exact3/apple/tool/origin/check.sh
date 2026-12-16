#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export ORIGIN_TARGET="$CARGO_TARGET_DIR"
source ../oracle/environment.sh
export ORIGIN_WORK="$AT_WORK/origin"
mkdir -p "$ORIGIN_WORK"
export CARGO_TARGET_DIR="$ORIGIN_TARGET" TMPDIR="$ORIGIN_WORK"
exec python3 -B oracle/check.py "$@"
