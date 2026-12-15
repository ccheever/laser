#!/usr/bin/env bash
set -eu
if [[ "${1:-}" != build && "${1:-}" != mutate ]]; then
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE}}"
    export RUST_TREE="$(cd "$RUST_TREE" && pwd -P)"
fi
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d)"
fi
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
unset PYTHONOPTIMIZE
cd "$(dirname "$0")"
source oracle/sdk.sh
python3 -B oracle/run.py "$@"
if [[ "$#" == 0 ]]; then python3 -B oracle/boundary.py; fi
echo "Clipboard results under $CARGO_TARGET_DIR/clipboard_audit"
