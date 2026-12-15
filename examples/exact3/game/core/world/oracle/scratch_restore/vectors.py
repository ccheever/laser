from pathlib import Path
from struct import pack

rows = [tuple(map(int, row.split())) for row in Path('hashes.txt').read_text().splitlines()]
assert [r[0] for r in rows] == [*range(4, 12), 11]
data = Path('scratch.save').read_bytes() + b''.join(pack('<4Q', *row) for row in rows)
Path('example.bin').write_bytes(data)
raw = ''.join('\\x%02x' % byte for byte in data)
Path('example_tests.lsrk').write_text(Path('driver.lsrk').read_text() + f'''
pub fn test_gc_example_restore() -> bool:
	return gc_example_restore(b"{raw}")==0
''')
