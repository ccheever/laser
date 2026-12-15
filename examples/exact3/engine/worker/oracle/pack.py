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
    return 32 + 11 * max([1] + [r[14] for r in rows if len(r)==30])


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
