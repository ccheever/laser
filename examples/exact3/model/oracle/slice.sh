source "$(dirname "$0")/env.sh"
cat verdict.lsrk oracle/verdict.lsrk > "$S/verdict.lsrk"
"$LASER" test "$S/verdict.lsrk" --json
"$LASER" build "$S/verdict.lsrk" --lean --target=native64 --release --emit-abi "$S/abi"
clang -ffp-contract=off -O3 -c "$S/abi/verdict.c" -o "$S/verdict.o"
rustc --edition=2024 -O oracle/verdict.rs --extern exact_model="$CARGO_TARGET_DIR/release/libexact_model.rlib" -L "$CARGO_TARGET_DIR/release/deps" -C link-arg="$S/verdict.o" -o "$S/verdict"
"$S/verdict"
sed 's/verdict==15/verdict==16/' "$S/verdict.lsrk" > "$S/spend.lsrk"
if "$LASER" test "$S/spend.lsrk" --json > "$S/spend.log" 2>&1; then exit 1; fi
grep '"failed":1' "$S/spend.log"
