from pathlib import Path

here = Path(__file__).parent
rows = Path('observed.txt').read_text().splitlines()
data = bytearray()
for line in rows:
    status, write, name, reason = line.split(' ', 3)
    name = name.encode()
    reason = reason.encode()
    data.extend([int(status), int(write), len(name), len(reason)])
    data.extend(name)
    data.extend(reason)
world = here.parents[1]
src = ''.join(p.read_text() for p in (world.parent/'vendor/game/data/text.lsrk', world/'resource_text.lsrk', here/'replay.lsrk'))
raw = ''.join('\\x%02x' % byte for byte in data)
Path('reasons.bin').write_bytes(data)
Path('driver.lsrk').write_text(src)
Path('resource_text_tests.lsrk').write_text(src + (here/'tests.lsrk').read_text() + f'''
pub fn test_gc_resource_text_trace() -> bool:
	facets no_gc, fuel
	return gc_resource_replay_text(b"{raw}")==0
''')
