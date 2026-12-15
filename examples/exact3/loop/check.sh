#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z ${CARGO_TARGET_DIR:-} || -z ${LASER_CACHE_DIR:-} ]]; then
    scratch=$(mktemp -d)
    trap 'rm -rf -- "$scratch"' EXIT
    export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$scratch/target}"
    export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$scratch/laser-cache}"
fi
export CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/loop/tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ ${1:-} != fault ]]; then
    export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
    : "${RUST_TREE:?Set RUST_TREE to the pinned Rust checkout}"
    pinned=$(awk -F'"' '/^channel/{print $2}' "$RUST_TREE/rust-toolchain.toml")
    [[ $(rustc --version) == "rustc $pinned "* ]] || { echo "Expected rustc $pinned" >&2; exit 1; }
fi
python3 -B oracle/check.py "$@"
