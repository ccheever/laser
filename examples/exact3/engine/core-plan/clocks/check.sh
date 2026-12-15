#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/clocks"
mkdir -p "$TMPDIR"
if [[ "${1:-}" == mutations ]]; then exec ./oracle/mutate.sh; fi
exec python3 -B oracle/check.py "$@"
