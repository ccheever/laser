"""Emit compact groups for laser test. Native replay also takes individual large traces."""
from vectors import records, d
import collections
import json
import struct

def pack(row):
    op, *args = row
    return bytes([op]) + b''.join(struct.pack('<I', len(s)) + s for s in args)

def literal(raw):
    return ''.join(chr(x) if 32 <= x < 127 and x not in (34, 92) else f'\\x{x:02x}' for x in raw)

def emit(f, i, raw):
    print(f'\n@export_abi\nfn test_jv_batch_{i}() -> bool:\n\treturn jv_batch(b"{literal(raw)}")', file=f)

def generate():
    selected = collections.Counter()
    counts = collections.Counter()
    case = ''
    raw = b''
    cache = b''
    previous = None
    i = 0
    groups = dict(writer=[], reader=[], shapes=[])
    with (d/'batches.lsrk').open('w') as f:
        for row in records():
            op, a, b, w = row
            if op == 0:
                case = a.decode()
                continue
            if op == 12: continue
            counts[op] += 1
            if op == 7:
                if case == 'cache-boundaries':
                    cache += pack((int(previous == b), a, b, w))
                    previous = b
                    selected[op] += 1
                continue
            data = pack(row)
            # Very large arenas are copied on Pilot calls. Keep entire
            # indivisible operations together on the two native runs.
            if len(data) > 16000:
                if op == 2: continue
                group = 'writer' if op == 8 else 'reader' if op in (4, 5, 9, 15) else 'shapes'
                groups[group].append(data)
                selected[op] += 1
                continue
            if len(raw) + len(data) > 16000:
                emit(f, i, raw)
                i += 1
                raw = b''
            raw += data
            selected[op] += 1
        if raw: emit(f, i, raw)
        assert cache
        print(f'\n@export_abi\nfn test_jv_cache_trace() -> bool:\n\treturn jv_sequence(s: b"{literal(cache)}", collide: false)==0',file=f)
    for group, rows in groups.items():
        with (d/(group+'.lsrk')).open('w') as f:
            f.write((d/'value.lsrk').read_text())
            for j, data in enumerate(rows):
                emit(f, j, data)
    print('available', counts, 'three arms', selected)
    (d/'counts.json').write_text(json.dumps(dict(total=counts, pilot=selected)))
if __name__ == '__main__': generate()
