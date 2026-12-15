"""Preserve the witnessed order within each Rust test, including failed hooks."""
from pathlib import Path
from struct import unpack, pack
import json

rows = {}
trace = bytearray()
fixtures = []
for p in sorted(Path('resources').glob('*.bin')):
    data = p.read_bytes()
    words = unpack(f'<{len(data)//8}Q', data)
    trace.extend(pack('<Q', 14))
    trace.extend(data)
    count = pos = 0
    while pos < len(words):
        op = words[pos]
        size = 6 if op < 10 else {10: 10, 11: 2, 12: 2, 13: 4}[op]
        if op == 12:
            size += words[pos+1]
        if op in (10, 11, 12):
            fixtures.append(p.stem + ' ' + ' '.join(map(str, words[pos:pos+size])))
        pos += size
        count += 1
    assert pos == len(words)
    rows[p.stem] = count
assert len(rows) == 5 and rows['rates'] == 15 and rows['seeded_resource_transactions'] == 12*81
Path('boundary.txt').write_text('\n'.join(fixtures) + '\n')
Path('resources.bin').write_bytes(trace)
Path('resources.json').write_text(json.dumps(rows, indent=2, sort_keys=True) + '\n')
print(sum(rows.values()), 'clock, hook and resource operations')
