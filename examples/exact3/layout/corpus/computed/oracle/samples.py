"""Audit the sample ledger independently of the gate's live fault injections."""
from pathlib import Path
import hashlib
import json
import os

from group import production
from linked import imports

root = Path('computed')
oracle = root / 'oracle'


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def drivers():
    paths = [oracle / f for f in ('sweep.sh', 'mutant.py', 'run.py', 'source.py', 'linked.py')]
    paths += [Path('oracle', f) for f in ('group.py', 'check.py', 'wasm.js', 'wasm-cc.sh')]
    return {str(p): digest(p) for p in paths}


def audit():
    samples = json.loads((oracle / 'mutation-runs.json').read_text())
    lines = (oracle / 'mutation-sample.tsv').read_text().splitlines()[1:]
    assert set(samples) == {p.name for p in root.glob('*.lsrk')}
    counts = dict.fromkeys(samples, 0)
    for row in lines:
        name, number, _, _, _, result, _, code = row.split('\t', 7)
        assert result in ('refused', 'SURVIVED'), row
        assert (root / name).read_text().splitlines()[int(number)-1].strip() == code, row
        counts[name] += 1
    assert all(counts.values()), counts
    joined = hashlib.sha256((imports()+production('computed')).encode()).hexdigest()
    tests = digest(oracle / 'replay.lsrk')
    vectors = digest(oracle / 'cases.jsonl.xz')
    scripts = drivers()
    historical = []
    for name, run in samples.items():
        assert run['source'] == digest(root / name), name
        assert run['vectors'] == vectors, name
        if (run['compiler'] != os.environ['K_PIN'] or run['joined'] != joined or
                run['tests_at_row_gate'] != tests or run.get('scripts') != scripts):
            historical.append(name)
    print('Historical samples excluded from current replay cache:', ', '.join(historical))


if __name__ == '__main__':
    audit()
