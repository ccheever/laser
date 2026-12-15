#!/bin/bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/sh"
mkdir -p "$TMPDIR/abi"
export PYTHONDONTWRITEBYTECODE=1
if command -v xcrun >/dev/null; then
    mkdir -p "$TMPDIR/link"
    ln -sf "$(xcrun -f ld)" "$TMPDIR/link/ld64.lld"
    export PATH="$TMPDIR/link:$PATH"
fi
cd "$(dirname "$0")"
exec python3 oracle/check.py "$@"
