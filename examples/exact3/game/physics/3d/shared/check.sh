#!/usr/bin/env bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")/.."
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export P3_BUILD="${P3_BUILD:-${CARGO_TARGET_DIR:?}/physics3d}/shared"
mkdir -p "$P3_BUILD"
export TMPDIR="$P3_BUILD"
if [[ "${1:-}" == sweep ]]; then
    exec python3 -B oracle/shared_pass.py "${2:?provide a shared module name}"
fi
exec python3 -B oracle/shared.py "$@"
