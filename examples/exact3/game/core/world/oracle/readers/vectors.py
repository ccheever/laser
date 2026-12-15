"""Losslessly encode seven ordered row observations and the presentation counters."""
import re
import struct
from pathlib import Path

def frame(n, lines):
    rows = bytearray(n)
    for i, bit in [(0, 1), (1, 2), (2, 4), (3, 8), (6, 64)]:
        ids = list(map(int, re.findall(r'\d+', lines[i])))
        assert ids == sorted(set(ids)) and str(ids) == lines[i]
        for x in ids:
            rows[x] |= bit
    marks = re.findall(r'\((\d+), (true|false)\)', lines[4])
    ids = [int(x) for x, _ in marks]
    assert ids == sorted(set(ids))
    assert lines[4] == '[' + ', '.join(f'({x}, {b})' for x, b in marks) + ']'
    for x, b in marks:
        rows[int(x)] |= 48 if b == 'true' else 16
    pages = [0] * 8
    spans = re.findall(r'\((\d+), (\d+)\.\.(\d+)\)', lines[5])
    assert lines[5] == '[' + ', '.join(f'({p}, {a}..{b})' for p, a, b in spans) + ']'
    prev = -1
    for p, a, b in spans:
        p, a, b = map(int, (p, a, b))
        assert prev < p < 4 and 0 <= a < b <= 512
        pages[2*p:2*p+2] = [a, b]
        prev = p
    report = re.fullmatch(r'(\d+) (\d+) PresentReport \{ added: (\d+), changed: (\d+), removed: (\d+), '
                          r'kept: (\d+), scopes_rerun: (\d+), scopes_always: (\d+), '
                          r'outside_changed: false, outside_read: None \}', lines[7])
    return struct.pack('<16I', *map(int, report.groups()), *pages) + rows

lines = Path('readers.txt').read_text().splitlines()
assert len(lines) == 162 * 17
cases = {}
for offset in range(0, len(lines), 17):
    n, h, e, tick, skip, same = map(int, lines[offset].split())
    key = (n, h, e, skip)
    batches = cases.setdefault(key, [])
    assert tick == len(batches)
    a = frame(n, lines[offset+1:offset+9])
    b = frame(n, lines[offset+9:offset+17])
    assert (a == b) == bool(same) == (not skip)
    if skip:
        assert a == cases[n, h, e, 0][0]
    batches.append(b)
assert len(cases) == 6
body = Path('driver.lsrk').read_text()
for (n, h, e, skip), batches in cases.items():
    assert len(batches) == (1 if skip else 40)
    data = struct.pack('<4I', n, h, e, len(batches)) + b''.join(batches)
    Path(f'{n}-{skip}.bin').write_bytes(data)
    if n > 12:
        continue
    raw = ''.join('\\x%02x' % byte for byte in data)
    body += f'''
pub fn test_gc_readers_{n}_{skip}() -> bool:
	facets fuel
	var rows: FixedArray[u32, {n*9+240}]=fixed_new()
	return gc_twin_readers(input: b"{raw}", edit rows: rows.as_mut_slice())=={100 if skip else 0}
'''
Path('readers_tests.lsrk').write_text(body)
