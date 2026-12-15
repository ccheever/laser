"""Supply the unmodified checkpoint bytes to the final comparison."""
from pathlib import Path
src = Path('frame_driver.lsrk').read_text()
raw = ''.join('\\x%02x' % byte for byte in Path('narrow.save').read_bytes())
Path('narrow_tests.lsrk').write_text(src + f'''
pub fn test_gc_drift_frame() -> bool:
	facets no_gc, fuel
	return gc_drift_frame_replay(b"{raw}")==0
''')
from struct import pack
observed = [tuple(map(int, row.split())) for row in Path('hashes.txt').read_text().splitlines()]
assert observed[8][1] == observed[7][1] and observed[9][1] == observed[10][1]
wide = Path('compact.save').read_bytes() + pack('<QQ', observed[8][1], observed[9][1])
Path('wide.bin').write_bytes(wide)
compact = ''.join('\\x%02x' % byte for byte in wide)
with Path('narrow_tests.lsrk').open('a') as tests:
    tests.write(f'''
pub fn test_gc_drift_wide() -> bool:
	facets no_gc, fuel
	return gc_drift_wide_replay(b"{compact}")==0
''')
