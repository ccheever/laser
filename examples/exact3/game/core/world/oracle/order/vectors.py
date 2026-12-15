from pathlib import Path
from struct import pack
import json

here = Path(__file__).resolve().parent
lib = Path('driver.lsrk').read_text()
tests = lib + (here/'private.lsrk').read_text()
trace = bytearray()
small = bytearray()
rows = ticks = 0
cases = Path('order.txt').read_text().splitlines()
for i, line in enumerate(cases):
    seed, n, carry, keep, limit, mismatch, *answers = map(int, line.split())
    assert len(answers) == 2*(mismatch or limit)
    ticks += len(answers)
    rows += len(answers)*n
    initial = Path(f'rows_{n}.bin').read_bytes()
    assert len(initial) == n*12
    data = pack('<Q5I', seed, n, carry, keep, limit, mismatch) + initial
    data += pack(f'<{len(answers)}Q', *answers)
    trace.extend(data)
    if n <= 33:
        small.extend(data)
    escaped = ''.join('\\x%02x' % b for b in data)
    tests += f'''
pub fn test_gc_order_{i}() -> bool:
	facets no_gc, fuel
	return gc_order_replay(b"{escaped}")==0
'''
Path('trace.bin').write_bytes(trace)
Path('tests.lsrk').write_text(tests)
escaped = ''.join('\\x%02x' % b for b in small)
Path('small.lsrk').write_text(lib + (here/'private.lsrk').read_text() + f'''
pub fn test_gc_order_small() -> bool:
	facets no_gc, fuel
	return gc_order_replay(b"{escaped}")==0
''')
summary = dict(cases=len(cases), visits=rows, ticks=ticks)
print(summary)
Path('counts.json').write_text(json.dumps(summary)+'\n')
