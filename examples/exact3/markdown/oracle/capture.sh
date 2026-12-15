set -eu
source /Users/ccheever/k-port/lanes/markdown/lane-env.sh
export D="$LANE_ROOT/scratch" R="$LANE_ROOT/rust" TMPDIR="$LANE_ROOT/scratch"
export CARGO_MANIFEST_DIR="$R/markdown" LOG="$D/fixtures"
python3 oracle/capture.py
rustc --edition 2021 --test -O "$D/cases/markdown.rs" --extern exact_markdown="$(ls "$CARGO_TARGET_DIR"/release/deps/libexact_markdown*.rlib | head -1)" -o "$D/capture"
: > "$LOG"
"$D/capture" --include-ignored --test-threads=1
