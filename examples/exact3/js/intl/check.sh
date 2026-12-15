#!/usr/bin/env bash
set -eu
if [[ ${1:-} != k && -z ${RUST_TREE:-} ]]; then
    export RUST_TREE="${LANE_ROOT:?set RUST_TREE}/rust"
fi
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/intl-check/tmp"
mkdir -p "$TMPDIR"
major=$(clang -dumpversion | cut -d. -f1)
if ! command -v "wasm-ld-$major" >/dev/null; then
    mkdir -p "$TMPDIR/bin"
    ln -sf "$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/rust-lld" "$TMPDIR/bin/wasm-ld-$major"
    export PATH="$TMPDIR/bin:$PATH"
fi
exec python3 -B oracle/run.py "$@"
