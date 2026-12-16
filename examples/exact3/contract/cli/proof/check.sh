#!/usr/bin/env bash
set -eu
: "${RUST_TREE:?set RUST_TREE to the pinned Exact3 checkout}"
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
