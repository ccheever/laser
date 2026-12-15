from collections import Counter
from pathlib import Path
import json

here = Path(__file__).resolve().parent
counts, trace = Counter(), bytearray()
ops = 'start put push take read count share alias end'.split()
for line in Path('owned.txt').read_text().splitlines():
    op, *args = line.split(' ', 4)
    value = args.pop().encode() if op in ('put', 'push', 'read') else b''
    counts[op] += 1
    assert len(args) <= 3
    trace.extend([ops.index(op), *map(int, args), *([0]*(3-len(args))), len(value)])
    trace.extend(value)
print(counts)
Path('owned-counts.json').write_text(json.dumps(counts, sort_keys=True))
Path('owned.bin').write_bytes(trace)
driver = (here.parents[1]/'owned.lsrk').read_text() + (here/'replay.lsrk').read_text()
Path('owned_driver.lsrk').write_text(driver)
encoded = ''.join('\\x%02x' % b for b in trace)
Path('owned_test.lsrk').write_text(driver + (here/'tests.lsrk').read_text() + f'''
pub fn test_gc_owned_trace() -> bool:
	facets no_gc, fuel
	return gc_owned_replay(b"{encoded}")==0
''')
