#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
cd "$(dirname "$0")"
if [ -z "${RUST_TREE:-}" ] && [ -n "${LANE_ROOT:-}" ]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
export CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export TMPDIR="${CARGO_TARGET_DIR:?}/webwindows"
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
if ! command -v wasm-ld > /dev/null; then
    export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
    major=$(clang -dumpversion | cut -d. -f1)
    ln -sf "$(dirname "$(command -v wasm-ld)")/../rust-lld" "$TMPDIR/wasm-ld-$major"
    export PATH="$TMPDIR:$PATH"
fi
python3 -B oracle/check.py "$@"
