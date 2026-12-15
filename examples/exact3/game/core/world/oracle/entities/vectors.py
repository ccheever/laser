"""Combine the two owners, replaying one world per test under the Pilot limit."""
from pathlib import Path
from struct import pack
from collections import Counter
import json

here = Path(__file__).resolve().parent
world = here.parents[1]
core = world.parent
pages = core/'pages'
parts = [core/'types.lsrk', core/'vendor/game/data/text.lsrk', core/'vendor/game/data/digest.lsrk']
parts += [pages/p for p in (pages/'join').read_text().splitlines()]
order = (world/'join').read_text().splitlines()
parts += [world/n for n in order[:order.index('staged.lsrk')+1]]
parts += [here/'replay.lsrk']
program = '\n'.join(p.read_text() for p in parts)
Path('entities_driver.lsrk').write_text(program)
cases = []
ops = 'begin spawn despawn put save load prune after'.split()
counts = Counter()
for line in Path('entities.txt').read_text().splitlines():
    op, *args = line.split()
    counts[op] += 1
    if op == 'begin':
        cases.append(bytearray())
    cases[-1] += pack('<I', ops.index(op))
    if op in ('save', 'load', 'after'):
        digest, raw = args
        data = bytes.fromhex(raw)
        cases[-1] += pack('<IQ', len(data), int(digest)) + data
    elif op != 'begin':
        cases[-1] += pack('<I' if op == 'prune' else '<III', *map(int, args))
Path('entities.bin').write_bytes(b''.join(cases))
Path('counts.json').write_text(json.dumps(counts, sort_keys=True))
print(counts)
program += (here/'tests.lsrk').read_text()
for i, case in enumerate(cases):
    raw = ''.join('\\x%02x' % byte for byte in case)
    program += f'''
pub fn test_gc_entities_{i}() -> bool:
	facets fuel
	return gc_entities_replay(b"{raw}")==0
'''
Path('entities_test.lsrk').write_text(program)
