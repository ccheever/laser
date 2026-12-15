#!/bin/bash
# Tools, reference and output directories come from the invoking environment.
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/sdui-wire"
mkdir -p "$TMPDIR"
if [[ "${1:-}" == k-only ]]; then
    cd "$(dirname "$0")"
    exec python3 oracle/konly.py
fi
: "${RUST_TREE:?point RUST_TREE to the Exact3 reference checkout}"
export RUSTFLAGS="-Lnative=$TMPDIR/abi"
cd "$(dirname "$0")"
python3 oracle/check.py "$@"
