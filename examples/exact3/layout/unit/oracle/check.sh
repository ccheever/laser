source /Users/ccheever/k-port/lanes/layout-unit/lane-env.sh
set -eu
cd "$LANE_ROOT/laser/examples/exact3/layout/unit"
export TMPDIR="$LANE_ROOT/scratch" OUT_DIR="$LANE_ROOT/scratch/u"
d="$OUT_DIR"
bash oracle/reference.sh
cat types.lsrk lib.lsrk distribution.lsrk >"$d/lib.lsrk"
cat "$d/lib.lsrk" arithmetic.lsrk distribution_tests.lsrk seeded_float_sum.lsrk >"$d/check.lsrk"
"$LASER" test "$d/check.lsrk" --target=native64 --json >"$d/tests.json"
cat "$d/tests.json"
"$LASER" build "$d/lib.lsrk" --release --lean --target=native64 --emit-abi "$d" --json >"$d/build.json"
clang -O3 -ffp-contract=off -c "$d/lib.c" -o "$d/lib.o"
rustc -O --edition 2021 oracle/compare.rs --extern exact_layout_unit="$CARGO_TARGET_DIR/release/libexact_layout_unit.rlib" -C link-arg="$d/lib.o" -o "$d/compare"
"$d/compare" >"$d/compare.log"
cat "$d/compare.log"
