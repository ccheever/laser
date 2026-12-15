#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ ${1:-} != build && ${1:-} != sweep ]]; then : "${RUST_TREE:?}"; fi
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/wb-scratch" CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ ${1:-} == sweep ]]; then shift; exec oracle/sweep.sh "$@"; fi
if ! command -v wasm-ld >/dev/null; then
  export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
fi
major=$(clang -dumpversion | cut -d. -f1)
if ! command -v "wasm-ld-$major" >/dev/null && command -v wasm-ld >/dev/null; then
  ln -sf "$(command -v wasm-ld)" "$TMPDIR/wasm-ld-$major"
  export PATH="$TMPDIR:$PATH"
fi
exec python3 oracle/check.py "$@"
