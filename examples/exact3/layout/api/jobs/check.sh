#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
case "${1:-check}" in
    check|harvest|bench)
        export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
        : "${RUST_TREE:?provide RUST_TREE for the Rust oracle}"
        ;;
    build|test|fast|fingerprint|linked) ;;
    *) echo "usage: ./check.sh [check|build|test|fast|fingerprint|linked|harvest|bench]" >&2; exit 2 ;;
esac
: "${LASER:?provide the K compiler}"
export CARGO_NET_OFFLINE=true PYTHONNOUSERSITE=1
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR=$(python3 -B -c 'import tempfile; print(tempfile.mkdtemp(prefix="layout-jobs-"))')
    export CARGO_TARGET_DIR
    echo "Build directory is $CARGO_TARGET_DIR"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$CARGO_TARGET_DIR/layout-jobs"
mkdir -p "$TMPDIR"
if [[ -n ${KMUTATE_ROOT:-} ]]; then
    TMPDIR=$(mktemp -d "$TMPDIR/seed.XXXXXXXX")
fi
if [[ -z ${LA_WASM_CLANG:-} ]]; then
    export LA_WASM_CLANG="${LASER_WASM_CC:-clang}"
    export LASER_WASM_CC="$PWD/oracle/wasm-cc.sh"
fi
exec python3 -Bu oracle/check.py "$@"
