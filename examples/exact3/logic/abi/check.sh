#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export TMPDIR="${CARGO_TARGET_DIR:?}/logic-abi" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
exec python3 oracle/check.py "$@"
