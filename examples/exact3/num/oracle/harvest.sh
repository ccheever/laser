source /Users/ccheever/k-port/lanes/num/lane-env.sh
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/num"
d="$LANE_ROOT/scratch"
export TMPDIR="$d"
python3 oracle/fixtures.py
cp oracle/harvest.rs "$d/"
cd "$LANE_ROOT/rust"
rustc --edition 2021 -Clto=thin -Ccodegen-units=1 -Cpanic=abort -O "$d/harvest.rs" \
    --extern exact_num="$CARGO_TARGET_DIR/release/libexact_num.rlib" -o "$d/harvest"
cd "$d"
"$d/harvest"
