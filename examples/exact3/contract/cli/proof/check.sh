#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/proof"
mkdir -p "$TMPDIR"
if [[ $(uname -s) == Darwin ]]; then
    export PROOF_CLANG="$(command -v clang)"
    mkdir -p "$TMPDIR/native"
    cp oracle/native_link.py "$TMPDIR/native/clang"
    export PATH="$TMPDIR/native:$PATH"
fi
exec python3 -Bu oracle/check.py "$@"
