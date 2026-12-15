"""Pack complete slot snapshots and the ordered list retained by each Rust call."""
from collections import Counter
from pathlib import Path
from struct import pack
import json

trace = bytearray()
counts = Counter()


def put(*values):
    trace.extend(pack('<' + 'Q'*len(values), *values))


def records(path):
    for line in Path(path).read_text().splitlines():
        op, *fields = line.split()
        yield op, tuple(map(int, fields))


for path in ('restore.txt', 'restore-seed.txt'):
    stream = records(path)
    for op, fields in stream:
        counts[op] += 1
        if op == 'capture':
            assert len(fields) == 5
            put(1, *fields)
            continue
        assert op == 'restore'
        slots, revision, skip = fields
        counts['slots'] += slots
        counts['fault'] += skip
        put(2, slots, revision, skip)
        for _ in range(slots):
            kind, row = next(stream)
            assert kind == 'slot' and len(row) == 12
            put(*row)
        kind, retired = next(stream)
        assert kind == 'replaced' and retired[0] == len(retired)-1 <= slots
        counts['replaced'] += retired[0]
        put(*retired)

print(dict(counts))
Path('restore-counts.json').write_text(json.dumps(counts, sort_keys=True)+'\n')
Path('restore.bin').write_bytes(trace)
