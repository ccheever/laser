#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z ${CARGO_TARGET_DIR:-} || -z ${LASER_CACHE_DIR:-} ]]; then
    scratch="$(mktemp -d "${TMPDIR:-/tmp}/contract-types.XXXXXXXX")"
    export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$scratch/target}"
    export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$scratch/laser-cache}"
fi
if [[ ${1:-} != build && ${1:-} != build-inputs && ${1:-} != imports && ${1:-} != audit && -z ${RUST_TREE:-} ]]; then
    export RUST_TREE="${EXACT3_BASE:?set RUST_TREE to the Exact3 checkout}"
fi
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/contract-types-proof" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
if [[ ${1:-} == audit ]]; then exec python3 -u oracle/audit.py; fi
if [[ $# == 0 ]]; then
    # Run in fresh processes so Cargo flags from an overlay cannot leak.
    python3 -u oracle/input_audit.py --verify
    for mode in inputs expansion providers; do
        python3 -u oracle/run.py "$mode"
    done
fi
exec python3 -u oracle/run.py "$@"
