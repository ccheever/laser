"""Combine the production sources and a separate test-only replay driver."""
from pathlib import Path
import sys

w = Path(__file__).resolve().parents[1]
g = w.parent
sys.path.insert(0, str(g/'oracle'))
from shared import joined, with_meter
sys.path.insert(0, str(g/'oracle/base'))
from wire_provider import source as wire_helpers
pieces = [g / 'types.lsrk'] + [w / line for line in (w / 'join').read_text().splitlines()]
base = ''.join((g / line).read_text() for line in (g/'base/join').read_text().splitlines())
# The common LZ adapter uses Delivery's bounded first decode loan.
# Include it exactly once in this standalone library.
base += (g / 'delivery/loan.lsrk').read_text()
Path('gc.lsrk').write_text(base)
shared = ''.join((g / p).read_text() for p in (g / 'base/data.join').read_text().splitlines()) + wire_helpers(g, False) + joined(meter=True, wire=True)
store = w / 'vendor/game/store/types.lsrk'
assert pieces.count(store) == 1
production = (with_meter(p.read_text()) if p == store else p.read_text() for p in pieces[1:])
Path('joined.lsrk').write_text(base + shared + '\n'.join(production))
first = pieces[:pieces.index(w / 'resources.lsrk')]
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
