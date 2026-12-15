"""Keep only the initial local row and the four expected WorldPose rows."""
from pathlib import Path
from struct import iter_unpack, pack

here = Path(__file__).resolve().parent
core = here.parents[2]
pose = core/'pose'
parts = [core/'types.lsrk', core/'vendor/game/data/text.lsrk', core/'vendor/game/data/digest.lsrk'] + [pose/n for n in ('math.lsrk','pose.lsrk','affine.lsrk','frame.lsrk','bridge.lsrk')]
body = '\n'.join(p.read_text() for p in [*parts, here/'replay.lsrk'])
Path('fallback_driver.lsrk').write_text(body)
frames = [list(iter_unpack('<24I',Path(f'poses-{tick}.bin').read_bytes())) for tick in range(4)]
assert all(len(frame)==4095 for frame in frames)
rows = bytearray()
for i, events in enumerate(zip(*frames, strict=True)):
    meta = events[0][:4]
    assert meta[0]==i and all(e[:4]==meta for e in events)
    rows += pack('<14I', *events[0][:14])
    for event in events:
        rows += pack('<10I', *event[14:])
assert len(rows)==4095*216
Path('fallback.bin').write_bytes(rows)
for first in range(0,4095,1024):
    raw = ''.join('\\x%02x' % byte for byte in rows[first*216:(first+1024)*216])
    body += f'''
pub fn test_gc_fallback_{first}() -> bool:
	facets fuel
	return gc_fallback_replay(b"{raw}")==0
'''
Path('fallback_tests.lsrk').write_text(body)

costs = [int(n) for n in Path('cost.txt').read_text().split()]
assert len(costs)==24
data = pack('<24Q', *costs)
Path('cost.bin').write_bytes(data)
paths = [core/n for n in ('types.lsrk', 'tree/api.lsrk', 'tree/hier.lsrk', 'world/vendor/game/store/types.lsrk', 'world/column.lsrk')]
cost = '\n'.join(path.read_text() for path in [*paths, here/'cost.lsrk'])
Path('cost_driver.lsrk').write_text(cost)
raw = ''.join('\\x%02x' % byte for byte in data)
Path('cost_tests.lsrk').write_text(cost + f'''
pub fn test_gc_parentless_cost() -> bool:
	facets fuel
	return gc_parentless_cost(b"{raw}")==0
''')
