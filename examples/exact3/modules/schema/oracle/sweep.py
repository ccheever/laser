"""Reuse update-5 samples only for unchanged files and their fixed tests."""
from collections import defaultdict
import hashlib, json, re
from pathlib import Path


def fingerprints(sources, vectors, replay, limits):
    by_job = defaultdict(hashlib.sha256)
    for row in vectors:
        # The test number can change when an unrelated entry gains vectors.
        by_job[row[0]].update(replay(0, row).encode())
    boundaries = dict(re.findall(r'(?ms)^pub fn test_ms_limit_(\w+)\(\).*?\n(.*?)(?=\n\n|\Z)', limits))
    result = {}
    for file, source in sources.items():
        h = hashlib.sha256(source)
        for name in re.findall(rb'(?m)^pub fn ms_(\w+)\(', source):
            h.update(by_job[name.decode()].digest())
        h.update(boundaries.get(Path(file).stem, '').encode())
        result[file] = h.hexdigest()
    return result


def plan(paths, vectors, replay, limits):
    files = {p: Path(p).read_bytes() for p in paths if not p.startswith('vendor/')}
    keys = fingerprints(files, vectors, replay, limits)
    archive = json.loads(Path('oracle/sweep-91ed8193.json').read_text())
    cached, no_candidates, changed = {}, [], []
    for path in sorted(files):
        if keys[path] != archive['fingerprints'].get(path):
            changed.append(path)
        elif path in archive['refused']:
            sample = archive['refused'][path]
            assert sample['failed'] > 0
            cached[path] = sample
        else:
            assert path in archive['no_candidates']
            no_candidates.append(path)
    return changed, cached, no_candidates, archive['compiler_pin']
