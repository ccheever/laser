"""Only reuse a receipt for the identical program, harness, vectors and pin."""
import collections
import csv
import hashlib
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess

CORE = ['machine.lsrk', 'opcode.lsrk', 'vendor/plan/records.lsrk']
FILES = CORE + ['owner.lsrk']
COMMON = CORE + ['oracle/packets.bin', 'oracle/ops.py', 'oracle/mutate.py']
PORTABLE = COMMON + ['oracle/' + name for name in [
    'ops.txt', 'replay.lsrk', 'limits.lsrk', 'replay.c']]


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE))


def prior():
    path = Path('evidence.json')
    return json.loads(path.read_text())['rung_2'] if path.exists() else {}


def identity(inputs):
    return dict(compiler_pin=os.environ['K_PIN'],
                sha256={p: hashlib.sha256(Path(p).read_bytes()).hexdigest() for p in inputs})


def verify(work):
    expected = rows(Path('mutation-survivors.tsv'))
    assert all(row['reason'].strip() and row['file'] in FILES for row in expected)
    runs = []
    previous = prior().get('kmutate', {}).get('runs', [])
    for name in FILES:
        inputs = COMMON + ['owner.lsrk', 'oracle/owner.rs'] if name == 'owner.lsrk' else PORTABLE
        key = identity(inputs + ['oracle/sweep.py'])
        report = work/(Path(name).stem + '.tsv')
        replay = 'python3 -B oracle/mutate.py '+name
        cmd = ['kmutate', name, '--root', '.', '--seed', '1', '--max', '40',
               '--jobs', '2', '--timeout', '180', '--out', str(report),
               '--fast', replay+' --dev', '--run', replay+' --release']
        label = shlex.join(cmd).replace(str(work), '$WORK')
        old = next((r for r in previous if r['file'] == name and r.get('inputs') == key
                    and r['command'] == label), None)
        if old:
            print('Verified sweep inputs', name, flush=True)
            result = old
        else:
            root = work/(Path(name).stem+'-frozen')
            for path in inputs:
                dest = root/path
                dest.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, dest)
                assert hashlib.sha256(dest.read_bytes()).hexdigest() == key['sha256'][path]
            print(label, flush=True)
            p = subprocess.run(cmd, cwd=root)
            if p.returncode not in (0, 1):
                p.check_returncode()
            data = rows(report)
            assert all(row['file'] == name for row in data)
            counts = collections.Counter(row['result'] for row in data)
            assert not set(counts) - {'SURVIVED', 'refused'}
            assert p.returncode == int(counts['SURVIVED'] > 0)
            result = dict(command=label, file=name, inputs=key, seeded=len(data),
                          refused=counts['refused'], survived=counts['SURVIVED'],
                          survivors=[{k: row[k] for k in ('line', 'was', 'became')}
                                     for row in data if row['result'] == 'SURVIVED'])
        assert result['refused']+result['survived'] == result['seeded']
        assert len(result['survivors']) == result['survived']
        def changes(records):
            return collections.Counter((r['line'], r['was'], r['became']) for r in records)
        actual = changes(result['survivors'])
        known = changes(r for r in expected if r['file'] == name)
        assert actual == known, (name, actual-known, known-actual)
        runs.append(result)
    return dict(runs=runs)
