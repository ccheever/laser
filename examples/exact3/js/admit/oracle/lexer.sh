set -euo pipefail
cd "$JA_ROOT"
python3 oracle/cases.py
cp "$RUST_TREE/js/admit/src/lex.rs" "$TMPDIR/reference.rs"
cp oracle/lex.rs "$TMPDIR/"
expand -t 2 vendor/base/text.lsrk > "$TMPDIR/admit.lsrk"
cat records.lsrk report.lsrk unicode.lsrk text.lsrk words.lsrk tokens.lsrk number.lsrk lex.lsrk oracle/lex.lsrk >> "$TMPDIR/admit.lsrk"
cd "$TMPDIR"
"$LASER" build admit.lsrk --target=native64 --release --lean --emit-abi lexabi
clang -std=c11 -ffp-contract=off -O3 -c lexabi/admit.c
rustc -C panic=abort -C lto=thin -O --edition 2021 lex.rs --extern exact_js_admit="$CARGO_TARGET_DIR/release/libexact_js_admit.rlib" -C link-arg=admit.o
./lex
