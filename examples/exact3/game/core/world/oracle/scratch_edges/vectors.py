"""Use History's closed provider set, plus World and the real save codec."""
from pathlib import Path
from struct import pack
import sys

here = Path(__file__).resolve().parent
core = here.parents[2]
sys.path.insert(0, str(core/'history/oracle'))
from join import production, read

extra = read([core / (name + '.lsrk') for name in [
    'saves/head', 'saves/parse', 'saves/write',
    'world/vendor/game/store/types', 'world/vendor/game/store/query/dense',
    'world/vendor/game/store/store/allocator', 'world/dense/geometry', 'world/dense/twins',
    'world/scratch', 'world/oracle/checkpoints/wire', 'world/oracle/scratch_restore/schema',
    'world/oracle/scratch_edges/frame', 'world/oracle/scratch_edges/replay',
]])
src = production(core, core/'history', extra)
Path('driver.lsrk').write_text(src)
rows = Path('edges.txt').read_text().splitlines()
trace = b''.join(pack('<IIQ', *map(int, row.split())) for row in rows)
data = pack('<I', len(trace)) + trace + Path('edge-0').read_bytes()
Path('edges.bin').write_bytes(data)
raw = ''.join('\\x%02x' % byte for byte in data)
Path('edges_tests.lsrk').write_text(src + f'''
pub fn test_gc_scratch_edges() -> bool:
	return gc_scratch_edges(b"{raw}")==0
''')
