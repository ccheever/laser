"""Re-run the deterministic sample on every local implementation file."""
from collections import Counter
import csv
import os
from pathlib import Path
import subprocess
import sys

root = Path.cwd()
prefix = {'validate': 'vl', 'certify': 'cc'}[root.name]
dest = Path(os.environ['CARGO_TARGET_DIR']) / ('port-' + root.name) / 'kmutate'
dest.mkdir(exist_ok=True, parents=True)
implementation = [f + '.lsrk' for f in Path('sources.txt').read_text().split() if '/' not in f]
files = implementation
if sys.argv[1:]:
    files = [str(Path(f).with_suffix('.lsrk')) for f in sys.argv[1:]]
    if any(f not in implementation for f in files):
        sys.exit('Expected a local implementation filename')


def key(row):
    return tuple(row[k] for k in ('file', 'line', 'was', 'became'))


with Path('mutation-survivors.tsv').open() as fp:
    equivalent = Counter(key(r) for r in csv.DictReader(fp, delimiter='\t') if r['file'] in files)

results = Counter()
survivors = Counter()
run = 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh" || exit 2; fi; '
run += 'python3 -B oracle/mutate.py ' + prefix
for file in files:
    output = dest / Path(file).with_suffix('.tsv')
    output.unlink(missing_ok=True)
    job = subprocess.run(['kmutate', file, '--root', '.', '--run', run,
                          '--seed', '1', '--max', '40', '--timeout', '90',
                          '--out', output])
    if job.returncode not in (0, 1) or not output.is_file():
        sys.exit('No mutation results for ' + file)
    with output.open() as fp:
        rows = list(csv.DictReader(fp, delimiter='\t'))
    if not rows:
        sys.exit('Empty sample for ' + file)
    for row in rows:
        results[row['result']] += 1
        if row['result'] == 'SURVIVED':
            survivors[key(row)] += 1

print(dict(results))
if survivors != equivalent or set(results) - {'refused', 'SURVIVED'}:
    sys.exit(f'Unexpected survivors {survivors - equivalent}, stale explanations {equivalent - survivors}')
