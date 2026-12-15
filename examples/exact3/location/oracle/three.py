"""Generate three-arm tests from the exact records used by the external drivers."""
import collections
import os
from pathlib import Path
import struct
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

s = Path(os.environ['S'])


def vectors():
    with open(s/'vectors.bin', 'rb') as f:
        while header := f.read(12):
            op, status, code = struct.unpack('<III', header)
            fields = []
            for _ in range(5):
                size, = struct.unpack('<I', f.read(4))
                field = f.read(size)
                if len(field) != size:
                    raise ValueError('truncated vector')
                fields.append(field)
            yield op, status, code, *fields


def literal(data):
    return 'b"'+''.join(chr(x) if 32 <= x < 127 and x not in (34, 92)
                         else f'\\x{x:02x}' for x in data)+'"'


def run(data, batch, mode):
    url = mode == 'url'
    source = s/f'{"url" if url else "replay"}_{batch}.lsrk'
    usage = (s/'usage.bin').read_bytes()
    # Short URL calls can share a fixed array. loc_run resets its header on every
    # call. Each mismatch returns its one-based corpus position, including None.
    group = 8 if url else 1
    with open(source, 'w') as f:
        f.write((s/'location.lsrk').read_text().replace('pub fn test_loc_', 'fn loc_historical_'))
        for j in range(0, len(data), group):
            chunk = data[j:j+group]
            words = max(struct.unpack_from('<I', usage, 4*i)[0] for i, _ in chunk)+8
            if words > 1048576:
                raise ValueError(f'vector group {chunk[0][0]} needs {words} words')
            f.write(f'\npub fn test_loc_vector_{chunk[0][0]}() -> u32:\n  facets no_gc, fuel\n')
            f.write(f'  var mem: FixedArray[u32, {words}]=fixed_new()\n')
            for i, (op, status, code, raw, key, cfg, want, fix) in chunk:
                f.write(f'  if loc_compare(edit a: mem.as_mut_slice(), op: {op}, status: {status}, '
                        f'code: {code}, raw: {literal(raw)}, key: {literal(key)}, config: {literal(cfg)}, '
                        f'want: {literal(want)}, fix: {literal(fix)})!=0: return {i+1}\n')
            f.write('  return 0\n')
    subprocess.run([os.environ['LASER'], 'test', source, '--target=native64'], check=True)


def batches(mode):
    sample = collections.Counter()
    data = []
    # Keep the previous sample intact and add the audit probes separately.
    boundary = int((s/'round2-count').read_text())
    end = int((s/'round3-count').read_text())
    for i, v in enumerate(vectors()):
        op, _, code, raw, *_ = v
        if mode in ('sample', 'focused'):
            if len(raw) > 200:
                continue
            bucket = (op, code) if op in (6, 7, 11, 12, 13, 16, 23) else (op, 0)
            if i < boundary and mode == 'focused':
                # All direct ABI and rewrite cases, every short storage and
                # projection probe, and the first URL of each declaration set.
                if op in (25,27,28) and (i//3)%23 != 0:
                    continue
            elif mode != 'focused' or i >= end:
                if sample[bucket] and (mode == 'sample' or op not in (11,12,14,23,24,27,29,31,33,34,35,36,44,45,49)):
                    continue
                sample[bucket] += 1
        elif mode == 'url':
            if op > 10:
                continue
        elif mode != 'all' and op not in map(int, mode.split(',')):
            continue
        data.append((i, v))
        if len(data) == (1024 if mode == 'url' else 128):
            yield data
            data = []
    if data:
        yield data


def main(mode):
    total = 0
    # Limit concurrency to two independent compilations, even on large hosts.
    workers = 2 if mode in ('url', 'focused') else 1
    with ThreadPoolExecutor(max_workers=workers) as pool:
        pending = collections.deque()
        for data in batches(mode):
            pending.append(pool.submit(run, data, total, mode))
            total += len(data)
            if len(pending) == workers:
                pending.popleft().result()
        for job in pending:
            job.result()
    print('three-arm vectors', total, mode)


if __name__ == '__main__':
    main(sys.argv[1] if len(sys.argv) > 1 else 'sample')
