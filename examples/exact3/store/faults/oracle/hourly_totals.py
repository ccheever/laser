"""Check the printed totals from the unmodified long search against Rust."""
import os
from pathlib import Path
import re
import struct

root = Path(os.environ['S'])
expected = [0] * 8
scripts = 0
with (root / 'observed.bin').open('rb') as stream:
    stream.seek((root / 'observed-active.bin').stat().st_size)

    def field():
        length, = struct.unpack('<I', stream.read(4))
        data = stream.read(length)
        assert len(data) == length
        return data

    while tag := stream.read(1):
        counters, totals = field(), field()
        if tag == b'\x01':
            scripts += 1
            for i, count in enumerate(struct.unpack('<8Q', counters)):
                expected[i] += count

log = (root / 'hourly-result').read_text()
row, = [line for line in log.splitlines() if 'passing log over' in line]
actual = [int(v) for pair in re.findall(r'\((\d+), (\d+)\)', row) for v in pair]
assert scripts == 66 and expected == actual, (scripts, expected, actual)
print('8 hourly counters across', scripts, 'cases matched', actual)
