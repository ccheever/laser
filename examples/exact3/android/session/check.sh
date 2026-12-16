#!/usr/bin/env bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
# A checkout needs no lane variables beyond the shared tool environment.
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR="$(python3 -c 'import tempfile; print(tempfile.mkdtemp(prefix="android-session-"))')"
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
if [[ ${1:-all} != k && ${1:-all} != replay ]]; then
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE or EXACT3_BASE}}"
fi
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
printf 'Scratch directory %s\n' "$TMPDIR"
exec python3 -B oracle/check.py "$@"
