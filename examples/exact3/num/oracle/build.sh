source /Users/ccheever/k-port/lanes/num/lane-env.sh
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/num"
export TMPDIR="$LANE_ROOT/scratch"
d="$TMPDIR"
cat decimal.lsrk writer.lsrk lib.lsrk date.lsrk digits.lsrk text.lsrk utf8.lsrk js.lsrk piece.lsrk > "$d/num.lsrk"
cat "$d/num.lsrk" tests.lsrk text_tests.lsrk js_tests.lsrk piece_tests.lsrk oracle/replay.lsrk > "$d/tests.lsrk"
"$LASER" test "$d/tests.lsrk" --target=native64
"$LASER" build "$d/num.lsrk" --release --lean --target=native64 --emit-abi "$d" --json
"$LASER" build "$d/tests.lsrk" --release --lean --target=native64 --emit-abi "$d" --json > "$d/replay-build.json"
"$LASER" build "$d/tests.lsrk" --release --lean --target=wasm32 -o "$d/tests.wasm"
mv "$d/tests.rs" "$d/bindings.rs"
python3 oracle/fixtures.py
cp oracle/check.rs "$d"
clang -std=c11 -O3 -ffp-contract=off -fstack-usage -c "$d/tests.c" -o "$d/num.o"
llvm-ar rcsD "$d/libnum.a" "$d/num.o"
cd "$LANE_ROOT/rust"
rustc --edition 2024 -O --crate-name k --crate-type rlib "$d/bindings.rs" -Lnative="$d" -lstatic=num --out-dir "$d"
rustc --edition 2021 -Clto=thin -Ccodegen-units=1 -Cpanic=abort -O "$d/check.rs" --extern k="$d/libk.rlib" --extern exact_num="$CARGO_TARGET_DIR/release/libexact_num.rlib" -o "$d/check"
cd "$d"
"$d/check"
node "$LANE_ROOT/laser/examples/exact3/num/oracle/replay.mjs"
