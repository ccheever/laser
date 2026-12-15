#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
export TMPDIR="${CARGO_TARGET_DIR:?}/plan-code-scratch" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
export TMPDIR=$(cd "$TMPDIR" && pwd)
export CARGO_TARGET_DIR=$(dirname "$TMPDIR")
if [[ ${1:-} != build ]]; then
    : "${RUST_TREE:?}"
    RUST_TREE=$(cd "$RUST_TREE" && pwd)
    export RUST_TREE
    export PLAN_RUSTC="${RUSTC:-$(command -v rustc)}"
fi
exec python3 "$here/oracle/check.py" "$@"
