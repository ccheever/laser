"""Reconcile landed group ledgers against the lead's fixed Rust inventory."""
from collections import Counter
import csv
from pathlib import Path


def read(path):
    with path.open(newline='') as f:
        return list(csv.DictReader(f))


def inventory():
    with open('oracle/inventory.tsv', newline='') as f:
        return list(csv.DictReader(f, delimiter='\t'))


def aggregate(rows, groups):
    output = {r['rust_path']: r.copy() for r in rows}
    for group in groups:
        root = Path(group['group'])
        expected = group['paths'].split(',')
        for path in expected:
            output[path].update(status='untouched', rung='0', k_paths='', notes=root.name)
        ledger = root / 'coverage.csv'
        if root.name == 'paint' and not ledger.exists():
            ledger = Path('coverage.csv')
        if not ledger.exists():
            assert not root.is_dir(), ledger
            continue
        claims = read(ledger)
        assert sorted(r['rust_path'] for r in claims) == sorted(expected), ledger
        for claim in claims:
            path = claim['rust_path']
            row = output[path]
            assert int(row['rust_lines']) - int(claim['rust_lines']) in (0, 1), path
            # The input ledger classifies this nested test by use. Retain
            # the fixed census kind, as for the sibling heading tests.
            if path == 'engine/core-engine/src/routing_tests/local_drag.rs':
                assert row['kind'] == 'src' and claim['kind'] in ('src', 'test')
            else:
                assert row['kind'] == claim['kind'], path
            if not int(claim['rung']):
                continue
            paths = []
            for name in claim['k_paths'].split():
                local = Path(name)
                if ledger.parent != Path('.') and local.parts[0] != root.name and not (
                        root.name in ('engine', 'paint') and local.parts[0] in ('vendor', 'shared', 'native')
                        and not (root / local).exists()):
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
    current = aggregate(inventory(), manifest())
    print(totals(current))
    print(Counter((r['rung'], r['status']) for r in current))
