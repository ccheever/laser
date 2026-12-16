#!/bin/zsh
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "${0:A:h}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d)}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="${CARGO_TARGET_DIR}/forma-tmp" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
python3 ../base/refresh.py vendor/base
python3 ../base/refresh.py exchange/vendor/base
python3 ../base/refresh.py shared/vendor/base
if [[ "${1:-}" == audit ]]; then exec python3 oracle/audit.py; fi
exec python3 oracle/snapshot.py "$@"
