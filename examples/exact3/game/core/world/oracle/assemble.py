"""Combine the production sources and a separate test-only replay driver."""
from pathlib import Path

w = Path(__file__).resolve().parents[1]
g = w.parent
pieces = [g / 'types.lsrk'] + [w / line for line in (w / 'join').read_text().splitlines()]
source = '\n'.join(p.read_text() for p in [g/'vendor/game/data/text.lsrk',
                                           g/'vendor/game/data/digest.lsrk', *pieces])
Path('library.lsrk').write_text(source)
first = [p for p in pieces if p.name not in ('resources.lsrk', 'boundary.lsrk', 'lending.lsrk')]
driver = '\n'.join(p.read_text() for p in first) + '\n'.join((g / p).read_text() for p in [
    'world/oracle/vendor/types.lsrk', 'vendor/game/data/text.lsrk',
    'world/oracle/vendor/codec.lsrk', 'world/oracle/replay.lsrk', 'world/oracle/scratch/replay.lsrk'])
Path('driver.lsrk').write_text(driver)
data = ''.join('\\x%02x' % byte for byte in Path('staging.bin').read_bytes())
loans = ''.join('\\x%02x' % byte for byte in Path('loans.bin').read_bytes())
Path('tests.lsrk').write_text(driver + (w / 'tests.lsrk').read_text() + f'''
const GC_LOAN_TRACE: Slice[u8]=b"{loans}"
pub fn test_gc_scratch_trace() -> bool:
	facets no_gc, fuel
	return gc_scratch_replay(GC_LOAN_TRACE)==0

const GC_STAGING_TRACE: Slice[u8]=b"{data}"
pub fn test_gc_staging_trace() -> bool:
	facets no_gc, fuel
	return gc_world_replay(GC_STAGING_TRACE)==0
''')
