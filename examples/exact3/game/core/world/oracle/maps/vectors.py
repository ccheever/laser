"""Use Pages' production sources unchanged, with the same hash dependencies."""
from pathlib import Path
from struct import pack

here = Path(__file__).resolve().parent
core = here.parents[2]
pages = core/'pages'
sources = [core/'vendor/game/data'/name for name in ('text.lsrk', 'digest.lsrk')]
sources += [pages/name for name in (pages/'join').read_text().splitlines()]
sources.append(here/'replay.lsrk')
body = '\n'.join(path.read_text() for path in sources)
Path('map_driver.lsrk').write_text(body)
traces = []
for line in Path('maps.txt').read_text().splitlines():
    root, op, key, value, known, old, count, digest = map(int, line.split())
    if op == 0:
        traces.append(bytearray())
    traces[-1] += pack('<4B3IQ', root, op, known, count, key, value, old, digest)
assert len(traces) == 2
Path('maps.bin').write_bytes(b''.join(traces))
for i, trace in enumerate(traces):
    encoded = ''.join('\\x%02x' % b for b in trace)
    body += f'''
pub fn test_gc_world_map_{i}() -> bool:
	facets fuel
	return gc_world_maps_replay(b"{encoded}")==0
'''
Path('map_tests.lsrk').write_text(body)
