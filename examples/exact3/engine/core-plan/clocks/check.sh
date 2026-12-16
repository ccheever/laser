#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
python3 -B oracle/vendor.py
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d)}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$CARGO_TARGET_DIR/clocks"
mkdir -p "$TMPDIR"
if [[ "${1:-}" == mutations ]]; then shift; exec ./oracle/mutate.sh "$@"; fi
exec python3 -B oracle/check.py "$@"
