source "$(dirname "$0")/env.sh"
python3 oracle/link.py "$S/ref-artifacts" oracle/echo.rs "$S/echo-oracle"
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
