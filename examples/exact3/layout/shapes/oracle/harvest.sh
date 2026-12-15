source "$LANE_ROOT/lane-env.sh"
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/layout/shapes"
export TMPDIR="$LANE_ROOT/scratch"
r="$CARGO_TARGET_DIR/release"
rustc --edition 2021 -O -C lto=thin -C panic=abort -C codegen-units=1 -L "dependency=$r/deps" \
    --extern exact_layout_shapes="$r/libexact_layout_shapes.rlib" \
    --extern exact_layout_unit="$r/libexact_layout_unit.rlib" \
    --cfg harvest oracle/compare.rs -o "$TMPDIR/harvest"
SHAPE_CASES="$TMPDIR/cases.jsonl" "$TMPDIR/harvest"
head -32 "$TMPDIR/cases.jsonl" | cmp - oracle/fixtures.jsonl
