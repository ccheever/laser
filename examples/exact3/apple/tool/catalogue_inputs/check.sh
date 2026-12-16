#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
source oracle/wasm-env.sh
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR="$(python3 -c 'import tempfile; print(tempfile.mkdtemp(prefix="catalogue-check-"))')"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
if [[ ${1:-} != build && ${1:-} != replay ]]; then
    export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
    : "${RUST_TREE:?set RUST_TREE to the pinned Rust checkout}"
fi
export W="$CARGO_TARGET_DIR/at_catalogue_inputs"
mkdir -p "$W"
export TMPDIR="$W" CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_RELEASE_LTO=false
if [[ -z ${AT_SDKROOT:-} ]] && command -v xcrun >/dev/null; then
    export AT_SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
fi
exec python3 -B oracle/results.py "$@"
