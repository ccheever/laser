from collections import Counter
import json
from pathlib import Path
from struct import pack

here = Path(__file__).resolve().parent
names = 'done tick open clear_opened load clear_loaded step_loaded step_opened step_kept kept loaded opened mismatch drop_loaded drop_opened start'.split()
counts = Counter()
data = bytearray()
for line in Path('proof.txt').read_text().splitlines():
    event, *args = line.split()
    counts[event] += 1
    assert len(args) == int(event in ('tick', 'kept', 'loaded', 'opened', 'start'))
    data += pack('<IQ', names.index(event), int(args[0]) if args else 0)
print(counts)
Path('proof.bin').write_bytes(data)
Path('proof-counts.json').write_text(json.dumps(counts, sort_keys=True))
source = ''.join((here.parents[1]/name).read_text() for name in ['scratch.lsrk', 'proof.lsrk'])
driver = source + (here/'replay.lsrk').read_text()
Path('proof_driver.lsrk').write_text(driver)
encoded = ''.join('\\x%02x' % byte for byte in data)
Path('proof_test.lsrk').write_text(driver + (here/'tests.lsrk').read_text() + f'''
pub fn test_gc_proof_trace() -> bool:
	facets no_gc, fuel
	return gc_proof_replay(b"{encoded}")==0
''')

world = here.parents[1]
common = ''.join((world / (name + '.lsrk')).read_text() for name in [
    '../vendor/game/data/text', '../vendor/game/data/digest',
    'vendor/game/store/types', 'vendor/game/store/query/dense', 'vendor/game/store/store/allocator',
    'dense/geometry', 'dense/twins', 'dense/digest',
])
games = common + source + (here/'games.lsrk').read_text()
Path('games_driver.lsrk').write_text(games)
Path('games_test.lsrk').write_text(games + f'''
pub fn test_gc_proof_games() -> bool:
	return gc_proof_games(b"{encoded}")==0
''')
