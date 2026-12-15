#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")"
if [[ -n ${LANE_ROOT:-} ]]; then export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"; fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-.}}" CARGO_NET_OFFLINE=true
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then export CARGO_TARGET_DIR=$(mktemp -d "${TMPDIR:-/tmp}/jobs.XXXXXXXX"); fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$CARGO_TARGET_DIR/layout-jobs"
mkdir -p "$TMPDIR"
if [[ -n ${KMUTATE_ROOT:-} ]]; then export TMPDIR=$(mktemp -d "$TMPDIR/seed.XXXXXXXX"); fi
exec python3 -Bu oracle/check.py "$@"
