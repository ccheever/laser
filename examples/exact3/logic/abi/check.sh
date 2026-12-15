#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
export TMPDIR="${CARGO_TARGET_DIR:?}/logic-abi"
mkdir -p "$TMPDIR"
exec python3 oracle/check.py "$@"
