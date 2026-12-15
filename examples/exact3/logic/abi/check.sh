#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?provide RUST_TREE}/rust}"
export TMPDIR="${CARGO_TARGET_DIR:?}/logic-abi" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
exec python3 oracle/check.py "$@"
