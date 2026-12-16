#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export TMPDIR="${CARGO_TARGET_DIR:?}/apple-fields"
mkdir -p "$TMPDIR"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true
export CARGO_PROFILE_RELEASE_LTO=false
exec python3 -B oracle/check.py "$@"
