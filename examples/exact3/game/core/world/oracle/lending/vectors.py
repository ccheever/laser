from pathlib import Path
from struct import unpack_from
import json

rows = {}
traces = bytearray()
fixtures = []
for p in sorted(Path('lending').glob('*.bin')):
    buf = p.read_bytes()
    traces.extend(buf)
    i = count = 0
    while i < len(buf):
        op, n = unpack_from('<II', buf, i)
        assert op < 3 and 2 <= n <= 16
        i += 8 + n*16
        count += 1
    assert i == len(buf)
    rows[p.stem] = count
    if p.stem != 'seeded':
        fixtures.append(p.stem + ' ' + buf.hex())
assert len(rows) == 4 and rows['seeded'] == 36 and sum(rows.values()) == 39
Path('lending.bin').write_bytes(traces)
Path('lending.txt').write_text('\n'.join(fixtures) + '\n')
Path('lending.json').write_text(json.dumps(rows, sort_keys=True))
