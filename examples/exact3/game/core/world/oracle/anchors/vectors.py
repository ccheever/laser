"""Supply the registered column id once and both independent digests per observation."""
from pathlib import Path
from struct import pack

rows = [tuple(map(int, row.split())) for row in Path('anchors.txt').read_text().splitlines()]
rows.sort()
assert [r[0] for r in rows] == [0,1,2,3]
assert all(ident == rows[0][1] and cached == fresh for _,ident,cached,fresh in rows)
assert len({r[2] for r in rows}) == 3 and rows[1][2] == rows[3][2]
data = pack('<Q', rows[0][1]) + b''.join(pack('<QQ', *row[2:]) for row in rows)
Path('anchors.bin').write_bytes(data)
raw = ''.join('\\x%02x' % byte for byte in data)
Path('anchor_tests.lsrk').write_text(Path('driver.lsrk').read_text() + f'''
pub fn test_gc_anchors_replay() -> bool:
	facets no_gc, fuel
	return gc_anchors_replay(b"{raw}")==0
''')
