"""Write the committed vectors: every distinct harvested numbered case up to
64 KiB, every native image, head, log-end and named-directory case the harvest and
the generator wrote, with the answers the Rust reader gave. oracle/replay.rs
replays them against the K library with no Rust tree present.

Usage: collect.py OUT.bin.gz  (reads $S/harvest and $S/generated)
"""
import gzip, hashlib, os, struct, sys
from pathlib import Path

s = Path(os.environ['S'])
out = bytearray()
counts = {}


def u32(v): return struct.pack('<I', v)
def u64(v): return struct.pack('<Q', v)


def add(kind, record):
    counts[kind] = counts.get(kind, 0) + 1
    out.extend(record)


seen = set()
for path, name in [(s / 'harvest/reader.bin', 'numbered'), (s / 'generated/numbered.bin', 'generated numbered'),
                   (s / 'generated/cases.bin', 'mutation cases')]:
    if not path.exists():
        continue
    with open(path, 'rb') as f:
        while h := f.read(16):
            d, n, c, m = struct.unpack('<4I', h)
            rest = f.read(4 * d + n + m)
            key = hashlib.sha256(h + rest).digest()
            if key in seen or n + m > 65536:
                continue
            seen.add(key)
            add(name, b'\x01' + h + rest)


def sizes(f): return list(map(int, f.readline().split()))


def images(path, name):
    with open(path, 'rb') as f:
        while row := sizes(f):
            mode, code, calls, n, length, count = row
            selector = f.read(64)
            answer = f.read(n)
            prior = f.read(length)
            files = b''
            for _ in range(count):
                m, z = sizes(f)
                files += u32(m) + u32(z) + f.read(m) + f.read(z)
            add(name, b'\x02' + b''.join(map(u32, row)) + selector + answer + prior + files)


images(s / 'harvest/images.bin', 'harvested images')
if (s / 'generated/images.bin').exists():
    images(s / 'generated/images.bin', 'generated images')

# Named directories, as image cases of mode 2 (sr_directory): no selector,
# no prior slots.
if (s / 'generated/named.bin').exists():
    with open(s / 'generated/named.bin', 'rb') as f:
        while h := f.read(12):
            code, m, count = struct.unpack('<3I', h)
            files = b''
            for _ in range(count):
                a, z = struct.unpack('<2I', f.read(8))
                files += u32(a) + u32(z) + f.read(a) + f.read(z)
            add('named directories', b'\x02' + b''.join(map(u32, [2, code, 1, m, 0, count])) + bytes(64) + f.read(m) + files)

STORE = 0x0707070707070707
with open(s / 'harvest/chain.bin', 'rb') as f:
    sel = b''
    while h := f.read(9):
        tag, n, m = struct.unpack('<BII', h)
        b = f.read(n)
        a = struct.unpack('<%dQ' % m, f.read(8 * m))
        if tag == 0:
            sel = b
        elif tag == 1:
            want = list(a) + [0] * (16 - len(a))
            add('heads', b'\x03' + u32(len(sel)) + sel + u32(len(b)) + b + bytes([1 if m else 0]) + b''.join(map(u64, want)))
        elif tag == 2:
            files = u32(1) + u32(len(b)) + b'0' + b
            add('chain images', b'\x02' + b''.join(map(u32, [0, a[0], 0, 0, 0, 1])) + sel + files)
        else:
            frm = 4096
            if tag == 5:
                frm, a = a[0], a[1:]
            if tag == 4:
                kind, status, end, clean, view = 2, 0, 0, 0, bytes(a)
            elif len(a) == 3:
                kind, status, end, clean, view = 1, a[0], a[1], a[2], b''
            else:
                kind, status, end, clean, view = 0, a[0], 0, 0, b''
            add('log ends', b'\x04' + u64(STORE) + u64(STORE) + u64(9) + u64(frm) + u32(len(b)) + b
                + u32(kind) + u32(status) + u64(end) + u64(clean) + u32(len(view)) + view)

Path(sys.argv[1]).write_bytes(gzip.compress(bytes(out), mtime=0))
print(sum(counts.values()), 'vectors collected', counts)
