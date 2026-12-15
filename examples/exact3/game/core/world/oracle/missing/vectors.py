from pathlib import Path
from struct import pack

here = Path(__file__).parent
rows = Path('observed.txt').read_text().splitlines()
data = bytearray()
assert len(rows) == 10
for i,line in enumerate(rows):
    index, generation, live, write, name, reason = line.split(' ',5)
    assert int(write) == i%2
    name = name.encode()
    reason = reason.encode()
    data.extend(pack('<IIBBBB',int(index),int(generation),int(live),int(write),len(name),len(reason)))
    data.extend(name)
    data.extend(reason)
world = here.parents[1]
parts = (world/'join').read_text().splitlines()
paths = [world.parent/'types.lsrk', world.parent/'vendor/game/data/text.lsrk']
paths.extend(world/name for name in parts[:parts.index('transform.lsrk')+1])
paths.extend(world/name for name in ('holds.lsrk','guards.lsrk','transform_guard.lsrk','missing.lsrk','require.lsrk'))
src = '\n'.join(p.read_text() for p in [*paths, here/'replay.lsrk'])
raw = ''.join('\\x%02x' % byte for byte in data)
Path('reasons.bin').write_bytes(data)
Path('driver.lsrk').write_text(src)
Path('missing_tests.lsrk').write_text(src + f'''
pub fn test_gc_missing_trace() -> bool:
	facets no_gc, fuel
	return gc_missing_replay(b"{raw}")==0
''')
