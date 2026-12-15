#!/bin/zsh
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "${0:A:h}"
export TMPDIR="${CARGO_TARGET_DIR}/forma-tmp" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
if [[ "${1:-}" == audit ]]; then exec python3 oracle/audit.py; fi
exec python3 oracle/snapshot.py "$@"
