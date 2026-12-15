#!/bin/bash
set -euo pipefail
source "${LANE_ROOT:-$(cd "$(dirname "$0")/../../../../.." && pwd)}/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/game/replay"
export PYTHONDONTWRITEBYTECODE=1 TMPDIR="$LANE_ROOT/scratch" RUST_TEST_THREADS=2
export S="$(mktemp -d "$TMPDIR/replay.XXXXXX")"
export R="$LANE_ROOT/rust/game/replay"
echo "$S"
if ! command -v wasm-ld >/dev/null; then
    linker="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n "s/^host: //p")/bin/rust-lld"
    ln -s "$linker" "$S/wasm-ld"
    ln -s "$linker" "$S/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
    export PATH="$S:$PATH"
fi
exec python3 oracle/check.py "$@"
