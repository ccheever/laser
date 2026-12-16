"""Run a bounded mutation sample on the exact Rust-harvested suite."""
import csv
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

group = Path.cwd()
root = group.parent
oracle = group/'oracle'
sys.path.insert(0, str(root/'oracle'))
from group import source

files = [group/name for name in (group/'sources.order').read_text().splitlines()
         if '/' not in name]
target = Path(os.environ['CARGO_TARGET_DIR'])
output = oracle/'kmutate.tsv'
receipt = oracle/'sweep.json'
survivors = group/'mutation-survivors.tsv'


def digest():
    inputs = [*files, group/'sources.order', oracle/'replay.lsrk', oracle/'vectors.txt',
              oracle/'sweep.py', root/'oracle/group.py', root/'oracle/mutate.py',
              root/'oracle/schedule/wasm.js', survivors, output]
    return dict(compiler=os.environ['LASER_PIN'], unit=sha256(source(group).encode()).hexdigest(),
                hashes={str(p.relative_to(root)):sha256(p.read_bytes()).hexdigest() for p in inputs})


def collect():
    temp = Path(tempfile.mkdtemp(prefix='passes-faults.', dir=target))
    print('Sweep output in', temp, flush=True)
    log = subprocess.check_output([sys.executable, '../oracle/group.py', 'smoke'], text=True)
    replay = Path(log.split('Logs in ')[1].splitlines()[0])
    assert (replay/'unit.lsrk').read_text() == source(group)
    env = dict(os.environ, TMPDIR=str(temp), SWEEP_DIR=str(replay))
    command = ('if [ -f "${LANE_ROOT:-.}/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
               'python3 oracle/mutate.py passes "$SWEEP_DIR"')
    rows = []
    for path in files:
        name = str(path.relative_to(root))
        result = temp/(path.stem+'.tsv')
        proc = subprocess.run(['kmutate', name, '--root', '.', '--jobs', '2', '--max', '40',
                               '--seed', '1', '--out', result, '--run', command], cwd=root, env=env)
        with result.open() as f:
            sample = list(csv.DictReader(f, delimiter='\t'))
        assert len(sample)==40 and all(r['file']==name for r in sample)
        assert proc.returncode==0 or any(r['result']=='SURVIVED' for r in sample)
        rows.extend(sample)
    with output.open('w') as f:
        writer = csv.DictWriter(f, fieldnames=['file','line','was','became','result'],
                                delimiter='\t', lineterminator='\n', extrasaction='ignore')
        writer.writeheader()
        writer.writerows(rows)
    receipt.write_text(json.dumps(digest(), indent=2)+'\n')


def validate():
    assert json.loads(receipt.read_text()) == digest(), 'refresh with ./check.sh sweep'
    with output.open() as f:
        rows = list(csv.DictReader(f, delimiter='\t'))
    for path in files:
        assert sum(r['file']==str(path.relative_to(root)) for r in rows)==40
    assert all(r['result'] in ('refused','SURVIVED') for r in rows)
    def key(row):
        return tuple(row[k] for k in ('file','line','was','became'))
    with survivors.open() as f:
        reasons = {key(r) for r in csv.DictReader(f, delimiter='\t') if r['reason'].strip()}
    assert {key(r) for r in rows if r['result']=='SURVIVED'} == reasons
    print(len(rows), 'sampled,', len(rows)-len(reasons), 'refused,', len(reasons), 'equivalent')


if __name__=='__main__':
    if sys.argv[1]=='sweep':
        collect()
    validate()
