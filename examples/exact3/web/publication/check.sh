#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}" "${K_PIN:?}" "${EXACT3_PIN:?}"
mode="${1:-check}"
case "$mode" in
  k|mutation) ;;
  check|rung2|bench|capture|slice) : "${RUST_TREE:?Set RUST_TREE to the pinned Rust checkout}" ;;
  *) echo "unknown check mode $mode" >&2; exit 2 ;;
esac
export CARGO_PROFILE_RELEASE_LTO=false CARGO_NET_OFFLINE=true
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$CARGO_TARGET_DIR/publication" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export TMPDIR="$CARGO_TARGET_DIR/publication"
if [[ -n "${RUST_TREE:-}" && -d "$RUST_TREE" ]]; then
    export RUST_TREE="$(cd "$RUST_TREE" && pwd -P)"
fi
echo "Writing run artifacts to $TMPDIR"
python3 -B oracle/check.py "$mode"
if [[ "$mode" == k ]]; then
  node oracle/wasm.mjs "$TMPDIR/publication.wasm" policy
elif [[ "$mode" == bench ]]; then
  python3 -B oracle/footprint.py
fi
if [[ "$mode" == check ]]; then
  python3 -B oracle/mutation_inputs.py
fi
