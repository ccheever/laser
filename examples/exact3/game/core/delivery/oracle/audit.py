"""Account for all kmutate trials, including equivalent changes."""
import csv
import hashlib
import json
import os
from pathlib import Path
import sys


def rows(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter='\t'))


def key(row):
    return tuple(row[name] for name in ('file', 'line', 'was', 'became'))


here = Path(__file__).resolve().parents[1]
known = rows(here / 'mutation-survivors.tsv')
assert all(row['reason'] for row in known)
survivors = []
totals = {}
folder = Path(sys.argv[1])
targets = sys.argv[2:]
names = [Path(path).stem for path in targets] or [
    'kinds', 'state', 'counts', 'pending', 'drain', 'values', 'policy', 'loan', 'cursor',
    'chance', 'world_chance', 'lz', 'lz_decode', 'sections', 'roll_at']
assert len(names)==len(set(names))
for name in names:
    trials = rows(folder / (name + '.tsv'))
    assert trials and all(t['result'] in ('refused', 'SURVIVED') for t in trials), name
    source = trials[0]['file']
    path = here.parent / source
    lines = path.read_text().splitlines()
    assert path.stem == name
    for row in trials:
        assert row['file'] == source and lines[int(row['line'])-1].strip() == row['source'], row
    alive = [key(row) for row in trials if row['result'] == 'SURVIVED']
    survivors.extend(alive)
    totals[source] = dict(sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                          seeded=len(trials), refused=len(trials)-len(alive), equivalent=len(alive))
if targets:
    assert set(targets) == set(totals)
expected = [key(row) for row in known if not targets or row['file'] in totals]
if sorted(survivors) != sorted(expected):
    raise SystemExit(f'unexplained edits {set(survivors)-set(expected)}, stale reasons {set(expected)-set(survivors)}')
extra = {}
if targets == ['delivery/registered.lsrk']:
    # The provider siblings, driver and embedded vectors all participate
    # in each trial. Preserve the precise inputs beside the compiler pin.
    paths = targets + ['shared/' + f + '.lsrk' for f in ('records','shapes','values')]
    paths += ['delivery/oracle/' + f for f in ('registered_cases.lsrk','fault.sh','fault.mjs','sweep.sh')]
    extra['inputs'] = {f: hashlib.sha256((here.parent/f).read_bytes()).hexdigest() for f in paths}
print(json.dumps(dict(compiler_pin=os.environ.get('K_PIN') or os.environ.get('LASER_PIN')
                      or os.environ['COMPILER_PIN'],
                      command=' '.join(['bash oracle/sweep.sh "$CARGO_TARGET_DIR/sweep"', *targets]),
                      results=totals, **extra, totals={k: sum(t[k] for t in totals.values())
                                             for k in ('seeded', 'refused', 'equivalent')}),
                 indent=2))
