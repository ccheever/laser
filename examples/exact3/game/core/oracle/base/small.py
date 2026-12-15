"""A small Rust vector subset for single-source mutation trials."""
from pathlib import Path
import struct

data = Path('vectors.bin').read_bytes()
pos = 0
selected = bytearray()
packed = set()
bad = set()
while pos < len(data):
    if data[pos] == 114:
        pos += 49 + struct.unpack_from('<I', data, pos + 37)[0]
        continue
    n, status, at, size = struct.unpack_from('<IIII', data, pos + 1)
    end = pos + 17 + n + size
    if data[pos] == 99 and n == 512:
        selected.extend(data[pos:end])
        if size:
            packed.add(data[pos+17+n:end])
    elif data[pos] == 100:
        if data[pos+17:pos+17+n] in packed:
            selected.extend(data[pos:end])
        if status == 2 and n < 20 and at not in bad:
            selected.extend(data[pos:end])
            bad.add(at)
    pos = end
assert packed and len(bad) >= 3
with Path('tests.lsrk').open('a') as f:
    f.write('\nconst GC_SMALL: Slice[u8]=b"' + ''.join(f'\\x{x:02x}' for x in selected) + '"\n')
    f.write('''pub fn test_gc_replay_small() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8, 512]=fixed_new()
	return gc_replay_blocks(data: GC_SMALL, edit dst: dst.as_mut_slice())
''')
