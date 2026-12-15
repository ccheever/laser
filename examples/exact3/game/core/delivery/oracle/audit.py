"""Account for all kmutate trials, including equivalent changes."""
import csv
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
for name in ('kinds', 'state', 'counts', 'drain', 'values', 'policy', 'loan', 'cursor',
             'chance', 'world_chance', 'lz', 'lz_decode', 'sections', 'roll_at'):
    trials = rows(folder / (name + '.tsv'))
    assert trials and all(t['result'] in ('refused', 'SURVIVED') for t in trials), name
    source = trials[0]['file']
    lines = (here.parent / source).read_text().splitlines()
    for row in trials:
        assert row['file'] == source and lines[int(row['line'])-1].strip() == row['source'], row
    alive = [key(row) for row in trials if row['result'] == 'SURVIVED']
    survivors.extend(alive)
    totals[source] = dict(seeded=len(trials), refused=len(trials)-len(alive), equivalent=len(alive))
expected = list(map(key, known))
if sorted(survivors) != sorted(expected):
    raise SystemExit(f'unexplained edits {set(survivors)-set(expected)}, stale reasons {set(expected)-set(survivors)}')
print(json.dumps(dict(compiler_pin=os.environ.get('K_PIN') or os.environ.get('LASER_PIN')
                      or os.environ['COMPILER_PIN'],
                      command='bash oracle/sweep.sh "$CARGO_TARGET_DIR/sweep"',
                      results=totals, totals={k: sum(t[k] for t in totals.values())
                                             for k in ('seeded', 'refused', 'equivalent')}),
                 indent=2))
