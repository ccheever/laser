set -euo pipefail
source "$LANE_ROOT/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/layout/shapes"
d="$LANE_ROOT/scratch"
export TMPDIR="$d" PYTHONDONTWRITEBYTECODE=1
cat unit.lsrk geometry.lsrk model.lsrk edge.lsrk mask.lsrk spans.lsrk lib.lsrk exclusions.lsrk > "$d/shapes.lsrk"
"$LASER" test "$d/shapes.lsrk" --target=native64 --json
"$LASER" build "$d/shapes.lsrk" --target=native64 --release --lean --emit-abi "$d/abi" --json
clang -O3 -ffp-contract=off -std=c11 -c "$d/abi/shapes.c" -o "$d/abi/shapes.o"
r="$CARGO_TARGET_DIR/release"
rustc --edition 2021 -O -C lto=thin -C panic=abort -C codegen-units=1 -L "dependency=$r/deps" \
    --extern exact_layout_shapes="$r/libexact_layout_shapes.rlib" \
    --extern exact_layout_unit="$r/libexact_layout_unit.rlib" \
    -C link-arg="$d/abi/shapes.o" oracle/compare.rs -o "$d/compare"
"$d/compare"
