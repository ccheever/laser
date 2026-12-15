mkdir -p "$dir/table"
python3 oracle/table.py "$dir/table"
(cd "$RUST_TREE/game"; rustc --edition 2021 -A dead_code -O -C overflow-checks=yes "$dir/table/main.rs" -o "$dir/table/trace")
"$dir/table/trace" >"$dir/table/vector"
cat "$dir/spatial.lsrk" oracle/table.lsrk >"$dir/table_check.lsrk"
python3 - "$dir/table/vector" >>"$dir/table_check.lsrk" <<'PY'
import sys
data=open(sys.argv[1],'rb').read()
assert len(data)==3844
literal='b"'+''.join('\\x%02x'%b for b in data)+'"'
print('pub fn test_space_table() -> u32:\n\tfacets no_gc\n\treturn game_space_cell_trace(data: '+literal+')')
PY
"$LASER" test "$dir/table_check.lsrk" 2>&1 | tee "$dir/table.log"
sed 's/if words\/4>live:/if words\/4>=live and words>0:/' "$dir/table_check.lsrk" >"$dir/table_mutant.lsrk"
if "$LASER" test "$dir/table_mutant.lsrk" >"$dir/table_mutant.log" 2>&1; then exit 1; fi
grep 'FAIL test_space_table' "$dir/table_mutant.log"
