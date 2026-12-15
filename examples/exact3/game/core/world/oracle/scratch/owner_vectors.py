"""Partition the original ten interleaved scratch traces by Rust storage instance."""
from pathlib import Path
from struct import pack

payload = bytearray()
events = 0
worlds = 0
for path in sorted(Path('../loans').glob('*.txt')):
    streams = {}
    types = {}
    for line in path.read_text().splitlines():
        world, op, *args = line.split()
        wire = streams.setdefault(world, bytearray())
        slots = types.setdefault(world, {})
        events += 1
        if op == 'begin':
            wire.extend(pack('<BQ', 1, int(args[0])))
        elif op == 'take':
            name, *flags = args
            assert slots.setdefault(name, len(slots)) == int(flags[0]) < 3
            wire.extend(pack('<BBBBBB', 2, *map(int, flags)))
        elif op == 'give':
            wire.extend(pack('<BBBQ', 3, *map(int, args)))
        else:
            assert op in ('same','diff')
            names = args[4].split(',') if op == 'diff' else []
            wire.extend(pack('<BQQQQBB', 4, *map(int, args[:4]), int(op=='diff'), len(names)))
            wire.extend(slots[name] for name in names)
    for stream in streams.values():
        worlds += 1
        payload.extend(pack('<I', len(stream)))
        payload.extend(stream)
assert events == 989
Path('trace.bin').write_bytes(payload)
print(f'Packed {events} events in {worlds} scratch histories, {len(payload)} bytes')
