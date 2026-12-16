"""Record and verify the independent store sweep using its fixed Rust answers."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, 'oracle')
sys.path.insert(0, 'checks')
import links
import mutations

files = ['vendor/web-host/debt.lsrk', 'store/store.lsrk',
         'store/held.lsrk', 'shared/wh_rate.lsrk']
report = Path('checks/ledger-sweeps.json')


def graph():
    import mutate
    sources = set(mutate.consumer_files('store'))
    sources.add(Path('oracle/portable.cjs'))
    for p in list(sources):
        if p.suffix == '.lsrk':
            sources.update(links.graph(p.read_text()).values())
    assert all(Path(name) in sources for name in files)
    return sources


def inputs(sources):
    h = hashlib.sha256()
    paths = sources.union(Path('vendor').rglob('*.lsrk'))
    paths.update(map(Path, ['checks/mutate.py', 'checks/ledger_sweeps.py']))
    for p in sorted(paths):
        h.update(str(p).encode()+b'\0'+hashlib.sha256(p.read_bytes()).digest())
    for env in ['LASER', 'LASER_LEAN_CHECK']:
        h.update(hashlib.sha256(Path(os.environ[env]).read_bytes()).digest())
    return h.hexdigest()


def checksum(key, trials):
    return hashlib.sha256(json.dumps([key, trials], sort_keys=True).encode()).hexdigest()


def record(pin):
    paths = graph()
    key = inputs(paths)
    trials = {}
    dest = Path(os.environ['CARGO_TARGET_DIR'])/'file_host_sweeps'
    dest.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as folder, mutations.slot():
        root = Path(folder)
        for p in paths:
            (root/p).parent.mkdir(exist_ok=True, parents=True)
            shutil.copy(p, root/p)
        prefix = 'source "$LANE_ROOT/lane-env.sh" && ' if os.environ.get('LANE_ROOT') else ''
        fast = prefix+'python3 -B checks/sample.py store'
        full = prefix+'python3 -B oracle/group.py store mutant'
        subprocess.run([os.environ.get('SHELL', '/bin/bash'), '-c', fast], cwd=root, check=True)
        for name in files:
            out = dest/('ledger-'+Path(name).stem+'.tsv')
            out.unlink(missing_ok=True)
            print(name, flush=True)
            status = subprocess.run(['kmutate', name, '--root', '.', '--max', '40', '--jobs', '1',
                                     '--fast', fast, '--run', full, '--out', out], cwd=root)
            assert status.returncode in (0, 1) and out.exists()
            with out.open() as stream:
                rows = list(csv.DictReader(stream, delimiter='\t'))
            assert 0 < len(rows) <= 40 and all(r['file']==name for r in rows)
            assert all(r['result'] in ('refused', 'SURVIVED') for r in rows)
            trials[name] = [[int(r['line']), r['was'], r['became'], r['result']] for r in rows]
    assert key == inputs(paths)
    data = dict(compiler_pin=pin, compiler_sha256=hashlib.sha256(Path(os.environ['LASER']).read_bytes()).hexdigest(),
                inputs=key, results=trials, sha256=checksum(key, trials))
    report.write_text(json.dumps(data, indent=2)+'\n')


def verify(pin):
    data = json.loads(report.read_text())
    assert not pin or data['compiler_pin'] == pin
    key = inputs(graph())
    trials = data['results']
    assert key == data['inputs'] and data['sha256'] == checksum(key, trials)
    assert set(trials) == set(files)
    survivors = set()
    count = 0
    for name, rows in trials.items():
        assert 0 < len(rows) <= 40
        for line, was, became, result in rows:
            assert result in ('refused', 'SURVIVED')
            if result == 'SURVIVED':
                survivors.add((name, str(line), was, became))
            count += 1
    with open('store/mutation-survivors.tsv') as stream:
        for row in csv.DictReader(stream, delimiter='\t'):
            if row['equivalence'].strip():
                survivors.discard(tuple(row[k] for k in ('file','line','was','became')))
    assert not survivors, survivors
    print('Verified store sweep', count, 'edits')
    return dict(edits=count, refused=sum(row[-1]=='refused' for rows in trials.values() for row in rows),
                sha256=data['sha256'])


if __name__ == '__main__':
    import run
    if sys.argv[1:] == ['record']:
        record(run.pin)
    verify(run.pin)
