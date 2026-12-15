source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
set -euo pipefail
s="$LANE_ROOT/scratch"
export TMPDIR="$s/tmp"
mkdir -p "$TMPDIR" "$s/bin"
ln -sf "$(command -v llvm-ar)" "$s/bin/ar"
export PATH="$s/bin:$PATH" SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk
deps="$CARGO_TARGET_DIR/release/deps"
std="$LANE_ROOT/laser/std"
if [[ -d "$s/cargo-home" ]]; then export CARGO_HOME="$s/cargo-home"; fi
