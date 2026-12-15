from pathlib import Path
from struct import pack

here = Path(__file__).parent
world = here.parents[1]
parts = ('../types', 'vendor/game/store/types', 'vendor/game/store/store/allocator',
         'vendor/game/store/save/staged', 'world', 'staged', 'pending_breaks')
src = ''.join((world/(part+'.lsrk')).read_text() for part in parts)
driver = src + (here/'replay.lsrk').read_text()
Path('driver.lsrk').write_text(driver)
rows = [tuple(map(int, row.split())) for row in Path('observed.txt').read_text().splitlines()]
assert len(rows) == 103 and [i for op,i,g in rows if op==6] == [21,0,3,3,3,3]
wire = b''.join(pack('<III', *row) for row in rows)
Path('requests.bin').write_bytes(wire)
raw = ''.join('\\x%02x'%i for i in wire)
Path('tests.lsrk').write_text(driver + (here/'limits.lsrk').read_text() + f'''
pub fn test_gc_pending_frames() -> bool:
	facets no_gc, fuel
	return gc_pending_replay(b"{raw}")==0
''')
