#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$CARGO_TARGET_DIR/ibx-check"
mkdir -p "$TMPDIR/bin" "$LASER_CACHE_DIR"
if command -v llvm-ar >/dev/null 2>&1; then
    ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
    export PATH="$TMPDIR/bin:$PATH"
fi
exec python3 oracle/run.py "$@"
