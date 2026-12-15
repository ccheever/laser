"""Generate scratch-only test literals from the Rust generator outputs."""
import json
from pathlib import Path
import sys

def blob(data):
    return 'b"'+''.join(f'\\x{x:02x}' for x in data)+'"'

print('''fn plan_env_replay(data, expected: Slice[u8], ok: bool, part: u32) -> bool:
	facets no_gc, fuel
	var dst: Arena[u8]=arena_new(0)
	if not dst.push(77): return false
	if plan_collection_schema(data:, part:, edit dst:)!=ok: return false
	if dst.len!=expected.len+1 or dst.at(0)!=77: return false
	for i in 0..<expected.len:
		if dst.at(i+1)!=expected[i]: return false
	return true
''')
for i,row in enumerate(json.loads(Path('cases.json').read_text())):
    if row['family']!='account': continue
    root=Path(f'case-{i}')
    ok=row['ok']
    text=blob((root/'input.bin').read_bytes())
    want=blob((root/'account_collection.rs').read_bytes() if ok else b'')
    print(f'''pub fn test_plan_env_account_{i}() -> bool:
	facets no_gc, fuel
	return plan_env_replay(data: {text}, expected: {want}, ok: {str(ok).lower()}, part: 0)''')
