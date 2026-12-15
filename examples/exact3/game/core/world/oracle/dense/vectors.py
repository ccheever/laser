"""Use the same recorded inputs on all builds within the Pilot fuel limit."""
import json
import struct
from pathlib import Path

lines = Path('dense.txt').read_text().splitlines()
k = Path('driver.lsrk').read_text()
cases = []
small = []
for row in lines:
    op, *fields = row.split()
    if op == 'digest':
        if fields[0] == '0':
            k += f'''
pub fn test_gc_twin_no_steps() -> bool:
	return gc_dense_digest(0)=={fields[1]}
'''
        continue
    if op != 'layout':
        continue
    n, h, e, ticks, hz, live, *hashes = map(int, fields)
    assert len(hashes) == ticks + 1
    data = struct.pack('<6I'+'Q'*len(hashes), n, h, e, ticks, hz, live, *hashes)
    Path(f'dense-{len(cases)}.bin').write_bytes(data)
    cases.append((n, ticks))
    if n <= 64 and ticks <= 38:
        small.append(ticks)
        escaped = ''.join('\\x%02x' % byte for byte in data)
        k += f'''
pub fn test_gc_twin_{len(cases)}() -> bool:
	var storage: FixedArray[u32, {240+9*n}]=fixed_new()
	let rows=storage.as_mut_slice()
	return gc_twin_replay(edit rows:, input: b"{escaped}")==0
'''
Path('dense_tests.lsrk').write_text(k)
Path('counts.json').write_text(json.dumps({
    'three_arm': {'initial': len(small), 'ticks': sum(small), 'digests': 1},
    'native_and_wasm': {'initial': len(cases), 'ticks': sum(t for _, t in cases),
                        'digests': sum(row.startswith('digest ') for row in lines)},
}))
