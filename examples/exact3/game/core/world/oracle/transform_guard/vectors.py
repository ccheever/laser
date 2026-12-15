from pathlib import Path
from struct import iter_unpack
from collections import Counter

here = Path(__file__).resolve().parent
world = here.parents[1]
parts = (world/'join').read_text().splitlines()
paths = [world.parent/'types.lsrk', *[world/name for name in parts[:parts.index('transform.lsrk')+1]]]
paths.extend(world/n for n in ('holds.lsrk','guards.lsrk','transform_guard.lsrk'))
body = '\n'.join(path.read_text() for path in [*paths, here/'replay.lsrk'])
Path('changes_driver.lsrk').write_text(body)
trace = Path('changes.bin').read_bytes()
rows = list(iter_unpack('<24I', trace))
counts = Counter((row[0], row[3]) for row in rows)
assert len(rows)==293 and counts[4,1]==52 and counts[4,0]==8 and counts[8,1]==12
assert counts[5,1]+counts[6,1]==72 and rows[-1][3]==22
raw = ''.join('\\x%02x' % byte for byte in trace)
Path('changes_tests.lsrk').write_text(body + (here/'tests.lsrk').read_text() + f'''
pub fn test_gc_transform_marks() -> bool:
	facets no_gc, fuel
	return gc_transform_guard_replay(b"{raw}")==0
''')
