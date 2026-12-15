#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 RUST_TEST_THREADS=2
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d)"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?Provide RUST_TREE}}"
export TMPDIR="$CARGO_TARGET_DIR/replay-work"
mkdir -p "$TMPDIR"
export S="$(mktemp -d "$TMPDIR/replay.XXXXXX")"
export R="$RUST_TREE/game/replay"

echo "$S"
if ! command -v wasm-ld >/dev/null; then
    linker="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n "s/^host: //p")/bin/rust-lld"
    ln -s "$linker" "$S/wasm-ld"
    ln -s "$linker" "$S/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
    export PATH="$S:$PATH"
fi
python3 oracle/check.py "$@"
if [[ $# == 0 ]]; then
    python3 oracle/contacts.py
    python3 oracle/cases.py >"$S/cases.tsv"
fi
