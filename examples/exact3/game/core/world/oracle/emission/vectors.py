from pathlib import Path
import struct

here = Path(__file__).parent
rows = Path('observed.txt').read_text().splitlines()
counts, messages, cues = rows.pop().split()
assert counts == 'counts'
data = bytearray()
for line in rows:
    event, frozen, known, name, reason = line.split(' ', 4)
    name = name.encode()
    reason = b'' if reason == '-' else reason.encode()
    data.extend([int(event), int(frozen), int(known), len(name), len(reason)])
    data.extend(name)
    data.extend(reason)
data.extend(struct.pack('<II', int(messages), int(cues)))
world = here.parents[1]
src = ''.join(p.read_text() for p in (world.parent/'vendor/game/data/text.lsrk', world/'emission.lsrk', here/'replay.lsrk'))
raw = ''.join('\\x%02x' % byte for byte in data)
Path('emission.bin').write_bytes(data)
Path('driver.lsrk').write_text(src)
Path('emission_tests.lsrk').write_text(src + (here/'tests.lsrk').read_text() + f'''
pub fn test_gc_emission_trace() -> bool:
	facets no_gc, fuel
	return gc_emission_replay(b"{raw}")==0
''')
