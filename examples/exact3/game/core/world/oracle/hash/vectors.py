"""Reproduce the exact hash action on each resource in encounter order."""
from pathlib import Path
from collections import Counter
from struct import pack
import json

rows = (Path('hash.txt').read_text() + Path('hash-seed.txt').read_text()).splitlines()
trace = bytearray()
counts = Counter()
for line in rows:
    content, cached, rehash, paged, known, present, memo, branch, digest, byte_count = map(int,line.split())
    counts[branch] += 1
    trace += pack('<8B3Q', content, cached, rehash, paged, known, present, branch, 0, memo, digest, byte_count)
assert set(counts)=={1,2,3,4}
print('Hash actions', dict(counts))
Path('hash-counts.json').write_text(json.dumps(counts,sort_keys=True)+'\n')
Path('hash.bin').write_bytes(trace)
here = Path(__file__).resolve().parent
plan = (here.parents[1] / 'hash_plan.lsrk').read_text()
body = plan + (here / 'replay.lsrk').read_text()
encoded = ''.join('\\x%02x' % b for b in trace)
Path('hash_driver.lsrk').write_text(body)
Path('hash_test.lsrk').write_text(body + (here / 'tests.lsrk').read_text() + f'''
pub fn test_gc_resource_plan_replay() -> bool:
	facets no_gc, fuel
	return gc_resource_plan_replay(b"{encoded}")==0
''')
