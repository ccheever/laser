#!/usr/bin/env bash
set -eu
if [ -n "${PC_ENV:-}" ]; then . "$PC_ENV"; fi
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    CARGO_TARGET_DIR="$(python3 -c 'import tempfile;print(tempfile.mkdtemp(prefix="physics-core-"))')"
fi
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export S="${PC_SCRATCH:-$CARGO_TARGET_DIR/physics-core-check}"
mkdir -p "$S"
export S="$(cd "$S" && pwd -P)"
export TMPDIR="$S"
if [ "${1:-}" != k-only ]; then
    : "${RUST_TREE:="${EXACT3_BASE:?set RUST_TREE or EXACT3_BASE}"}"
    export RUST_TREE="$(cd "$RUST_TREE" && pwd -P)"
fi
python3 oracle/base.py
exec python3 oracle/stage.py "$@"
