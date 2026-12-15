from pathlib import Path
from struct import pack

here = Path(__file__).resolve().parent
core = here.parents[2]
deps = [core/name for name in ('types.lsrk', 'vendor/game/data/text.lsrk',
        'vendor/game/data/digest.lsrk', 'base/chance.lsrk', 'world/oracle/vendor/turn_types.lsrk',
        'world/oracle/vendor/turn.lsrk', 'world/body_pages.lsrk')]
# Only the scalar folds precede the dense-specific game in this provider.
common = (core/'world/dense/digest.lsrk').read_text().split('fn gc_twin_hash(')[0]
body = '\n'.join(p.read_text() for p in deps) + common
body += '\n'.join((here/f).read_text() for f in ['move.lsrk', 'digest.lsrk', 'reach.lsrk', 'replay.lsrk'])
Path('drift_driver.lsrk').write_text(body)
trace = Path('drift.bin').read_bytes()
assert len(trace) == 4816*12
pairs = [tuple(map(int, row.split())) for row in Path('hashes.txt').read_text().splitlines()]
assert [tag for tag, _, _ in pairs] == list(range(12))
assert all(a==b for _, a, b in pairs)
trace += b''.join(pack('<QQ', a, b) for _, a, b in pairs)
cache = Path('reach.bin').read_bytes()
assert len(cache) == 7200
trace += cache
Path('expected.bin').write_bytes(trace)
raw = ''.join('\\x%02x' % byte for byte in trace)
Path('drift_test.lsrk').write_text(body + (here/'controls.lsrk').read_text() + f'''
pub fn test_gc_drift_snapshots() -> bool:
	facets no_gc, fuel
	return gc_drift_replay(b"{raw}")==0
''')
