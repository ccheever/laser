python3 oracle/script_vectors.py "$dir/vectors" counts | tee "$dir/script.log"
cat "$dir/base.lsrk" vendor/data/text.lsrk vendor/data/digest.lsrk digest.lsrk >"$dir/digest.lsrk"
python3 oracle/script_vectors.py "$dir/vectors" hash >>"$dir/digest.lsrk"
"$LASER" test "$dir/digest.lsrk" --target=native64 2>&1 | tee "$dir/hash.log"
"$LASER" build "$dir/digest.lsrk" --target=wasm32 --wasm-ld-arg=-zstack-size=8388608 --release --lean -o "$dir/digest.wasm" --json >"$dir/digest.json"
node oracle/wasm.mjs "$dir/digest.wasm" | tee "$dir/digest-wasm.log"
python3 oracle/script_vectors.py "$dir/vectors" ticks >"$dir/tick-vectors.lsrk"
for part in 0 1; do
  cat "$dir/spatial.lsrk" oracle/script.lsrk >"$dir/ticks$part.lsrk"
  awk -v part="$part" 'int((NR-1)/3)%2 == part' "$dir/tick-vectors.lsrk" >>"$dir/ticks$part.lsrk"
  "$LASER" test "$dir/ticks$part.lsrk" --target=native64 >"$dir/ticks$part.log" 2>&1 &
  ids[$part]=$!
done
status=0
for id in "${ids[@]}"; do wait "$id" || status=1; done
cat "$dir/ticks0.log" "$dir/ticks1.log" | tee "$dir/ticks.log"
exit "$status"
