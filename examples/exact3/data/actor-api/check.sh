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
exec python3 "$LANE_ROOT/laser/examples/exact3/explore/oracle/run.py" "$@"
