from pathlib import Path

here = Path(__file__).parent
raw = ''.join('\\x%02x' % byte for byte in Path('message.bin').read_bytes())
src = Path('message.lsrk').read_text() + (here/'replay.lsrk').read_text()
Path('driver.lsrk').write_text(src)
Path('message_tests.lsrk').write_text(src + (here/'tests.lsrk').read_text() + f'''
pub fn test_gc_text_messages() -> bool:
	facets no_gc, fuel
	return gc_scratch_messages(b"{raw}")==0
''')
