set -euo pipefail
cd "$JA_ROOT"
python3 oracle/cases.py
cp oracle/check.rs "$TMPDIR/"
cd "$TMPDIR"
clang -std=c11 -ffp-contract=off -O3 -c full/admit.c -o full.o
rustc -C panic=abort -C lto=thin -O --edition 2021 check.rs --extern exact_js_admit="$CARGO_TARGET_DIR/release/libexact_js_admit.rlib" -C link-arg=full.o
./check
rustc -C panic=abort -C lto=thin -O --edition 2021 "$JA_ROOT/oracle/large.rs" --extern exact_js_admit="$CARGO_TARGET_DIR/release/libexact_js_admit.rlib" -C link-arg=full.o
./large
