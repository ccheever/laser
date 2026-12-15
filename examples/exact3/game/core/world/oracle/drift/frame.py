"""Supply the unmodified checkpoint bytes to the final comparison."""
from pathlib import Path
src = Path('frame_driver.lsrk').read_text()
raw = ''.join('\\x%02x' % byte for byte in Path('narrow.save').read_bytes())
Path('narrow_tests.lsrk').write_text(src + f'''
pub fn test_gc_drift_frame() -> bool:
	facets no_gc, fuel
	return gc_drift_frame_replay(b"{raw}")==0
''')
