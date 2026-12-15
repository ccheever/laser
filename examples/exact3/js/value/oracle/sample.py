"""Freeze a bounded cross-section of the pinned oracle for isolated faults."""
from collections import Counter
import gzip
from pathlib import Path
import struct
import sys
from replay import pack, records

def sample():
    seen = Counter()
    batch = bytearray()
    traces = bytearray()
    trace = bytearray()
    collision = False
    previous = None
    count = 0
    for op, a, b, w in records():
        if op != 7 and trace:
            traces.extend(pack((7, bytes([collision]), trace, b'')))
            trace.clear()
            previous = None
        if op == 0:
            case = a.decode()
            continue
        if op == 12:
            continue
        seen[case, op] += 1
        if op == 7:
            if case.startswith('rows::a_random_sequence'):
                continue
            collision = 'hash_collision' in case
            if collision:
                w = w[:-4] + struct.pack('<I', 8)
            trace.extend(pack((int(previous == b), a, b, w)))
            previous = b
        else:
            i = seen[case, op]
            if (op in (1, 2, 3) or case == 'window-elements') and i > 400 and i % 251:
                continue
            if len(a)+len(b)+len(w) > 65000:
                continue
            batch.extend(pack((op,a,b,w)))
        count += 1
    assert not trace and traces and batch
    print(count, 'sampled calls')
    return batch + traces

if __name__ == '__main__':
    expected = Path(__file__).with_name('vectors.gz')
    data = sample()
    if sys.argv[1:] == ['--freeze']:
        expected.write_bytes(gzip.compress(bytes(data),mtime=0))
    else:
        assert gzip.decompress(expected.read_bytes()) == data
