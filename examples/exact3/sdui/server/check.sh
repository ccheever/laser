#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
: "${EXACT3_PIN:?set the Exact3 revision}" "${K_PIN:?set the Laser revision}"
: "${LASER:?set the K compiler}" "${LASER_LEAN_CHECK:?set the Lean checker}"
: "${CARGO_TARGET_DIR:?set the Cargo output directory}" "${LASER_CACHE_DIR:?set the Laser cache}"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_TEST_OVERFLOW_CHECKS="${CARGO_PROFILE_TEST_OVERFLOW_CHECKS:-true}"
export SS_INTEGRATION_TARGET="$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$CARGO_TARGET_DIR/sdui-server"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE}}"
export TMPDIR="$CARGO_TARGET_DIR/sdui-server-work"
mkdir -p "$TMPDIR/bin"
export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
linker=$(command -v wasm-ld)
if test -x "$(dirname "$linker")/../rust-lld"; then linker="$(dirname "$linker")/../rust-lld"; fi
ln -sf "$linker" "$TMPDIR/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$TMPDIR/bin:$PATH"
if test "${1:-}" = seeds; then shift; exec python3 -B oracle/seeds.py "$@"; fi
if test "${1:-}" = all; then python3 -B oracle/seeds.py; fi
exec python3 -B oracle/check.py "$@"
