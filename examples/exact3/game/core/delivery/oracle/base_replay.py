"""Feed the lead's committed Rust answers to the local base build."""
from pathlib import Path
import struct

rows = Path("oracle/base/samples.txt").read_text().splitlines()
draws = bytearray()
blocks = bytearray()
for line in rows:
    fields = line.split(',')
    if fields[0].isdigit():
        seed, kind, value, tick, index, purpose, draw = fields
        assert (seed, kind, purpose) == ('1', '2', 'growth')
        draws.extend(struct.pack('<BBBIQ', 1, int(value), int(tick), int(index), int(draw)))
    if fields[0] in ('c', 'd'):
        op, src, code, at, result = fields
        data = bytes.fromhex(src)
        expected = bytes.fromhex(result)
        blocks.extend(struct.pack('<BIIII', ord(op), len(data), int(code), int(at), len(expected)))
        blocks.extend(data + expected)
assert len(draws) == 480 * 15 and blocks
for name, data in [('DRAWS', draws), ('BLOCKS', blocks)]:
    value = ''.join(f'\\x{x:02x}' for x in data)
    print(f'const GC_DELIVERY_{name}: Slice[u8]=b"{value}"')
