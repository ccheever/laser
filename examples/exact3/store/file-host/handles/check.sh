#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ "$#" != 0 ]]; then exec ./check.sh group handles "$@"; fi
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" && -z "${RUST_TREE:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="$LANE_ROOT/rust"
    if [[ -d "$LANE_ROOT/scratch/cargo/registry" ]]; then
        export CARGO_HOME="$LANE_ROOT/scratch/cargo"
    fi
fi
export TMPDIR="$CARGO_TARGET_DIR/file_host_tmp"
./check.sh group handles
python3 -B handles/extended.py
exec python3 -B checks/descriptor_limits.py
