#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/loop/unit-check/tmp"
mkdir -p "$TMPDIR"
if [[ ${1:-} == price-fault ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk budget.lsrk > "$probe/price.lsrk"
    "$LASER" build "$probe/price.lsrk" --dev --lean --target=wasm32 -o "$probe/price.wasm"
    node oracle/budget.js "$probe/price.wasm" oracle/events.jsonl
    exit
fi
if [[ ${1:-} == fault ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk game_scope.lsrk table_checks.lsrk > "$probe/units.lsrk"
    "$LASER" build "$probe/units.lsrk" --dev --lean --target=wasm32 -o "$probe/units.wasm"
    node oracle/wasm.js "$probe/units.wasm" oracle/vectors.jsonl
    exit
fi
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
: "${RUST_TREE:?}"
python3 -B oracle/check.py "$@"
