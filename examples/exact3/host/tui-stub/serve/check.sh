#!/usr/bin/env bash
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
set -euo pipefail
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/tui/owners/${PWD##*/}"
mkdir -p "$TMPDIR"
if [[ "${1:-}" == controllers ]]; then
    shift
    cd ..
    exec python3 -E -B oracle/serve_units.py "$@"
fi
exec python3 -E -B ../oracle/owner.py "$@"
