"""Reproduce the Rust generator's suffix and refusal for small kernel projections."""
from pathlib import Path
import json

def literal(raw):
    return 'b"'+''.join(f'\\x{b:02x}' for b in bytes.fromhex(raw))+'"'

print('''fn plan_env_kernel_replay(kernel, expected: Slice[u8], ok: bool) -> bool:
	facets no_gc, fuel
	var dst: Arena[u8]=arena_new(0)
	if plan_env_kernel(edit dst:, kernel:)!=ok: return false
	if not ok: return true
	if dst.len!=expected.len: return false
	for i in 0..<expected.len:
		if dst.at(i)!=expected[i]: return false
	return true''')
for i,row in enumerate(json.loads(Path('kernels.json').read_text())):
    print(f'''pub fn test_plan_env_kernel_{i}() -> bool:
	facets no_gc, fuel
	return plan_env_kernel_replay(kernel: {literal(row['raw'])}, expected: {literal(row['suffix'])}, ok: {str(row['ok']).lower()})''')
