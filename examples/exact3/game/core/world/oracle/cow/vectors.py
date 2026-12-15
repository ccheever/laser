"""One ordered stream per Sim. The main 512-row reset follows its own step."""
from pathlib import Path
import json
import struct
lines = Path('cow.txt').read_text().splitlines()
runs = []
for i in range(0, len(lines), 5):
    action, n, rows, held, digest = lines[i].split()
    identity = tuple(map(int, (n, rows, held)))
    if action == 'step':
        runs.append((identity, []))
    # Three Sims in the first test stay alive together.
    run = next(events for key, events in reversed(runs) if key == identity)
    code = ['step', 'again', 'reset', 'restored'].index(action)
    encoded = struct.pack('<IQ', code, int(digest))
    for j, name in enumerate(('Hot','Cold','Rare','Mover')):
        kind, *stats = lines[i+j+1].split()
        assert kind == 'llp1183_020.'+name and len(stats) == 12
        encoded += struct.pack('<4I4Q2IQI', *map(int, stats))
    assert len(encoded) == 284
    run.append(encoded)
full = bytearray()
small = []
large = []
for (n, rows, held), events in runs:
    record = struct.pack('<IIII', n, rows, held, len(events)) + b''.join(events)
    full.extend(record)
    batch = small if n <= 65 else large
    batch.append((n, rows, len(events), record))
Path('cow.bin').write_bytes(full)
Path('counts.json').write_text(json.dumps({
    'large_worlds': len(large), 'large_snapshots': sum(n for _, _, n, _ in large),
    'worlds': len(runs), 'snapshots': sum(len(events) for _, events in runs),
    'small_worlds': len(small), 'small_snapshots': sum(n for _, _, n, _ in small),
}))
def suite(batch, extra=''):
    tests = Path('driver.lsrk').read_text() + extra
    for i, (n, rows, _, record) in enumerate(batch):
        payload = ''.join('\\x%02x' % byte for byte in record)
        tests += f'''
pub fn test_gc_cow_{i}() -> bool:
	var storage: FixedArray[u32, {20*n + (n+rows-1)//rows + 1}]=fixed_new()
	let memory=storage.as_mut_slice()
	return gc_cow_replay(edit memory:, input: b"{payload}")==0
'''
    return tests


Path('tests.lsrk').write_text(suite(small, Path(__file__).with_name('private.lsrk').read_text()))
Path('large.lsrk').write_text(suite(large))
