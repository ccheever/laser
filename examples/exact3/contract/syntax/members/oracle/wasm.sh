exports=$(python3 "$src/oracle/wasm.py")
"$LASER" build wasm_cases.lsrk --release --lean --target=wasm32 $exports \
    --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o cases.wasm > cases.wasm.log
node "$src/oracle/wasm.js" | tee wasm-run.log
