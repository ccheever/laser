"""Replay the complete ordered Rust stream, in fuel-bounded laser test functions."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import hashlib
import json
import os
from results import validate
import struct
import subprocess

d = Path(os.environ['d'])
laser = os.environ['LASER']
source = (d/"tests.lsrk").read_bytes() + Path("oracle/batch.lsrk").read_bytes()
data = (d/"cases.bin").read_bytes()
cache = d/"shards"
cache.mkdir(exist_ok=True)
code = [f"\\x{i:02x}" for i in range(256)]
key = hashlib.sha256(Path(laser).read_bytes() + source).digest()


def shards():
    first = at = index = 0
    groups = []
    while at < len(data):
        start = at
        n = 0
        while n < 320 and at - start < 22000 and at < len(data):
            size = struct.unpack_from('<I', data, at + 24)[0]
            at += 28 + size
            assert at <= len(data)
            n += 1
        groups.append((start, at, n))
        if at - first >= 900000 or len(groups) >= 70 or at == len(data):
            yield index, groups
            first = at
            index += 1
            groups = []


def test(task):
    index, groups = task
    path = cache/f"vectors{index}.lsrk"
    receipt = path.with_suffix(".json")
    total = sum(n for _, _, n in groups)
    with path.open('wb') as f:
        f.write(source)
        for start, end, count in groups:
            literal = ''.join(code[b] for b in data[start:end])
            f.write(f'\npub fn test_num_vector_{start}() -> bool:\n\treturn num_batch(data: b"{literal}", count: {count})\n'.encode())
    digest = hashlib.sha256(key + path.read_bytes()).hexdigest()
    if receipt.exists() and os.getenv('NUM_RESUME') == '1':
        record = json.loads(receipt.read_text())
        if record['digest'] == digest and record.get('complete_version') == 2:
            path.unlink()
            return record
    cmd = [laser, "test", str(path), "--target=native64", "--json"]
    result = subprocess.run(cmd, text=True, capture_output=True)
    if result.returncode:
        print(index, result.stdout[:500], result.stderr[:500], flush=True)
        subprocess.run(cmd[:-1], stdout=path.with_suffix('.log').open('w'), stderr=subprocess.STDOUT)
        raise RuntimeError(f"failed {path}")
    report = json.loads(result.stdout)
    assert validate(path, report) == source.count(b'pub fn test_num_') + len(groups)
    record = dict(complete_version=report['test_report_version'], index=index, digest=digest, vectors=total, groups=len(groups), arms=report['arms'])
    receipt.write_text(json.dumps(record))
    path.unlink()
    print(f"shard {index} passed {total} vectors in {report['elapsed_ms']} ms", flush=True)
    return record


if __name__ == "__main__":
    tasks = list(shards())
    print(f"{len(tasks)} shards of {len(data)} bytes", flush=True)
    with ThreadPoolExecutor(max_workers=3) as pool:
        reports = list(pool.map(test, tasks))
    assert all(r["complete_version"] == 2 and r["arms"] == reports[0]["arms"] for r in reports)
    summary = dict(complete_entries=len(reports), shards=len(tasks), vectors=sum(r['vectors'] for r in reports),
                   groups=sum(r['groups'] for r in reports), arms=reports[0]['arms'],
                   sha256=hashlib.sha256(data).hexdigest())
    print(summary)
    (d/'batches.json').write_text(json.dumps(summary))
