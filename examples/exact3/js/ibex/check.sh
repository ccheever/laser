#!/bin/zsh
set -eu
source /Users/ccheever/k-port/lanes/js-ibex/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/js/ibex"
export CARGO_NET_OFFLINE=true TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
export JAVA_HOME=/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home
mkdir -p "$TMPDIR/bin"
ln -sf /opt/homebrew/opt/llvm@22/bin/llvm-ar "$TMPDIR/bin/ar"
export PATH="$TMPDIR/bin:/opt/homebrew/opt/llvm@22/bin:$PATH"
exec python3 oracle/run.py "$@"
