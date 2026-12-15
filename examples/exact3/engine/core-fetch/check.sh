#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    CARGO_TARGET_DIR=$(mktemp -d)
    export CARGO_TARGET_DIR
fi
mkdir -p "$CARGO_TARGET_DIR/fetch"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export PYTHONDONTWRITEBYTECODE=1 PYTHONOPTIMIZE=0
# The workspace release profile uses thin LTO; rustc cannot link those rlibs.
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/fetch"
if [ "${1:-}" != k-only ]; then
    export RUST_TREE="${RUST_TREE:-$EXACT3_BASE}"
fi
exec python3 -u oracle/run.py "$@"
