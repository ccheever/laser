#!/bin/bash
set -eu
source "${LANE_ROOT:?source lane-env.sh first}/lane-env.sh"
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
export PATH="$TMPDIR/bin:/opt/homebrew/opt/llvm@22/bin:$PATH"
mkdir -p "$TMPDIR/bin"
if ! test -e "$TMPDIR/bin/ar"; then ln -s "$(command -v llvm-ar)" "$TMPDIR/bin/ar"; fi
if test -d "$TMPDIR/home/registry"; then export CARGO_HOME="$TMPDIR/home"; fi
export CARGO_NET_OFFLINE=true
# Use the two cached, pinned executables. No package resolution or installation.
cache="$HOME/.bun/install/cache"
if [[ -z "${EXACT_TS_TOOLS_DIR:-}" && -x "$cache/@typescript/typescript-darwin-arm64@7.0.2@@@1/lib/tsc" ]]; then
  export EXACT_TS_TOOLS_DIR="$TMPDIR/ts-tools"
  mkdir -p "$EXACT_TS_TOOLS_DIR/bin" "$EXACT_TS_TOOLS_DIR/lib"
  ln -sfn "$cache/@esbuild/darwin-arm64@0.28.2@@@1/bin/esbuild" "$EXACT_TS_TOOLS_DIR/bin/esbuild"
  ln -sfn "$cache/@typescript/typescript-darwin-arm64@7.0.2@@@1/lib/tsc" "$EXACT_TS_TOOLS_DIR/lib/tsc"
fi
exec python3 "$LANE_ROOT/laser/examples/exact3/explore/oracle/run.py" "$@"
