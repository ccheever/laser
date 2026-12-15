source /Users/ccheever/k-port/lanes/js-admit/lane-env.sh
set -eu
export TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/laser/examples/exact3/js/admit"
python3 oracle/cases.py
cp oracle/harvest.rs "$TMPDIR/"
cp "$LANE_ROOT/rust/js/admit/tests/matrix.rs" "$TMPDIR/"
cd "$TMPDIR"
"$(cd "$LANE_ROOT/rust" && rustup which rustc)" --test --edition=2021 harvest.rs --extern stock="$CARGO_TARGET_DIR/debug/libexact_js_admit.rlib" -o harvest
: > vectors.bin
./harvest --test-threads=1
