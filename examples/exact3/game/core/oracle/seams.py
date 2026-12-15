"""Check the waiting paths and counts against the resolved group ledger."""
import csv
from pathlib import Path
import sys

core = Path(__file__).resolve().parents[1]
ledger = list(csv.DictReader(sys.stdin))
assert len(ledger) == 166 and sum(int(row['rust_lines']) for row in ledger) == 55081
pending = {row['rust_path']: int(row['rust_lines']) for row in ledger if row['status'] == 'partial'}
with (core / 'SEAMS.tsv').open() as stream:
    reader = csv.DictReader(stream, delimiter='\t')
    assert reader.fieldnames == ['seam', 'kind', 'rows waiting', 'lines waiting', 'state']
    seams = list(reader)
assert len({r['seam'] for r in seams}) == len(seams)
assert seams == sorted(seams, key=lambda r: (-int(r['lines waiting']), r['seam']))
covered = set()
published = set()
for row in seams:
    assert row['kind'] in ('storage', 'payload', 'map', 'object', 'callback')
    assert row['state'] in ('open', 'published', 'adopted')
    paths = row['rows waiting'].split(',') if row['rows waiting'] else []
    assert paths == sorted(set(paths)), row['seam']
    assert paths or row['state'] == 'adopted', row['seam']
    assert not set(paths) - pending.keys(), (row['seam'], set(paths) - pending.keys())
    assert sum(pending[path] for path in paths) == int(row['lines waiting']), row['seam']
    covered.update(paths)
    if row['state'] == 'published':
        published.update(paths)
assert covered == pending.keys(), pending.keys() - covered
print(len(seams), 'seams across', len(covered), 'partial rows and', sum(pending.values()), 'lines')
print(sum(row['state'] == 'published' for row in seams), 'published providers for',
      len(published), 'distinct waiting rows and', sum(pending[path] for path in published), 'lines')
