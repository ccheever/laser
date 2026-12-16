#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/webdata" CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false
export RUST_TEST_THREADS=2 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
if [[ "${1:-}" == bench ]]; then export TMPDIR="$TMPDIR/bench"; fi
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export PATH="$PATH:$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n "s/^host: //p")/bin/gcc-ld"
native_cc=$(command -v clang)
version=$(clang -dumpversion | cut -d. -f1)
if ! command -v "wasm-ld-$version" >/dev/null; then
    mkdir -p "$TMPDIR/linker"
    ln -sf "$(command -v wasm-ld)" "$TMPDIR/linker/wasm-ld-$version"
    export PATH="$TMPDIR/linker:$PATH"
fi
if [[ "$(uname -s)" == Darwin ]]; then
    WEB_NATIVE_CC=$native_cc
    WEB_NATIVE_LD=$(xcrun --find ld)
    export WEB_NATIVE_CC WEB_NATIVE_LD
    mkdir -p "$TMPDIR/linker"
    ln -sf "$PWD/oracle/clang-driver" "$TMPDIR/linker/clang"
    export PATH="$TMPDIR/linker:$PATH"
fi
if [[ "${1:-}" == mutations ]]; then exec python3 -B oracle/audit.py --standalone "${@:2}"; fi
if [[ "${1:-}" == collect ]]; then exec python3 -B oracle/results.py; fi
exec python3 -B oracle/check.py "$@"
