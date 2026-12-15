#!/usr/bin/env bash
set -eo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$CARGO_TARGET_DIR/core-data-oracle/tmp"
mkdir -p "$TMPDIR/bin"
if command -v wasm-ld >/dev/null; then
    ln -sf "$(command -v wasm-ld)" "$TMPDIR/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
fi
export PATH="$TMPDIR/bin:$PATH"
exec python3 oracle/run.py "$@"
