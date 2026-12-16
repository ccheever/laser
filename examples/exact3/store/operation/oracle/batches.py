"""Partition the complete corpus at frame boundaries for Pilot's per-test fuel."""
from collections import deque
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import subprocess

s = Path(os.environ['S'])
esc = [f'\\x{x:02x}' for x in range(256)]


def frames(path):
    raw = path.read_bytes()
    i = 0
    while i < len(raw):
        start = i
        parts = (2, 8)[raw[i]]
        i += 1
        for _ in range(parts):
            i += 2 + int.from_bytes(raw[i:i+2], 'little')
        assert i <= len(raw)
        yield raw[start:i]


def batches():
    batch = []
    size = 0
    for path in sorted((s/'vectors').iterdir()):
        for frame in frames(path):
            if size + len(frame) > 12000000:
                yield batch
                batch = []
                size = 0
            batch.append(frame)
            size += len(frame)
    if batch:
        yield batch


def source(batch):
    part = bytearray()
    for frame in batch:
        if part and len(part) + len(frame) > 10000:
            yield ''.join(map(esc.__getitem__, part))
            part.clear()
        part.extend(frame)
    if part:
        yield ''.join(map(esc.__getitem__, part))


def run(index, batch):
    path = s/f'batch{index}.lsrk'
    with path.open('w') as out:
        out.write((s/'op.lsrk').read_text())
        for i, data in enumerate(source(batch)):
            print(f'pub fn test_op_chunk_{i}() -> bool:\n\tfacets no_gc, fuel\n'
                  f'\treturn op_frames(src: b"{data}")', file=out)
    result = subprocess.run([os.environ['LASER'], 'test', str(path), '--native-timeout-ms', '3600000', '--json'],
                            text=True, capture_output=True)
    print(index, len(batch), result.stdout.strip(), flush=True)
    if result.returncode:
        raise RuntimeError(f'{path}: {result.stderr[:500]}')
    path.unlink()


if __name__ == '__main__':
    jobs = int(os.environ.get('OP_JOBS', '2'))
    work = deque()
    with ThreadPoolExecutor(max_workers=jobs) as pool:
        for i, batch in enumerate(batches()):
            work.append(pool.submit(run, i, batch))
            if len(work) >= jobs:
                work.popleft().result()
        for job in work:
            job.result()
