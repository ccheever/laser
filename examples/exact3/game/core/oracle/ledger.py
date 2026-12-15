"""Print the aggregate ledger after checking the group's evidence and path ownership."""
import collections
import csv
import hashlib
import json
from pathlib import Path
import sys

g = Path(__file__).resolve().parents[1]


def read(path, separator=','):
    with path.open(newline='') as stream:
        return list(csv.DictReader(stream, delimiter=separator))


def claim_source(group, name):
    # Some first manifests are crate-relative. Others are group-relative.
    for path in (g / group / name, g / name):
        if path.is_file() and path.resolve().is_relative_to(g):
            return str(path.resolve().relative_to(g))
    raise ValueError(f'{group} has no file {name}')


rows = read(g / 'coverage.csv')
index = {r['rust_path']: r for r in rows}
assert len(rows) == len(index) == 166 and sum(int(r['rust_lines']) for r in rows) == 55081
checks = json.loads((g / 'evidence.json').read_text())
base = set(checks['rungs']['3']['files'])
receipts = checks['joined'].get('group_receipts', {})
for plan in read(g / 'GROUPS.tsv', '\t'):
    group = plan['group']
    ledger = g / group / 'coverage.csv'
    if not ledger.is_file():
        continue
    claims = read(ledger)
    owned = set(plan['paths'].split(','))
    assert len(claims) == len(owned) and {r['rust_path'] for r in claims} == owned, group
    if group not in receipts:
        raise ValueError(f'{group} is missing from the successful combined check')
    receipt = receipts[group]
    raw = (g / receipt['evidence']).read_bytes()
    assert hashlib.sha256(raw).hexdigest() == receipt['sha256'], group
    proof = json.loads(raw)
    for pin in ('compiler', 'exact3'):
        assert proof.get(pin + '_pin', proof.get(pin)) == checks[pin + '_pin'], (group, pin)
    for claim in claims:
        path = claim['rust_path']
        row = index[path]
        assert claim['rust_lines'] == row['rust_lines'] and claim['kind'] == row['kind'], path
        if path in base and row['status'] == 'complete':
            continue
        level = claim['rung']
        assert level in ('0', '1', '2', '3', '4'), path
        assert claim['status'] in ('untouched', 'partial', 'complete', 'adapter', 'replayed')
        assert (level == '0') == (claim['status'] == 'untouched'), path
        if level != '0':
            assert level in proof.get('rungs', {}) or 'rung' + level in proof, (group, path, level)
        if path in base:
            # The stronger World entry describes only the runtime adapter methods.
            assert path == 'game/core/src/world.rs' and row['rung'] == '3'
            continue
        paths = [claim_source(group, name) for name in claim['k_paths'].split()]
        assert bool(paths) == (level != '0'), path
        row.update(status=claim['status'], rung=level, k_paths=' '.join(paths),
                   notes=f"{group}. {claim['notes']}" if paths else group)

counts = collections.Counter()
lines = collections.Counter()
for row in rows:
    counts[row['status']] += 1
    lines[row['status']] += int(row['rust_lines'])
for status in sorted(counts):
    print(status, counts[status], 'files', lines[status], 'lines', file=sys.stderr)
print('Highest rung', dict(sorted(collections.Counter(r['rung'] for r in rows).items())), file=sys.stderr)
out = csv.DictWriter(sys.stdout, fieldnames=rows[0].keys(), lineterminator='\n')
out.writeheader()
out.writerows(rows)
