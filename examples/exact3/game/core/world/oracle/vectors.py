"""Preserve fixture inputs and answers in order, and count operations."""
from collections import Counter
import json
from pathlib import Path
from struct import unpack_from


def events(buf):
    pos = 0

    def word():
        nonlocal pos
        value, = unpack_from('<I', buf, pos)
        pos += 4
        return value

    def row():
        nonlocal pos
        pos += 8
        present = word()
        assert present in (0, 1)
        pos += 80 * present

    while pos < len(buf):
        at = pos
        op = word()
        if op == 0:
            pos += 8
        elif op == 1:
            row()
            pos += 4
        elif op == 2 or op == 7:
            pos += 12
        elif op == 3:
            n = word()
            pos += 4 + 8*n
        elif op == 4:
            pos += 12
            size = word()
            pos += size + 8
        elif op == 5:
            n = word()
            pos += 4
            for _ in range(n):
                row()
        elif op == 6 or op == 8:
            pos += 4
        else:
            raise ValueError(f'unknown op {op} at {at}')
        yield op, buf[at:pos]
    assert pos == len(buf)


counts = {}
fixtures = []
out = bytearray()
for p in sorted(Path('trace').glob('*.bin')):
    buf = p.read_bytes()
    ops = list(events(buf))
    assert ops[0][0] == 0
    counts[p.stem] = dict(Counter(op for op, _ in ops))
    if p.stem != 'seeded':
        fixtures.append(p.stem)
        fixtures.extend(b.hex() for _, b in ops)
    out.extend(buf)
assert len(counts) == 5 and 'seeded' in counts
Path('staging.bin').write_bytes(out)
Path('staging.json').write_text(json.dumps(counts, indent=2))
Path('staging.txt').write_text('\n'.join(fixtures) + '\n')
print(sum(sum(c.values()) for c in counts.values()), 'Rust events in', len(counts), 'traces')
