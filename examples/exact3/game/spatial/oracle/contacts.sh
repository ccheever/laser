# Extract the original comparator so tied distances and signed zeros follow
# the pinned implementation. Run the typed slice through a real module import.
work="$dir/contact"
mkdir -p "$work"
cp contacts.lsrk oracle/contacts.rs "$work/"
sed -n '/hits.sort_unstable_by/s/;[[:space:]]*$//p' "$RUST_TREE/game/spatial/src/query.rs" >"$work/order_expr.rs"
test "$(wc -l <"$work/order_expr.rs")" -eq 1
rustc --edition 2021 -O -C overflow-checks=yes "$work/contacts.rs" -o "$work/trace"
"$work/trace" >"$work/vectors"
cp oracle/contacts_test.lsrk "$work/order_test.lsrk"
python3 - "$work/vectors" >>"$work/order_test.lsrk" <<'PY'
import sys
data = open(sys.argv[1],'rb').read()
literal='b"'+''.join('\\x%02x'%b for b in data)+'"'
print('pub fn test_space_contact_order() -> bool:\n\tfacets no_gc\n\treturn game_space_contact_vectors(data: '+literal+')')
PY
"$LASER" test "$work/order_test.lsrk" --json >"$work/report.json"
python3 - "$work" <<'PY'
import json,sys
from pathlib import Path
p=Path(sys.argv[1])
v=json.loads((p/'report.json').read_text())
assert v['ok'] and v['test_report_version']==2 and len(v['entries'])==1,v
e=v['entries'][0]
assert e['path']==str(p/'order_test.lsrk') and e['status']=='complete' and e['tests'],e
assert all(t['status']=='passed' for t in e['tests']) and len(e['tests'])==v['passed']
print(v['passed'],'three-arm contact cases passed')
PY
# Also exercise the same helpers in the complete ABI join.
cat "$dir/spatial.lsrk" oracle/live_test.lsrk >"$dir/live_check.lsrk"
sed '/^from /d' "$work/order_test.lsrk" >>"$dir/live_check.lsrk"
"$LASER" test "$dir/live_check.lsrk" 2>&1 | tee "$dir/live.log"
for change in 's/return a.id<b.id/return a.id>b.id/' 's/and not arrival/and arrival/' 's/if neg!=flipped:/if neg==flipped:/' 's/if old>1:/if old>2:/' 's/if held: return 3/if held: return 4/'; do
  sed "$change" "$dir/live_check.lsrk" >"$dir/live_mutant.lsrk"
  if "$LASER" test "$dir/live_mutant.lsrk" >"$dir/live_mutant.log" 2>&1; then exit 1; fi
  grep -m1 'FAIL test_space_\(contact\|impact\|axis\|capability\)' "$dir/live_mutant.log"
done >"$dir/live_mutations.log"
cat "$dir/live_mutations.log"
