"""Generate scratch-only test literals from the Rust generator outputs."""
import json
from pathlib import Path
import sys

def blob(data):
    return 'b"'+''.join(f'\\x{x:02x}' for x in data)+'"'

print('''fn plan_env_replay(data, expected: Slice[u8], ok: bool, a, b: u32) -> bool:
	facets no_gc, fuel
	var dst: Arena[u8]=arena_new(0)
	var ends: FixedArray[u32, 3]=fixed_new()
	if not dst.push(77): return false
	if plan_collection_schema(data:, regions: 3, edit dst:, edit ends: ends.as_mut_slice())!=ok: return false
	if dst.len!=expected.len+1 or dst.at(0)!=77: return false
	if not ok: return ends[0]==0 and ends[1]==0 and ends[2]==0
	if ends[0]!=a+1 or ends[1]!=a+b+1 or ends[2]!=dst.len: return false
	for i in 0..<expected.len:
		if dst.at(i+1)!=expected[i]: return false
	return true
''')
for i,row in enumerate(json.loads(Path('cases.json').read_text())):
    if 'subset' in sys.argv and i not in (0,8,14,32): continue
    root=Path(f'case-{i}')
    ok=row['ok']
    text=blob((root/'input.bin').read_bytes())
    account=paging=core=b''
    if ok:
        account=(root/'account_collection.rs').read_bytes()
        paging=(root/'paged_collection.rs').read_bytes()
        core=(root/'collection.rs').read_bytes().split(b'const OPT_HEADER_STRINGS:')[0]
    want=blob(account+paging+core)
    print(f'''pub fn test_plan_env_{i}() -> bool:
	facets no_gc, fuel
	return plan_env_replay(data: {text}, expected: {want}, ok: {str(ok).lower()}, a: {len(account)}, b: {len(paging)})''')
if 'subset' not in sys.argv:
    data=blob(Path('case-0/input.bin').read_bytes())
    fmt=blob(Path('fixture/plan/tables/format.json').read_bytes())
    kern=blob(Path('fixture/kernel/tables/schema.json').read_bytes())
    expected=blob(b''.join((Path('case-0')/f).read_bytes() for f in ['account_collection.rs','paged_collection.rs','collection.rs']))
    print(f'''pub fn test_plan_env_full() -> bool:
	facets no_gc, fuel
	var ends: FixedArray[u32, 3]=fixed_new()
	var dst: FixedArray[u8, 16384]=fixed_new()
	let expected={expected}
	let n=plan_env_build(data: {data}, format: {fmt}, kernel: {kern}, edit output: dst.as_mut_slice(), edit ends: ends.as_mut_slice())
	if n!=expected.len or ends[2]!=n: return false
	for i in 0..<n:
		if dst[i]!=expected[i]: return false
	return true''')
