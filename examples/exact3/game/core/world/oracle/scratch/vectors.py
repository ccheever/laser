"""Pack interleaved ownership events. Keep one world per Rust Scratches value."""
from collections import Counter
import json
from pathlib import Path
from struct import pack

data = bytearray()
totals = Counter()
traces = {}
for path in sorted(Path('loans').glob('*.txt')):
    worlds = {}
    types = {}
    ops = Counter()
    data.extend(pack('<II', 0, 0))

    def key(name):
        return types.setdefault(name, len(types)+1)

    for line in path.read_text().splitlines():
        world, op, *args = line.split()
        ops[op] += 1
        w = worlds.setdefault(world, len(worlds))
        assert w < 48
        if op == 'begin':
            event = pack('<IIQ', 1, w, int(args[0]))
        elif op == 'take':
            event = pack('<IIIIBBBB', 2, w, key(args[0]), *map(int, args[1:]))
        elif op == 'give':
            event = pack('<IIIIQ', 3, w, *map(int, args))
        else:
            assert op in ('same', 'diff')
            names = args[4].split(',') if op == 'diff' else []
            event = pack('<IIQQQQII', 4, w, *map(int, args[:4]), int(op=='diff'), len(names))
            for name in names:
                event += pack('<I', key(name))
        data.extend(event)
    traces[path.stem] = {'events': ops, 'worlds': len(worlds), 'keys': types}
    totals.update(ops)
assert len(traces) == 10 and totals['diff'] and totals['same']
print(totals, 'bytes', len(data))
Path('loans.bin').write_bytes(data)
Path('loans.json').write_text(json.dumps(traces, indent=2, sort_keys=True) + '\n')
