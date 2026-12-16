"""Publish witnessed sweeps and reject any stale input, driver or result."""
from pathlib import Path
import hashlib
import json
import os
import sys

from group import production, join
from linked import imports, SHARED

root = Path('computed')
oracle = root / 'oracle'
ledger = oracle / 'mutation-runs.json'
table = oracle / 'mutation-sample.tsv'


def sha(data):
    return hashlib.sha256(data).hexdigest()


def digest(path):
    return sha(path.read_bytes())


# Only the new implementation is swept for the page rollout. Rebuild the
# exact original joined unit for the unchanged files. The page sweep
# independently binds every current driver and the entire expanded join.
BEFORE_PAGES = {
    "computed/oracle/linked.py": "643e78573f107a99056904612be4225affab5a864c5fe072f9a205d82b5f0e27",
    "computed/oracle/run.py": "5c56d5ede2e21ee17d2cf8f9bd997cfdb0a39dbae522a6998c154efa0a80bf85",
    "computed/oracle/samples.py": "eb53ded361c7f8672a2cecd91a6da9129da319426ae88a006b360ae37404c2d8"
}


def identity(prior=False):
    drivers = [oracle / f for f in ('sweep.sh', 'mutant.py', 'run.py', 'source.py',
                                    'linked.py', 'samples.py', 'witness.js')]
    drivers.append(root/'check.sh')
    drivers += [Path('oracle', f) for f in ('group.py', 'check.py', 'focused.py',
                'vectors.py', 'harness.py', 'wasm.js', 'wasm-cc.sh')]
    sources = [Path(p) for p in SHARED] + [root/'join.txt']
    # source.py eagerly reads these recorder additions even on a replay.
    sources += [oracle/f for f in ('fields.rs','record.rs','styles.rs','percent.rs')]
    sources += [root/p for p in (root/'join.txt').read_text().splitlines()]
    entry = dict(compiler=os.environ['K_PIN'],
                 tests=digest(oracle/'replay.lsrk'), vectors=digest(oracle/'cases.jsonl.xz'),
                 scripts={str(p): digest(p) for p in drivers},
                 sources={str(p): digest(p) for p in sources})
    if prior:
        # Keep the original witnesses under their recorded unit. These
        # three scripts changed with the addition of the new sibling.
        entry['scripts'].update(BEFORE_PAGES)
        manifest = (root/'join.txt').read_text()
        assert manifest.endswith('page_walk.lsrk\n')
        original = manifest.removesuffix('page_walk.lsrk\n')
        entry['sources'][str(root/'join.txt')] = sha(original.encode())
        del entry['sources'][str(root/'page_walk.lsrk')]
        del entry['sources']['shared/pages.lsrk']
        shared = join([p for p in SHARED if p != 'shared/pages.lsrk'])
        code = shared + '\n' + join([root/p for p in original.splitlines()])
    else:
        entry['page_tests'] = digest(oracle/'page_tests.lsrk')
        code = imports() + production('computed')
    entry['joined'] = sha(code.encode())
    return entry


def rows_hash(rows):
    return sha(('\n'.join(rows)+'\n').encode())


def match_change(code, old, new, changed):
    # A row can contain several instances of the same operator.
    replacement = '' if new == '(removed)' else new
    needle = old + ' ' if new == '(removed)' else old
    return any(code[:i] + replacement + code[i+len(needle):] == changed.strip()
               for i in range(len(code)) if code.startswith(needle, i))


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
                if match_change(code, old, new, w[1]):
                    break
            else:
                raise RuntimeError('No matching changed line for '+line)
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
    current = identity()
    previous = identity(prior=True)
    retained = 0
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
        historical = name != 'page_walk.lsrk' and 'page_tests' not in run
        expected = previous if historical else current
        retained += int(historical)
        for key, value in expected.items():
            if run.get(key) != value:
                raise RuntimeError('Stale mutation sweep for '+name+' ('+key+')')
        assert run['source'] == digest(root/name) and groups[name], name
        assert run['rows'] == rows_hash(groups[name]), name
        failures = list(run['failures'])
        for row in groups[name]:
            _, number, _, old, new, result, _, code = row.split('\t', 7)
            if result == 'refused':
                for w in failures:
                    if (w[0] == int(number) and w[2].startswith('test_lc_')
                            and match_change(code, old, new, w[1])):
                        failures.remove(w)
                        break
                else:
                    raise RuntimeError('Missing test witness for '+row)
        assert not failures, name
    print('Verified', len(samples)-retained, 'current sweeps and', retained,
          'retained pre-page sweeps,', len(lines)-len(survivors), 'total refused,',
          len(survivors), 'documented equivalents')


if __name__ == '__main__':
    if sys.argv[1:2] == ['begin']:
        (Path(os.environ['TMPDIR'])/(os.environ['LC_SAMPLE_FILE']+'.inputs')).write_text(json.dumps(identity()))
    elif sys.argv[1:2] == ['record']:
        record(sys.argv[2])
    else:
        audit()
