"""Reconcile landed group ledgers against the lead's fixed Rust inventory."""
from collections import Counter
import csv
from pathlib import Path
import sys


def read(path):
    with path.open(newline='') as f:
        return list(csv.DictReader(f))


def aggregate(rows, groups):
    output = {r['rust_path']: r.copy() for r in rows}
    for group in groups:
        root = Path(group['group'])
        ledger = root / 'coverage.csv'
        if not ledger.exists():
            continue
        expected = group['paths'].split(',')
        claims = read(ledger)
        assert sorted(r['rust_path'] for r in claims) == sorted(expected), ledger
        for claim in claims:
            path = claim['rust_path']
            row = output[path]
            assert int(row['rust_lines']) - int(claim['rust_lines']) in (0, 1), path
            assert row['kind'] == claim['kind'], path
            if not int(claim['rung']):
                row.update(status='untouched', rung='0', k_paths='', notes=root.name)
                continue
            paths = []
            for name in claim['k_paths'].split():
                local = Path(name)
                if local.parts[0] != root.name:
                    local = root / local
                assert (local.is_file() or (row['kind']=='test' and local.is_dir())) and local.resolve().is_relative_to(Path.cwd()), local
                paths.append(str(local))
            row.update(status=claim['status'], rung=claim['rung'],
                       k_paths=' '.join(paths), notes=claim['notes'])
    return list(output.values())


def totals(rows):
    counts, lines = Counter(), Counter()
    for r in rows:
        counts[r['rung']] += 1
        lines[r['rung']] += int(r['rust_lines'])
    return {k: dict(files=counts[k], lines=lines[k]) for k in '01234'}


if __name__ == '__main__':
    from combined import manifest
    table = Path('coverage.csv')
    previous = read(table)
    current = aggregate(previous, manifest())
    if sys.argv[1:] == ['--write']:
        with table.open('w', newline='') as f:
            w = csv.DictWriter(f, fieldnames=list(current[0]), lineterminator='\n')
            w.writeheader()
            w.writerows(current)
    elif current != previous:
        raise SystemExit('Run python3 -B oracle/inventory.py --write after integrating group coverage')
    print(totals(current))
    print(Counter((r['rung'], r['status']) for r in current))
