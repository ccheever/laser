from pathlib import Path
from struct import pack

here = Path(__file__).parent
rows = [tuple(map(int, row.split())) for row in Path('observed.txt').read_text().splitlines()]
assert [sum(row[0] == k for row in rows) for k in range(3)] == [20, 3, 3]
assert sum(row[2] != row[3] for row in rows) == 7
wire = b''.join(pack('<BQQQQ', *row) for row in rows)
Path('requests.bin').write_bytes(wire)
raw = ''.join('\\x%02x'%i for i in wire)
driver = (here.parents[1]/'propagation.lsrk').read_text() + (here/'replay.lsrk').read_text()
Path('driver.lsrk').write_text(driver)
Path('tests.lsrk').write_text(driver + (here/'limits.lsrk').read_text() + f'''
pub fn test_gc_cursor_trace() -> bool:
	facets no_gc, fuel
	return gc_pose_cursor_replay(b"{raw}")==0
''')
