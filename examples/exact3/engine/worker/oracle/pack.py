"""Compact the stock observer's rows for portable and native replay."""
from pathlib import Path
import struct
import json
import zlib


def rows(path):
    data = path.read_bytes()
    cursor = 0
    while cursor < len(data):
        size = data[cursor]
        cursor += 1
        row = list(struct.unpack_from(f'<{size}Q', data, cursor))
        cursor += 8 * size
        if row[0] == 30:
            panic = row[1]
            if row[2]:
                yield [30, panic] + [0]*8 + [40, row[2]]
            continue
        if row[0] == 31:
            yield [30, panic] + [0]*8 + [40, row[1]]
            continue
        if row[0] == 32:
            row[:2] = [30, panic]
        yield row


def encode(rows):
    output = bytearray()
    for r in rows:
        output.append(len(r))
        for n in r:
            while n >= 128:
                output.append(128 | (n & 127))
                n >>= 7
            output.append(n)
    return output


def traces(directory):
    return {p.name: list(rows(p)) for p in sorted(directory.iterdir())}


def write(data, path):
    path.write_bytes(zlib.compress(json.dumps(data,separators=(',',':')).encode(),9))


def load():
    return json.loads(zlib.decompress(Path('oracle/traces.json.z').read_bytes()))


def size(rows):
    return 54 + 11 * max([1] + [r[14] for r in rows if len(r)==30])


def portable(traces):
    tests = []
    steps = 0
    for name, sequence in traces.items():
        # Bound each Pilot invocation. Native replay also checks the entire
        # captured schedules, including the 1000-round and drain-race runs.
        sequence = sequence[:180]
        literal = ''.join(f'\\x{v:02x}' for v in encode(sequence))
        tests.append(f'''pub fn test_{name.replace("-","_")}() -> bool:
\tfacets no_gc, fuel
\tvar s: FixedArray[u64,{size(sequence)}]=fixed_new()
\treturn ew_replay(data: b"{literal}", edit s: s.as_mut_slice())==0
''')
        steps += len(sequence)
    return '\n'.join(tests), steps


def native(traces, work, run):
    binary = work / 'traces.bin'
    with binary.open('wb') as f:
        for name, seq in traces.items():
            data = encode(seq)
            f.write(struct.pack('<III',len(name),len(data),size(seq)))
            f.write(name.encode())
            f.write(data)
    print(run(work/'compare',binary))
    return sum(map(len,traces.values()))


def chunks(sequence, maximum=700):
    """Restart only from a complete Rust snapshot. Rebuild live slots
    from the accepted payload tags, with no free slots at a checkpoint."""
    from collections import deque
    queue = deque()
    active = [0]*8
    start = 0
    header = []
    snapshot = []
    taken = 0
    for i, r in enumerate(sequence):
        if len(r)!=30:
            continue
        op,status=r[0],r[10]
        if status==35:
            assert r[29]!=6 or len(sequence)<maximum
            queue.append([r[11],5 if op==17 else op,0] + (r[1:8] if op<=4 else [0]*7))
        elif status==39:
            entry = queue.popleft()
            assert r[11]==entry[0]
            active=[entry[1]]+entry[3:]
        elif op==19 and r[11]:
            taken=r[12]
        elif op==20:
            active=[0]*8
        if i+1-start<maximum or i+1==len(sequence):
            continue
        # The long traces have no reserved completions or replacements.
        assert r[15]==0 and len(queue)==r[14] and r[19]==0
        yield snapshot, sequence[start:i+1]
        start=i+1
        n=len(queue)
        header=r[13:29]+[int(n!=0),n,0,n]+sequence[0][2:4]+[taken]+active+[0]
        assert len(header)==32
        snapshot=header+[0]*22
        for k,entry in enumerate(queue,1):
            snapshot.extend([k+1 if k<n else 0]+entry)
    yield snapshot, sequence[start:]


def complete(traces):
    for name, seq in traces.items():
        if len(seq)<=180:
            continue
        for part,(initial,rows) in enumerate(chunks(seq)):
            data=encode(rows)
            literal=''.join(f'\\x{v:02x}' for v in data)
            # The restore fixture contains only raw words observed in Rust.
            start=''.join(f'\\x{v:02x}' for v in struct.pack(f'<{len(initial)}Q',*initial))
            preload=''
            if initial:
                preload=f'\tlet loaded=ew_restore(src: b"{start}", edit s: s.as_mut_slice())\n'
            yield len(rows), f'''pub fn test_full_{name.replace("-","_")}_{part}() -> bool:
\tfacets no_gc, fuel
\tvar s: FixedArray[u64,{max(len(initial),size(rows))}]=fixed_new()
{preload}\treturn ew_replay(data: b"{literal}", edit s: s.as_mut_slice())==0
'''
