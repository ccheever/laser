#!/usr/bin/env bash
set -eu
source "${LANE_ROOT:-/home/ccheever/k-port/lanes/js-intl}/lane-env.sh"
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch"
major=$(clang -dumpversion | cut -d. -f1)
if ! command -v "wasm-ld-$major" >/dev/null; then
    mkdir -p "$TMPDIR/bin"
    ln -sf "$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/rust-lld" "$TMPDIR/bin/wasm-ld-$major"
    export PATH="$TMPDIR/bin:$PATH"
fi
exec python3 -B oracle/run.py "$@"
