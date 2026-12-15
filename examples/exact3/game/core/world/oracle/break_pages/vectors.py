from pathlib import Path
from struct import pack

here = Path(__file__).parent
world = here.parents[1]
parts = ('../types', 'pending_breaks', 'break_pages')
src = ''.join((world/(part+'.lsrk')).read_text() for part in parts)
driver = src + (here/'replay.lsrk').read_text()
Path('driver.lsrk').write_text(driver)
rows = [tuple(map(int, row.split())) for row in Path('observed.txt').read_text().splitlines()]
assert len(rows) == 1038
assert [r[2] for r in rows if len(r)==3] == [0,256,517,1,257,1]
wire = b''.join(pack('<'+'I'*len(row), *row) for row in rows)
Path('requests.bin').write_bytes(wire)
raw = ''.join('\\x%02x'%i for i in wire)
Path('tests.lsrk').write_text(driver + (here/'limits.lsrk').read_text() + f'''
pub fn test_gc_break_pages() -> bool:
	facets no_gc, fuel
	return gc_break_pages_replay(b"{raw}")==0
''')
