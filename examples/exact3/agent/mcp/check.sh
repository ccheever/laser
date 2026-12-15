#!/usr/bin/env bash
set -eu
if [[ -n "${LANE_ROOT:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/mcp_thin"
mkdir -p "$TMPDIR"
if ! command -v wasm-ld >/dev/null; then
    export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n "s/^host: //p")/bin/gcc-ld:$PATH"
fi
major=$(clang -dumpversion | cut -d. -f1)
if ! command -v "wasm-ld-$major" >/dev/null; then
    ln -sf "$(command -v wasm-ld)" "$TMPDIR/wasm-ld-$major"
    export PATH="$TMPDIR:$PATH"
fi
exec python3 oracle/run.py "$@"
