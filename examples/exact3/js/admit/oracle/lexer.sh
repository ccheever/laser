set -eu
source /Users/ccheever/k-port/lanes/js-admit/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/laser/examples/exact3/js/admit"
python3 oracle/cases.py
cp "$LANE_ROOT/rust/js/admit/src/lex.rs" "$TMPDIR/reference.rs"
cp oracle/lex.rs "$TMPDIR/"
expand -t 2 vendor/base/text.lsrk > "$TMPDIR/admit.lsrk"
cat records.lsrk report.lsrk unicode.lsrk text.lsrk words.lsrk tokens.lsrk number.lsrk lex.lsrk oracle/lex.lsrk >> "$TMPDIR/admit.lsrk"
cd "$TMPDIR"
"$LASER" build admit.lsrk --target=native64 --release --lean --emit-abi lexabi
clang -std=c11 -ffp-contract=off -O3 -c lexabi/admit.c
"$(cd "$LANE_ROOT/rust" && rustup which rustc)" -C panic=abort -C lto=thin -O --edition 2021 lex.rs --extern exact_js_admit="$CARGO_TARGET_DIR/release/libexact_js_admit.rlib" -C link-arg=admit.o
./lex
