from pathlib import Path
import struct
events = Path('holds.txt').read_text().splitlines()
trace = b''.join(struct.pack('<5I', *map(int, row.split())) for row in events)
Path('guards.bin').write_bytes(trace)
escaped = ''.join('\\x%02x' % byte for byte in trace)
source = Path('guards.lsrk').read_text()
Path('guard-tests.lsrk').write_text(source + Path(__file__).with_name('private.lsrk').read_text() + f'''
pub fn test_gc_guards_replay() -> bool:
	facets no_gc, fuel
	return gc_guards_replay(b"{escaped}")==0
''')
