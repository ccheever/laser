"""Freeze a deterministic cross-section for kmutate, with Rust-free replay."""
from pathlib import Path
from collections import Counter
import gzip
import struct
import sys
from three import vectors

path = Path('oracle/mutation-vectors.gz')


def encode(v):
    return struct.pack('<III', *v[:3])+b''.join(struct.pack('<I', len(x))+x for x in v[3:])


def subset():
    counts = Counter()
    for i, v in enumerate(vectors()):
        op, status, code, raw, key, cfg, want, fix = v
        # Preserve distinct diagnoses, every small operation family, the table
        # matrix, and representatives throughout the large property suites.
        counts[op, code, fix] += 1
        if len(raw)+len(cfg)>8192:
            continue  # the separate full replay exercises large workspace requests
        if (i < 1680 or counts[op, code, fix] <= 12 or i % 131 == 0 or
                op in (11,12,14,23,24,29,30,31,33,34,35,36,44,45,46,47,48,49,56,72) or
                (op <= 10 and (len(raw) <= 5 or i >= 24385)) or
                len(raw) >= 1024):
            yield encode(v)


if __name__ == '__main__':
    data = list(subset())
    blob = b''.join(data)
    if sys.argv[1:] == ['write']:
        path.write_bytes(gzip.compress(blob, compresslevel=6, mtime=0))
    elif gzip.decompress(path.read_bytes()) != blob:
        sys.exit('Committed mutation vectors differ from Rust harvest')
    print(len(data), 'committed mutation vectors')
