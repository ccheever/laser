source /Users/ccheever/k-port/lanes/model/lane-env.sh
set -eu
cd "$LANE_ROOT/laser/examples/exact3/model"
export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk
export S="$LANE_ROOT/scratch" R="$LANE_ROOT/rust/model"
export TMPDIR="$S"
