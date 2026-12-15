"""Extract the complete Garden traces and small codec examples from Rust."""
import json
from pathlib import Path
import struct


def samples():
    traces = [(name, ids) for name, ids in json.loads(Path('order.json').read_text())
              if name.startswith('roll_at::')]
    assert len(traces) == 2 and all(len(ids) == 240 for _, ids in traces)
    wanted = {i for _, ids in traces for i in ids}
    rows, blocks = {}, set()
    buf = Path('vectors.bin').read_bytes()
    pos = index = 0
    while pos < len(buf):
        if buf[pos] == 114:
            seed, kind, value, tick, i, n = struct.unpack_from('<QQQQII', buf, pos+1)
            if index in wanted:
                purpose = buf[pos+41:pos+41+n].decode()
                draw, = struct.unpack_from('<Q', buf, pos+41+n)
                rows[index] = (seed, kind, value, tick, i, purpose, draw)
            pos += 49+n
        else:
            op, n, status, at, size = struct.unpack_from('<BIIII', buf, pos)
            end = pos+17+n+size
            data = buf[pos+17:pos+17+n]
            if (op == 99 and n == 512 and data == bytes(n)) or (op == 100 and n <= 8):
                blocks.add((chr(op), data.hex(), status, at, buf[pos+17+n:end].hex()))
            pos = end
            if op == 99 and status == 0:
                # The recorder also decodes every compressed result. This
                # extra check has no entry in the original call index.
                assert buf[pos] == 100
                pos += 17+size+n
        index += 1
    assert wanted == set(rows) and blocks
    lines = []
    for name, ids in traces:
        lines.extend([name, 'seed,kind,value,tick,index,purpose,draw'])
        lines.extend(','.join(map(str, rows[i])) for i in ids)
    lines.append('operation,input_hex,status,error_at,output_hex')
    lines.extend(','.join(map(str, row)) for row in sorted(blocks))
    return '\n'.join(lines) + '\n'
