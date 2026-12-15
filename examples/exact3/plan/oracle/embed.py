"""Pack the recorded oracle stream into bounded Pilot test functions."""
from pathlib import Path
import struct
import sys

def vectors(part):
    data = Path(part + ".bin").read_bytes()
    i = 0
    while i < len(data):
        if part == "read":
            end = i + 140 + struct.unpack_from("<I", data, i + 4)[0]
        else:
            end = i + (5 if part == "entry" else 4) + struct.unpack_from("<I", data, i)[0]
        assert i < end <= len(data)
        yield data[i:end]
        i = end

def emit(part, block, index):
    text = ''.join(f'\\x{x:02x}' for x in block)
    print(f'pub fn test_plan_{part}_vectors_{index}() -> bool:')
    print('\tfacets no_gc, fuel')
    print(f'\treturn plan_replay_{part}(b"{text}")')

for part in sys.argv[1:]:
    batch = bytearray()
    index = 0
    for v in vectors(part):
        batch.extend(v)
        if len(batch) >= 32000:
            emit(part, batch, index)
            index += 1
            batch.clear()
    if batch:
        emit(part, batch, index)
