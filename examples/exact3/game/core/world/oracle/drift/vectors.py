from pathlib import Path

here = Path(__file__).resolve().parent
core = here.parents[2]
deps = [core/name for name in ('types.lsrk', 'vendor/game/data/text.lsrk',
        'vendor/game/data/digest.lsrk', 'base/chance.lsrk', 'world/oracle/vendor/turn_types.lsrk',
        'world/oracle/vendor/turn.lsrk', 'world/body_pages.lsrk')]
body = '\n'.join(p.read_text() for p in [*deps, here/'move.lsrk', here/'replay.lsrk'])
Path('drift_driver.lsrk').write_text(body)
trace = Path('drift.bin').read_bytes()
assert len(trace) == 4816*12
raw = ''.join('\\x%02x' % byte for byte in trace)
Path('drift_test.lsrk').write_text(body + (here/'controls.lsrk').read_text() + f'''
pub fn test_gc_drift_snapshots() -> bool:
	facets no_gc, fuel
	return gc_drift_replay(b"{raw}")==0
''')
