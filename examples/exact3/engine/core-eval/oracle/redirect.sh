while read -r stem; do
  sed -e '/^from /d' -e '/^@export_abi/d' "vendor/core-route/$stem.lsrk"
  echo
done <vendor/core-route/order >"$S/redirect.lsrk"
cat redirect.lsrk redirect_test.lsrk >>"$S/redirect.lsrk"
python3 oracle/audit.py "$S/redirect.lsrk"
"$LASER" build "$S/redirect.lsrk" --target=native64 --release --lean --emit-abi "$S/out" --static-lib "$S/out/libredirect.a" > "$S/redirect.log"
"$LASER" build "$S/redirect.lsrk" --target=wasm32 --release --lean "${wasm_stack[@]}" -o "$S/redirect.wasm" | tee "$S/redirect-wasm.log"
node oracle/wasm.js "$S/redirect.wasm" | tee "$S/redirect-tests.log"
grep -q '^laser_test_ce_redirect$' "$S/redirect-tests.log"
