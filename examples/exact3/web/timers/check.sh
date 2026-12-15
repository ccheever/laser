#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d)}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/webtimers"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if ! command -v wasm-ld >/dev/null; then
    export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
fi
major=$(clang -dumpversion | cut -d. -f1)
if ! command -v "wasm-ld-$major" >/dev/null; then
    ln -sf "$(command -v wasm-ld)" "$TMPDIR/wasm-ld-$major"
    export PATH="$TMPDIR:$PATH"
fi
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 RUST_TEST_THREADS=2
python3 -B oracle/check.py "$@"
