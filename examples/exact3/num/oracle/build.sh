source /Users/ccheever/k-port/lanes/num/lane-env.sh
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/num"
export TMPDIR="$LANE_ROOT/scratch"
d="$TMPDIR"
cat lib.lsrk > "$d/num.lsrk"
cat "$d/num.lsrk" tests.lsrk > "$d/tests.lsrk"
"$LASER" test "$d/tests.lsrk" --target=native64
"$LASER" build "$d/num.lsrk" --release --lean --target=native64 --emit-abi "$d" --json
clang -std=c11 -O3 -ffp-contract=off -fstack-usage -c "$d/num.c" -o "$d/num.o"
llvm-ar rcsD "$d/libnum.a" "$d/num.o"
cd "$LANE_ROOT/rust"
rustc --edition 2024 -O --crate-name k --crate-type rlib "$d/num.rs" -Lnative="$d" -lstatic=num --out-dir "$d"
rustc --edition 2021 -Clto=thin -Ccodegen-units=1 -Cpanic=abort -O "$LANE_ROOT/laser/examples/exact3/num/oracle/check.rs" --extern k="$d/libk.rlib" --extern exact_num="$CARGO_TARGET_DIR/release/libexact_num.rlib" -o "$d/check"
"$d/check"
