#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export AT_WORK="$CARGO_TARGET_DIR/appearance"
export TMPDIR="$AT_WORK/tmp" CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
