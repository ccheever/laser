#!/bin/bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 RUST_TEST_THREADS=2
export TMPDIR="$CARGO_TARGET_DIR/replay-work"
mkdir -p "$TMPDIR"
export S="$(mktemp -d "$TMPDIR/replay.XXXXXX")"
export R="${RUST_TREE:-${LANE_ROOT:?Provide RUST_TREE}/rust}/game/replay"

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
