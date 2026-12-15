source "$(dirname "$0")/env.sh"
rustc --edition=2024 -O oracle/echo.rs --extern exact_model="$CARGO_TARGET_DIR/release/libexact_model.rlib" -L "$CARGO_TARGET_DIR/release/deps" -o "$S/echo-oracle"
export S="$S/echo"
bash oracle/join.sh oracle/echo.lsrk
"$S/../echo-oracle" > "$S/echo.cases"
python3 oracle/cases.py echo
cat "$S"/v0.lsrk > "$S/testecho.lsrk"
for file in "$S"/v[12].lsrk; do
    sed -n '/^pub fn test_model_echo_/,$p' "$file" >> "$S/testecho.lsrk"
done
"$LASER" test "$S/testecho.lsrk" --json > "$S/results.log"
cat "$S/results.log"
"$LASER" build "$S/model.lsrk" --release --lean --target=wasm32 -o "$S/model.wasm" > "$S/build.log"
node oracle/wasm.js
