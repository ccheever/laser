#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
export TMPDIR="${CARGO_TARGET_DIR:?}/seam-check${SEAM_CHECK_SUFFIX:-}" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
# Xcode's SDK has architectures unknown to ld64.lld 21.
export CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld
python3 -u oracle/run.py "$@"
if [[ $# -eq 0 ]]; then
    python3 oracle/dependents.py
fi
