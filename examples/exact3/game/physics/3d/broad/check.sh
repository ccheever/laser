#!/usr/bin/env bash
set -euo pipefail
export CARGO_PROFILE_RELEASE_LTO=false
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")/.."
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
name=broad
export P3_BUILD="${P3_BUILD:-${CARGO_TARGET_DIR:?}/$name}"
export TMPDIR="$P3_BUILD"
mkdir -p "$P3_BUILD"
if [[ "${1:-}" == sweep ]]; then
    exec python3 -B oracle/mutation_pass.py "${2:?provide a Broad module name}"
fi
if [[ "${1:-}" == integrated ]]; then
    python3 -B oracle/group.py "$name"
    python3 -B oracle/projected.py "$name"
    exit 0
fi
exec python3 -B oracle/group.py "$name" "$@"
