#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then
    requested=${CARGO_TARGET_DIR:-}
    source "$LANE_ROOT/lane-env.sh"
    export CARGO_TARGET_DIR=${requested:-$CARGO_TARGET_DIR}
    export RUST_TREE=${RUST_TREE:-$LANE_ROOT/rust}
fi
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/ses_origin"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ ${1:-} == mutant ]]; then exec python3 oracle/mutations.py mutant; fi
exec python3 oracle/run.py "$@"
