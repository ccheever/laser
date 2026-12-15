#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export CARGO_PROFILE_RELEASE_LTO=false CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/publication"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 -B oracle/check.py "${1:-check}"
if [[ "${1:-check}" == check || "${1:-check}" == k ]]; then
  node oracle/wasm.mjs "$TMPDIR/publication.wasm" policy
fi
if [[ "${1:-check}" == check ]]; then
  python3 -B oracle/scale.py
  python3 -B oracle/joined.py
elif [[ "$1" == bench ]]; then
  python3 -B oracle/footprint.py
fi
