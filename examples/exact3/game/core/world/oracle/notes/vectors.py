"""Expect both Sim hashes, independently of the encoded Notes bytes."""
from pathlib import Path
from struct import pack

live, loaded = map(int, Path('notes.hashes').read_text().split())
assert live == loaded
data = Path('notes.save').read_bytes() + pack('<QQ', live, loaded)
Path('notes.bin').write_bytes(data)
raw = ''.join('\\x%02x' % byte for byte in data)
Path('notes_tests.lsrk').write_text(Path('driver.lsrk').read_text() + f'''
pub fn test_gc_notes_replay() -> bool:
	return gc_notes_replay(b"{raw}")==0
''')
