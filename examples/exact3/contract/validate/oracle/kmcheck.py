"""Re-run the deterministic sample on every local implementation file.

Each mutant must fail the committed vectors and tests (oracle/mutate.py),
including the answer at each vector's smallest workspace, or the check's
generated differential against stock Rust. Run ./check.sh first: it
builds that differential. The committed vectors and tests alone run first
(kmutate --fast); the differential runs only on faults they accept. A
mutant that times out under kmutate is rerun once with a long limit; one
that still does not finish counts as refused (a hang), one that passes is
a survivor. Each swept file's results go to oracle/kmutate/FILE.tsv and
its record, with the hashes of what the sweep read, to
oracle/mutations.json (oracle/sweep_inputs.py)."""
from collections import Counter
import csv
import json
import importlib.machinery
import importlib.util
import os
from pathlib import Path
import random
import shutil
import subprocess
import sys
import tempfile

root = Path.cwd()
prefix = {'validate': 'vl', 'certify': 'cc'}[root.name]
build = Path(os.environ['CARGO_TARGET_DIR']) / ('port-' + root.name)
dest = build / 'kmutate'
dest.mkdir(exist_ok=True, parents=True)
differential = build / 'differential'
if not differential.is_file():
    sys.exit(f'No generated differential at {differential}; run ./check.sh first')
os.environ['PORT_DIFFERENTIAL'] = str(differential)
implementation = [f + '.lsrk' for f in Path('sources.txt').read_text().split() if '/' not in f]
files = implementation
if sys.argv[1:]:
    files = [str(Path(f).with_suffix('.lsrk')) for f in sys.argv[1:]]
    if any(f not in implementation for f in files):
        sys.exit('Expected a local implementation filename')
SEED, MAX = 1, 40
run = 'python3 -B oracle/mutate.py ' + prefix
fast = 'PORT_DIFFERENTIAL= python3 -B oracle/mutate.py ' + prefix
sys.path.insert(0, str(root / 'oracle'))
from sweep_inputs import inputs, worktree  # noqa: E402
records_path = root / 'oracle' / 'mutations.json'
records = json.loads(records_path.read_text()) if records_path.exists() else {}
before = {f: inputs(*worktree(root), f, os.environ['K_PIN']) for f in files}


def key(row):
    return tuple(row[k] for k in ('file', 'line', 'was', 'became'))


def sample(file):
    """kmutate's own fault list and sample for FILE, to rebuild a mutant."""
    path = shutil.which('kmutate')
    loader = importlib.machinery.SourceFileLoader('kmutate_faults', path)
    spec = importlib.util.spec_from_loader('kmutate_faults', loader)
    km = importlib.util.module_from_spec(spec)
    loader.exec_module(km)
    src = Path(file).read_text()
    rng = random.Random(SEED)
    picked = []
    for cls in (1, 2, 3):
        group = [f for f in km.faults(src) if f[0] == cls]
        rng.shuffle(group)
        picked += group
    return src, picked[:MAX]


def rerun(file, row):
    src, picked = sample(file)
    for cls, s, e, rep in picked:
        line = src.count('\n', 0, s) + 1
        if (str(line), src[s:e].strip(), rep.strip() or '(removed)') != (row['line'], row['was'], row['became']):
            continue
        with tempfile.TemporaryDirectory() as tmp:
            copy = Path(tmp) / 'm'
            shutil.copytree(root, copy, symlinks=True)
            (copy / file).write_text(src[:s] + rep + src[e:])
            try:
                code = subprocess.run(run, shell=True, cwd=copy, timeout=900,
                                      stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode
            except subprocess.TimeoutExpired:
                return 'hang'
        return 'SURVIVED' if code == 0 else 'refused'
    sys.exit(f'Cannot rebuild timed-out mutant {row}')


with Path('mutation-survivors.tsv').open() as fp:
    equivalent = Counter(key(r) for r in csv.DictReader(fp, delimiter='\t') if r['file'] in files)

results = Counter()
survivors = Counter()
for file in files:
    output = dest / Path(file).with_suffix('.tsv')
    output.unlink(missing_ok=True)
    job = subprocess.run(['kmutate', file, '--root', '.', '--run', run, '--fast', fast,
                          '--seed', str(SEED), '--max', str(MAX), '--timeout', '90',
                          '--jobs', os.environ.get('KMUTATE_JOBS', '2'),
                          '--out', output])
    if job.returncode not in (0, 1) or not output.is_file():
        sys.exit('No mutation results for ' + file)
    with output.open() as fp:
        rows = list(csv.DictReader(fp, delimiter='\t'))
    if not rows:
        sys.exit('Empty sample for ' + file)
    mine = Counter()
    for row in rows:
        result = row['result']
        if result == 'timeout':
            result = rerun(file, row)
            print(f'  timeout {file}:{row["line"]} `{row["was"]}` -> `{row["became"]}` rerun: {result}', flush=True)
            result = {'hang': 'refused (hang)'}.get(result, result)
            row['result'] = result
        results[result] += 1
        mine[result] += 1
        if result == 'SURVIVED':
            survivors[key(row)] += 1
    if inputs(*worktree(root), file, os.environ['K_PIN']) != before[file]:
        sys.exit('Inputs of ' + file + ' changed during its sweep')
    (root / 'oracle' / 'kmutate').mkdir(exist_ok=True)
    with (root / 'oracle' / 'kmutate' / Path(file).with_suffix('.tsv')).open('w', newline='') as fp:
        w = csv.DictWriter(fp, fieldnames=list(rows[0]), delimiter='\t', lineterminator='\n')
        w.writeheader()
        w.writerows(rows)
    records[file] = dict(inputs=before[file], seed=SEED, max=MAX, faults=len(rows),
                         refused=len(rows) - mine['SURVIVED'], survived=mine['SURVIVED'])
    records_path.write_text(json.dumps(dict(sorted(records.items())), indent=1) + '\n')

print(dict(results))
if survivors != equivalent or set(results) - {'refused', 'refused (hang)', 'SURVIVED'}:
    sys.exit(f'Unexpected survivors {survivors - equivalent}, stale explanations {equivalent - survivors}')
