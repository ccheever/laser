from pathlib import Path
from struct import pack

here = Path(__file__).parent
raw = ''.join('\\x%02x' % byte for byte in Path('message.bin').read_bytes())
src = Path('message.lsrk').read_text() + (here/'replay.lsrk').read_text()
Path('driver.lsrk').write_text(src)
Path('message_tests.lsrk').write_text(src + (here/'tests.lsrk').read_text() + f'''
pub fn test_gc_text_messages() -> bool:
	facets no_gc, fuel
	return gc_scratch_messages(b"{raw}")==0
''')

rows = [line.split(b'\t') for line in Path('busy.txt').read_bytes().splitlines()]
assert len(rows) == 3 and len(set(name for name, _ in rows)) == 3
busy = b''.join(pack('<II', len(name), len(reason)) + name + reason for name, reason in rows)
Path('busy.bin').write_bytes(busy)
raw = ''.join('\\x%02x' % byte for byte in busy)
with Path('message_tests.lsrk').open('a') as f:
    f.write(f'''
pub fn test_gc_text_recursion() -> bool:
	facets no_gc, fuel
	return gc_scratch_refusals(b"{raw}")==0
''')
