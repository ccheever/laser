#!/usr/bin/env bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export PYTHONDONTWRITEBYTECODE=1
export P3_BUILD="${P3_BUILD:-${CARGO_TARGET_DIR:?}/physics3d}"
if [[ "${1:-}" == audit ]]; then P3_BUILD="${P3_BUILD}_audit"; fi
mkdir -p "$P3_BUILD"
export TMPDIR="$P3_BUILD"
exec python3 oracle/check.py "$@"
