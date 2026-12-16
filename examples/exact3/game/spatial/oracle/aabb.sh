# Consumer imports the exact file a downstream crate vendors. The optional
# index extension joins private SpaceRow declarations in the spatial module.
work="$dir/aabb"
mkdir -p "$work"
cp shared/aabb.lsrk oracle/aabb_test.lsrk "$work/"
cases=(aabb_test)
if [[ ${1:-} != k-only ]]; then
  (cd "$RUST_TREE/game"; rustc --edition 2021 -O -C overflow-checks=yes "@$dir/release.args" "$here/oracle/view_bounds.rs" -o "$work/trace")
  "$work/trace" >"$work/view.bin"
  echo 'from "aabb.lsrk" import AabbPoint, Aabb, game_space_aabb' >"$work/before"
  cat types.lsrk shape.lsrk points.lsrk world.lsrk cells.lsrk members.lsrk index.lsrk >>"$work/before"
  cp oracle/view_bounds.lsrk "$work/after"
  python3 - "$work/view.bin" >>"$work/after" <<'PY'
from pathlib import Path
import struct,sys
data=Path(sys.argv[1]).read_bytes()
assert [r[0] for r in struct.iter_unpack('<9I',data)]==[1,1,3,3,1,3,2,4,1,3,2,4,1,4,3,3]
print('pub fn test_space_view_bounds() -> bool:\n\tfacets no_gc\n\treturn space_view_trace(data: b"'+''.join('\\x%02x'%b for b in data)+'")')
PY
  cat "$work/before" shared/view_bounds.lsrk "$work/after" >"$work/view.lsrk"
  { cat shared/aabb.lsrk; tail -n +2 "$work/view.lsrk"; } >"$work/view_join.lsrk"
  python3 oracle/audit.py "$work" view_join
  cases+=(view)
fi
for name in "${cases[@]}"; do
  src="$work/$name.lsrk"
  "$LASER" test "$src" --json >"$work/$name.json"
  "$LASER" verify "$src" --lean --target=native64 --json >"$work/$name-native.json"
  "$LASER" build "$src" --lean --release --target=wasm32 -o "$work/$name.wasm" --json >"$work/$name-wasm.json"
  node oracle/wasm.mjs "$work/$name.wasm" | tee "$work/$name.log"
done
python3 - "$work" "${cases[@]}" <<'PY'
from pathlib import Path
import json,sys
work=Path(sys.argv[1])
runs={}
for name in sys.argv[2:]:
    def read(suffix):
        r=json.loads((work/(name+suffix+'.json')).read_text())
        assert r['ok'],r
        return r
    r=read('')
    assert r['test_report_version']==2 and r['entry_errors']==0 and len(r['entries'])==1
    entry=r['entries'][0]
    assert entry['path']==str(work/(name+'.lsrk')) and entry['status']=='complete'
    expect=['test_space_aabb_loans','test_space_aabb_misses'] if name=='aabb_test' else ['test_space_view_bounds']
    assert sorted(t['name'] for t in entry['tests'] if t['status']=='passed')==expect
    assert r['passed']==len(expect)==len(entry['tests']) and len(r['arms'])==3
    assert (work/(name+'.log')).read_text().strip()==f"{len(expect)} Wasm checks passed"
    n,w=read('-native'),read('-wasm')
    runs[name]=dict(three_arm_tests=r['passed'],wasm_checks=len(expect),
                    native_approved=n['lean_approved_sites'],native_total=n['lean_total_sites'],
                    wasm_approved=w['lean_approved'],wasm_total=w['lean_total'])
print('Shared bounds',runs)
(work/'results.json').write_text(json.dumps(runs,indent=2)+'\n')
PY
