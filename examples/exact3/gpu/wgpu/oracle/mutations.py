"""Validate the actual sample before accepting any kmutate exit status."""
import csv
from pathlib import Path
import sys


def audit(directory, files):
    with open('mutation-survivors.tsv') as source:
        allowed = {(row['file'], int(row['line']), row['change'])
                   for row in csv.DictReader(source, delimiter='\t') if row['reason'].strip() and row['seed']=='1'}
    totals = {}
    for name in files:
        lines = Path(name).read_text().splitlines()
        remaining = {item for item in allowed if item[0] == name}
        with (Path(directory) / (name + '.tsv')).open() as source:
            rows = list(csv.DictReader(source, delimiter='\t'))
        if not rows:
            raise SystemExit(f'{name}: empty mutation sample')
        refused = 0
        for row in rows:
            num = int(row['line'])
            if row['file'] != name or not 1 <= num <= len(lines) or row['source'] != lines[num-1].strip():
                raise SystemExit(f'{name}:{num}: stale mutation sample')
            if row['result'] == 'refused':
                refused += 1
                continue
            key = (name, num, row['was'] + ' to ' + row['became'])
            if row['result'] != 'SURVIVED' or key not in remaining:
                raise SystemExit(f"unexplained {row['result']}: {key}")
            remaining.remove(key)
        if remaining:
            raise SystemExit(f'unmatched survivor explanations: {sorted(remaining)}')
        totals[name] = dict(seeded=len(rows), refused=refused)
    return totals


if __name__ == '__main__':
    print(audit(sys.argv[1], sys.argv[2:]))
