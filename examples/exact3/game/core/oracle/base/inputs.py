"""Intern identical calls to the pure kernels, preserving each ordered trace."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import random
import struct
import sys

out = Path(sys.argv[1])
rng = random.Random(0x47434C5A)
counts, distinct = Counter(), Counter()
index = {}
traces = []


def intern(row):
    if row not in index:
        index[row] = len(index)
        distinct[chr(row[0])] += 1
    return index[row]


def trace_key(path):
    # Process and thread ids change between runs. Keep each trace intact.
    with path.open('rb') as f:
        return f.readline(), hashlib.sha256(f.read()).digest()


for path in sorted((out / 'trace').glob('*.bin'), key=trace_key):
    with path.open('rb') as f:
        case = f.readline().decode().strip()
        calls = []
        while op := f.read(1):
            assert op in (b'r', b'c', b'd')
            fields = f.read(36 if op == b'r' else 0)
            size = f.read(4)
            n, = struct.unpack('<I', size)
            body = f.read(n)
            assert len(body) == n
            counts[op.decode()] += 1
            calls.append(intern(op + fields + size + body))
        traces.append((case, calls))

assert counts['r'] and counts['c'] and counts['d']
assert any('a_roll_at_a_tick_is_the_roll_that_tick_made' in name for name, calls in traces)
print('fixture traces', len(traces), counts, 'distinct', distinct, flush=True)
fixture = len(index)
(out / 'order.json').write_text(json.dumps(sorted(traces)))
pack = lambda n: struct.pack('<I', n)


def block(op, data):
    return intern(op + pack(len(data)) + bytes(data))


for n in (0, 1, 4, 12, 14, 15, 16, 254, 255, 256, 510, 511, 512, 513,
          514, 519, 520, 525, 526, 527, 535, 536, 537, 538, 768, 1024, 4096,
          65534, 65535, 65536, 65537, 131072):
    block(b'c', bytes(n))
    block(b'c', rng.randbytes(n))
    block(b'c', (b'abc' * n)[:n])

for n in (0, 1, 4, 5, 6, 8, 15, 19, 255, 512, 268435456, 268435457, 4294967295):
    for suffix in (b'', b'\0', b'\x01', b'\x10x', b'\x11a', b'\x10a\x01',
                   b'\x10a\x01\0', b'\x10a\0\0', b'\x10a\x02\0',
                   b'\x1fa\1\0\xff', b'\x1fa\1\0\x00', b'\xf0', b'\xf0\xff'):
        block(b'd', pack(n) + suffix)

for n in range(4):
    block(b'd', bytes(n))
for _ in range(160):
    n = rng.randrange(512, 4096)
    pattern = rng.randbytes(rng.randrange(1, 370))
    data = bytearray((pattern * (1+n//len(pattern)))[:n])
    for _ in range(rng.randrange(1, 60)):
        data[rng.randrange(n)] = rng.randrange(256)
    block(b'c', data)
    block(b'd', pack(rng.randrange(512)) + rng.randbytes(rng.randrange(64)))

with (out / 'inputs.bin').open('wb') as f:
    for row in index:
        f.write(row)
stats = dict(threads=len(traces), calls=counts, fixture_unique=fixture,
             unique=distinct, extra=len(index)-fixture)
print(stats, 'bytes', (out / 'inputs.bin').stat().st_size)
(out / 'inputs.json').write_text(json.dumps(stats))
