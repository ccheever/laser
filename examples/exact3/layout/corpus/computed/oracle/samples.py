"""Publish witnessed sweeps and reject any stale input, driver or result."""
from pathlib import Path
import hashlib
import json
import os
import sys

from group import production
from linked import imports, SHARED

root = Path('computed')
oracle = root / 'oracle'
ledger = oracle / 'mutation-runs.json'
table = oracle / 'mutation-sample.tsv'


def sha(data):
    return hashlib.sha256(data).hexdigest()


def digest(path):
    return sha(path.read_bytes())


def identity():
    drivers = [oracle / f for f in ('sweep.sh', 'mutant.py', 'run.py', 'source.py',
                                    'linked.py', 'samples.py', 'witness.js')]
    drivers += [Path('oracle', f) for f in ('group.py', 'check.py', 'focused.py',
                'vectors.py', 'harness.py', 'wasm.js', 'wasm-cc.sh')]
    sources = [Path(p) for p in SHARED] + [root/'join.txt']
    sources += [root/p for p in (root/'join.txt').read_text().splitlines()]
    return dict(compiler=os.environ['K_PIN'],
                joined=sha((imports()+production('computed')).encode()),
                tests=digest(oracle/'replay.lsrk'), vectors=digest(oracle/'cases.jsonl.xz'),
                scripts={str(p): digest(p) for p in drivers},
                sources={str(p): digest(p) for p in sources})


def rows_hash(rows):
    return sha(('\n'.join(rows)+'\n').encode())


def record(name):
    tmp = Path(os.environ['TMPDIR'])
    before = json.loads((tmp/(name+'.inputs')).read_text())
    if identity() != before:
        raise RuntimeError('Sweep inputs changed during run: '+name)
    header, *rows = (tmp/(name+'.tsv')).read_text().splitlines()
    witnesses = [json.loads(p.read_text()) for p in Path(os.environ['LC_WITNESSES']).iterdir()]
    trials = []
    for line in rows:
        key, number, _, old, new, result, _, code = line.split('\t', 7)
        assert key == name and result in ('refused', 'SURVIVED'), line
        if result == 'refused':
            # A build error, signal or timeout creates no witness. Never publish it.
            matches = [w for w in witnesses if w[0] == int(number)]
            if not matches:
                raise RuntimeError('No executed test failure for '+line)
            for w in matches:
                if w[1].strip() == code.replace(old, '' if new == '(removed)' else new, 1).strip():
                    break
            else:
                if len(matches) != 1:
                    raise RuntimeError('Ambiguous witness for '+line)
                w = matches[0]
            witnesses.remove(w)
            trials.append(w)
    assert rows and not witnesses
    runs = json.loads(ledger.read_text())
    runs[name] = dict(before, seed=int(os.environ['LC_SAMPLE_SEED']), source=digest(root/name), rows=rows_hash(rows), failures=trials)
    ledger.write_text(json.dumps(runs, indent=2, sort_keys=True)+'\n')
    previous = table.read_text().splitlines()[1:]
    keep = [line for line in previous if line.split('\t')[0] != name]
    table.write_text('\n'.join([header]+sorted(keep+rows, key=lambda x:x.split('\t')[0]))+'\n')


def audit():
    samples = json.loads(ledger.read_text())
    lines = table.read_text().splitlines()[1:]
    assert set(samples) == {p.name for p in root.glob('*.lsrk')}
    expected = identity()
    groups = {name: [] for name in samples}
    survivors = []
    for row in lines:
        name, number, _, old, new, result, _, code = row.split('\t', 7)
        assert result in ('refused', 'SURVIVED'), row
        assert (root / name).read_text().splitlines()[int(number)-1].strip() == code, row
        groups[name].append(row)
        if result == 'SURVIVED':
            survivors.append((name,number))
    reasons = (root/'mutation-survivors.tsv').read_text().splitlines()[1:]
    assert sorted(survivors) == sorted(tuple(r.split('\t')[:2]) for r in reasons if r.strip()), survivors
    for name, run in samples.items():
        for key, value in expected.items():
            if run.get(key) != value:
                raise RuntimeError('Stale mutation sweep for '+name+' ('+key+')')
        assert run['source'] == digest(root/name) and groups[name], name
        assert run['rows'] == rows_hash(groups[name]), name
        refused = [int(x.split('\t')[1]) for x in groups[name] if x.split('\t')[5]=='refused']
        assert sorted(refused) == sorted(i for i,_,t in run['failures'] if t.startswith('test_lc_'))
    print('Verified', len(samples), 'sweeps,', len(lines)-len(survivors), 'refused,',
          len(survivors), 'documented equivalents')


if __name__ == '__main__':
    if sys.argv[1:2] == ['begin']:
        (Path(os.environ['TMPDIR'])/(os.environ['LC_SAMPLE_FILE']+'.inputs')).write_text(json.dumps(identity()))
    elif sys.argv[1:2] == ['record']:
        record(sys.argv[2])
    else:
        audit()
