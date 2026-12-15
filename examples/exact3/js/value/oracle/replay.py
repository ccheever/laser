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
    traces = collections.defaultdict(bytes)
    long_trace = bytearray()
    long_count = 0
    wide_count = 0
    key = 0
    widest = (b'',b'',b'')
    elements = 0
    previous = None
    i = 0
    groups = dict(writer=[], reader=[], shapes=[])
    with (d/'batches.lsrk').open('w') as f:
        for row in records():
            op, a, b, w = row
            if op == 0:
                case = a.decode()
                continue
            if op == 12:
                previous = None
                key += 1
                continue
            counts[op] += 1
            if case=='window-elements': elements+=1
            if op == 7:
                if len(b)>len(widest[1]): widest=(a,b,w)
                if not case.startswith('rows::a_random_sequence'):
                    collision = 'hash_collision' in case
                    if collision:
                        w = w[:-4] + struct.pack('<I',8)
                    traces[case,key,collision] += pack((int(previous == b), a, b, w))
                    previous = b
                else:
                    long_trace.extend(pack((int(previous == b), a, b, w)))
                    previous = b
                    long_count += 1
                selected[op] += 1
                continue
            data = pack(row)
            # Keep large vectors in separate tests. The wide-object chunks
            # are additional sort checks alongside both entire documents.
            if len(data) > 16000:
                if op == 2:
                    groups['shapes'].append(data)
                    selected[op] += 1
                    wide_count += 1
                    # These are flat, sorted or reverse-sorted 50k objects.
                    # Preserve every member and compare with the corresponding
                    # slice of the full Rust answer, in the original key order.
                    parts = a[1:-1].split(b',')
                    expected = w[2:-1].split(b',')
                    assert len(parts) == len(expected) == 50000
                    for lo in range(0,len(parts),250):
                        items = parts[lo:lo+250]
                        start = lo if parts[0]==expected[0] else len(parts)-lo-250
                        chunk = b'{' + b','.join(items) + b'}'
                        result = b'\0{' + b','.join(expected[start:start+250]) + b'}'
                        groups['shapes'].append(pack((op,chunk,b'',result)))
                    continue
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
        assert traces and elements
        a,b,w=widest
        print(f"""
@export_abi
fn test_jv_widest() -> bool:
\tvar rows: Arena[JvRow]=arena_new(0)
\tvar data: Arena[u8]=arena_new(0)
\tlet spec=b"{literal(a)}"
\tlet s=b"{literal(b)}"
\tlet want=b"{literal(w)}"
\tfor j in 0..<2:
\t\tif not jv_cached(spec:, s:, want:, edit rows:, edit data:, again: j!=0, collide: false): return false
\treturn true""",file=f)
        # Keep the small retry trace last for the independent cache mutant.
        entries=sorted(traces.items(),key=lambda item:item[0][0]=='cache-boundaries')
        for (case,num,collision),cache in entries:
            name={'cache-boundaries':'trace','bucket-8':'bucket'}.get(case,str(num))
            flag=str(collision).lower()
            print(f'\n@export_abi\nfn test_jv_cache_{name}() -> bool:\n\treturn jv_sequence(s: b"{literal(cache)}", collide: {flag})==0',file=f)
    # A single call carries every generation and the required hit markers.
    # Stream its literal so the generator only formats a small block at once.
    assert long_count == 800 and wide_count == 2
    with (d/'trace.lsrk').open('w') as f:
        f.write((d/'value.lsrk').read_text())
        f.write('\n@export_abi\nfn test_jv_ordered() -> bool:\n\treturn jv_sequence(s: b"')
        for at in range(0,len(long_trace),65536):
            f.write(literal(long_trace[at:at+65536]))
        f.write('", collide: false)==0\n')
    for group, rows in groups.items():
        with (d/(group+'.lsrk')).open('w') as f:
            f.write((d/'value.lsrk').read_text())
            for j, data in enumerate(rows):
                emit(f, j, data)
    print('available', counts, 'three arms', selected)
    (d/'counts.json').write_text(json.dumps(dict(total=counts, pilot=selected, elements=elements, long_count=long_count, wide_count=wide_count, widest_bytes=len(widest[1]))))
if __name__ == '__main__': generate()
