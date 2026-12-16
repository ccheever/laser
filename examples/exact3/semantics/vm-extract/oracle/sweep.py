"""Reproduce the sampled mutations on a frozen copy of the checked inputs."""
import collections
import csv
import hashlib
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys

FILES = ['machine.lsrk', 'opcode.lsrk', 'owner.lsrk', 'vendor/plan/records.lsrk']
INPUTS = FILES + ['oracle/' + name for name in [
    'packets.bin', 'ops.py', 'ops.txt', 'replay.lsrk', 'limits.lsrk', 'wasm.js', 'mutate.py', 'owner.rs']]


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE))


def sweep(work):
    root = work/'frozen'
    receipt = {'compiler_pin': os.environ['K_PIN'], 'sha256': {}, 'runs': []}
    for name in INPUTS:
        dest = root/name
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(name, dest)
        receipt['sha256'][name] = hashlib.sha256(dest.read_bytes()).hexdigest()
    survivors = []
    for name in FILES:
        report = work/(Path(name).stem + '.tsv')
        cmd = ['kmutate', name, '--root', '.', '--seed', '1', '--max', '40',
               '--jobs', '2', '--timeout', '180', '--out', str(report),
               '--run', 'python3 -B oracle/mutate.py '+name]
        label = shlex.join(cmd).replace(str(work), '$WORK')
        print(label, flush=True)
        p = subprocess.run(cmd, cwd=root, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        print(p.stdout, flush=True)
        data = rows(report)
        assert all(row['file'] == name for row in data)
        counts = collections.Counter(row['result'] for row in data)
        assert not set(counts) - {'SURVIVED', 'refused'}
        assert p.returncode == int(counts['SURVIVED'] > 0)
        receipt['runs'].append(dict(command=label, file=name, seeded=len(data),
                                    refused=counts['refused'], survived=counts['SURVIVED']))
        survivors.extend(row for row in data if row['result'] == 'SURVIVED')
    return receipt, survivors


def verify(work):
    receipt, survivors = sweep(work)
    def key(row):
        return tuple(row[k] for k in ['file', 'line', 'was', 'became'])
    expected = rows(Path('mutation-survivors.tsv'))
    assert all(row['reason'].strip() for row in expected)
    actual = collections.Counter(map(key, survivors))
    known = collections.Counter(map(key, expected))
    assert actual == known, (actual-known, known-actual)
    return receipt


if __name__ == '__main__':
    print(sweep(Path(sys.argv[1])))
