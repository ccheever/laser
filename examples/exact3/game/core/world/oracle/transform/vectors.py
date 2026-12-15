from pathlib import Path
from struct import iter_unpack
from collections import Counter

here = Path(__file__).resolve().parent
world = here.parents[1]
parts = (world/'join').read_text().splitlines()
paths = [world.parent/'types.lsrk', *[world/name for name in parts[:parts.index('transform.lsrk')+1]]]
body = '\n'.join(path.read_text() for path in [*paths, here/'replay.lsrk'])
Path('transform_driver.lsrk').write_text(body)
trace = Path('transform.bin').read_bytes()
counts = Counter((row[0], row[3]) for row in iter_unpack('<25I', trace))
assert counts == {(1,1):38, (2,1):43, (2,0):6, (3,1):30, (3,0):28,
                  (4,1):47, (4,0):73, (5,1):6, (6,1):83, (6,0):6}
raw = ''.join('\\x%02x' % byte for byte in trace)
Path('transform_tests.lsrk').write_text(body + (here/'tests.lsrk').read_text() + f'''
pub fn test_gc_transform_rows() -> bool:
	facets no_gc, fuel
	return gc_transform_replay(b"{raw}")==0
''')
