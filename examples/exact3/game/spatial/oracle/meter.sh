mkdir -p "$dir/meter"
cp oracle/meter.rs "$dir/meter/main.rs"
sed '/^\/\/!/d' "$RUST_TREE/game/spatial/tests/spatial/meter.rs" >"$dir/meter/body.rs"
(cd "$RUST_TREE/game"; rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" "$dir/meter/main.rs" -o "$dir/meter/trace")
"$dir/meter/trace" "$dir/meter/data"
cat "$dir/spatial.lsrk" oracle/meter.lsrk >"$dir/meter_check.lsrk"
python3 - "$dir/meter/data" >>"$dir/meter_check.lsrk" <<'PY'
import sys
data=open(sys.argv[1],'rb').read()
assert len(data)==31
literal='b"'+''.join('\\x%02x'%b for b in data)+'"'
print('pub fn test_space_meter() -> u32:\n\tfacets no_gc\n\treturn game_space_meter_trace(data: '+literal+')')
PY
"$LASER" test "$dir/meter_check.lsrk" 2>&1 | tee "$dir/meter.log"
sed 's/step.action=6/step.action=5/' "$dir/meter_check.lsrk" >"$dir/meter_mutant.lsrk"
if "$LASER" test "$dir/meter_mutant.lsrk" >"$dir/meter_mutant.log" 2>&1; then exit 1; fi
grep -m1 'FAIL test_space_meter' "$dir/meter_mutant.log"
