#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then
  target=${CARGO_TARGET_DIR:-}
  cache=${LASER_CACHE_DIR:-}
  source "$LANE_ROOT/lane-env.sh"
  export CARGO_TARGET_DIR="${target:-$CARGO_TARGET_DIR}" LASER_CACHE_DIR="${cache:-$LASER_CACHE_DIR}"
fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
mkdir -p "$CARGO_TARGET_DIR/lower_components/bin"
if [[ $(uname -s) == Linux ]]; then
  host=$(rustc -vV | sed -n 's/^host: //p')
  version=$(clang -dumpversion)
  export PATH="$PATH:$(rustc --print sysroot)/lib/rustlib/$host/bin/gcc-ld"
  if ! command -v "wasm-ld-${version%%.*}" >/dev/null; then
    ln -sf "$(command -v wasm-ld)" "$CARGO_TARGET_DIR/lower_components/bin/wasm-ld-${version%%.*}"
    export PATH="$CARGO_TARGET_DIR/lower_components/bin:$PATH"
  fi
fi
exec python3 -B oracle/check.py "$@"
