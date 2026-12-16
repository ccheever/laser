#!/usr/bin/env bash
set -euo pipefail
export CARGO_PROFILE_RELEASE_LTO=false
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")/.."
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export P3_BUILD="${P3_BUILD:-${CARGO_TARGET_DIR:?}/mesh}"
export TMPDIR="$P3_BUILD"
mkdir -p "$P3_BUILD"
python3 -B mesh/oracle/check_mesh.py "$@"
if [[ $# == 0 || "$1" == integrated ]]; then
    python3 -B mesh/oracle/guard.py
fi
