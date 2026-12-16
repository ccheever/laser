#!/usr/bin/env bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
for key in RUST_TREE CARGO_TARGET_DIR LASER_CACHE_DIR LASER LASER_LEAN_CHECK; do
    if [[ -n ${!key:-} && ${!key} != /* && ( ${!key} == */* || $key == *_DIR || $key == RUST_TREE ) ]]; then
        export "$key=$PWD/${!key}"
    fi
done
cd "$(dirname "$0")"
export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
export TMPDIR="${CARGO_TARGET_DIR:?}/android-session-check"
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
if command -v wasm-ld >/dev/null; then
    ln -sf "$(command -v wasm-ld)" "$TMPDIR/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
    export PATH="$TMPDIR:$PATH"
fi
exec python3 oracle/check.py "$@"
