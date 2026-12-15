source /Users/ccheever/k-port/lanes/js-admit/lane-env.sh
set -eu
export TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/laser/examples/exact3/js/admit"
python3 oracle/cases.py
cp oracle/check.rs "$TMPDIR/"
cd "$TMPDIR"
clang -std=c11 -ffp-contract=off -O3 -c full/admit.c -o full.o
"$(cd "$LANE_ROOT/rust" && rustup which rustc)" -C panic=abort -C lto=thin -O --edition 2021 check.rs --extern exact_js_admit="$CARGO_TARGET_DIR/release/libexact_js_admit.rlib" -C link-arg=full.o
./check
