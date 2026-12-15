cat $(cat modules) > "$S/ce.lsrk"
python3 oracle/audit.py "$S/ce.lsrk"
"$LASER" test "$S/ce.lsrk" --target=native64 2>&1 | tee "$S/core.log"
"$LASER" build "$S/ce.lsrk" --target=native64 --release --lean --emit-abi "$S/out" --static-lib "$S/out/libce.a" > "$S/build.log"
head -3 "$S/build.log"
wasm_stack=(--wasm-ld-arg -z --wasm-ld-arg stack-size=1048576)
"$LASER" build "$S/ce.lsrk" --target=wasm32 --release --lean "${wasm_stack[@]}" -o "$S/ce.wasm" | tee "$S/wasm.log"
node oracle/wasm.js "$S/ce.wasm" | tee "$S/wasm-tests.log"
source oracle/redirect.sh
