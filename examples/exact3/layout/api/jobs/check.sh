#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}" CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/layout-jobs"
mkdir -p "$TMPDIR"
if [[ -n ${KMUTATE_ROOT:-} ]]; then export TMPDIR=$(mktemp -d "$TMPDIR/seed.XXXXXXXX"); fi
exec python3 -Bu oracle/check.py "$@"
