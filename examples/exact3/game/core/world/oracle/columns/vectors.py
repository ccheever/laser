from pathlib import Path
from struct import pack

here = Path(__file__).resolve().parent
trace = bytearray()
for line in Path('columns.txt').read_text().splitlines():
    column, result, n, *rows = map(int, line.split())
    assert len(rows) == 3*n and rows[::3] == sorted(set(rows[::3]))
    trace += pack('<QII', column, result, n)
    for v in rows:
        trace += pack('<Q', v)
Path('columns.bin').write_bytes(trace)
body = (here.parents[1]/'columns.lsrk').read_text() + (here/'replay.lsrk').read_text()
Path('columns_driver.lsrk').write_text(body)
encoded = ''.join('\\x%02x' % b for b in trace)
Path('columns_test.lsrk').write_text(body + (here/'tests.lsrk').read_text() + f'''
pub fn test_gc_staging_columns() -> bool:
	facets no_gc, fuel
	return gc_columns_replay(b"{encoded}")==0
''')
