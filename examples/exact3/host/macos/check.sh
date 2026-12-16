#!/usr/bin/env bash
set -euo pipefail
export CARGO_PROFILE_RELEASE_LTO=false
case "${1:-}" in
    build|replay|wasm|sweeps|shared) export RUST_TREE="" ;;
    *)
        export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE to the Exact3 checkout}}"
        ;;
esac
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}/exact-mac-check}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/k-cache}"
export TMPDIR="$CARGO_TARGET_DIR/mac-check"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
cd "$(dirname "$0")"
source oracle/sdk.sh
if [[ "${1:-}" == shared ]]; then exec python3 -B oracle/shared_check.py; fi
if [[ "${1:-}" == sweeps ]]; then exec ./oracle/all_sweeps.sh; fi
exec python3 -B oracle/check.py "$@"
