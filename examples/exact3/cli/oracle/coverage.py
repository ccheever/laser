"""Replace inherited placeholders with each group's own evidence."""
import csv
import json
import replayed
import os
from collections import Counter
from pathlib import Path

root = Path(__file__).resolve().parents[1]
ledger = root / 'coverage.csv'
with (root / 'GROUPS.tsv').open() as f:
    groups = list(csv.DictReader(f, delimiter='\t'))
with ledger.open() as f:
    rows = {r['rust_path']: r for r in csv.DictReader(f)}
paths = []
for group in groups:
    assigned = group['paths'].split(',')
    paths.extend(assigned)
    folder = root / group['group']
    sheet = folder / 'coverage.csv'
    if not sheet.exists():
        continue
    with sheet.open() as f:
        incoming = list(csv.DictReader(f))
    assert sorted(assigned) == sorted(r['rust_path'] for r in incoming)
    for row in incoming:
        files = []
        for name in row['k_paths'].split():
            path = root / name
            if not path.is_file():
                path = folder / name
            files.append(str(path.resolve(strict=True).relative_to(root)))
        row['k_paths'] = ' '.join(files)
        rows[row['rust_path']] = row
assert len(rows) == 64 and sorted(paths) == sorted(rows)
# Whole-crate runs can cover cases that no one group can replay.
evidence = json.loads((root/'evidence.json').read_text())
adapter = evidence.get('integration', {}).get('adapter', {}).get('exact-cli', {})
if adapter.get('same_test_outcomes') and evidence.get('exact3') == os.environ['EXACT3_PIN']:
    replayed.apply(rows, adapter.get('replays', {}))
totals = Counter()
for name, row in rows.items():
    count = len((Path(os.environ['RUST_TREE']) / name).read_bytes().splitlines())
    assert count == int(row['rust_lines']), name
    assert all((root / path).is_file() for path in row['k_paths'].split()), name
    totals[row['rung']] += count
print(Counter(r['rung'] for r in rows.values()), totals)
print(Counter((r['kind'], r['status']) for r in rows.values()))
with ledger.open('w') as f:
    writer = csv.DictWriter(f, fieldnames=list(next(iter(rows.values()))), lineterminator='\n')
    writer.writeheader()
    writer.writerows(rows.values())
