"""Check the waiting paths and counts against the resolved group ledger."""
import csv
from pathlib import Path
import sys
import re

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
# Consumer requests have a separate denominator. Their rows are owned by
# the corresponding consumer and never change Core's aggregate coverage.
with (core.parent / 'render-core/inventory.csv').open() as stream:
    external = {r['rust_path']: int(r['rust_lines']) for r in csv.DictReader(stream)}
clients = {path: 'render-core' for path in external}
for inventory in (core.parent/'physics/3d').glob('*/coverage.csv'):
    with inventory.open() as stream:
        for record in csv.DictReader(stream):
            path = record['rust_path']
            assert path.startswith('game/physics/3d/') and path not in external
            external[path] = int(record['rust_lines'])
            clients[path] = 'physics/3d'
consumers = set()
provided = set()
covered = set()
published = set()
for row in seams:
    assert row['kind'] in ('storage', 'payload', 'map', 'object', 'callback')
    assert row['state'] in ('open', 'published', 'adopted')
    paths = row['rows waiting'].split(',') if row['rows waiting'] else []
    assert paths == sorted(set(paths)), row['seam']
    assert paths or row['state'] == 'adopted', row['seam']
    if row['seam'].startswith('game_core::'):
        assert not set(paths) - external.keys(), row['seam']
        assert sum(external[path] for path in paths) == int(row['lines waiting']), row['seam']
        assert len({clients[path] for path in paths}) == 1
        consumers.update(paths)
        if row['state'] == 'published':
            provided.update(paths)
        continue
    assert not set(paths) - pending.keys(), (row['seam'], set(paths) - pending.keys())
    assert sum(pending[path] for path in paths) == int(row['lines waiting']), row['seam']
    covered.update(paths)
    if row['state'] == 'published':
        published.update(paths)
assert covered == pending.keys(), pending.keys() - covered
local = [r for r in seams if not r['seam'].startswith('game_core::')]
print(len(local), 'Core seams across', len(covered), 'partial rows and', sum(pending.values()), 'lines')
print(sum(row['state'] == 'published' for row in local), 'published providers for',
      len(published), 'distinct waiting rows and', sum(pending[path] for path in published), 'lines')
for client in sorted(set(clients.values())):
    waiting = {p for p in consumers if clients[p] == client}
    ready = waiting & provided
    requests = sum(bool(set(row['rows waiting'].split(',')) & waiting) for row in seams)
    print(requests, client, 'requests covering', len(waiting), 'paths,',
          sum(external[path] for path in waiting), 'lines. Published for', len(ready),
          'paths,', sum(external[path] for path in ready), 'lines')


# The index points to public operations in the combined library.
with (core/'GROUPS.tsv').open() as stream:
    owners = {p: g['group'] for g in csv.DictReader(stream, delimiter='\t')
              for p in g['paths'].split(',')}
expected = {r['seam']: sorted({owners.get(p, clients.get(p)) for p in r['rows waiting'].split(',')})
            for r in seams if r['state']=='published'}
ops = {}
for name in (core/'shared/join').read_text().splitlines():
    body = (core/'shared'/name).read_text()
    ops[name] = set(re.findall(r'^pub fn (\w+)\(', body, re.M))
indexed = set()
for line in (core/'PROVIDERS.md').read_text().splitlines():
    if not line.startswith('| `'):
        continue
    label, groups, links = line[2:-2].split(' | ')
    key = label.strip('`')
    assert key not in indexed and key in expected, key
    assert groups.split(', ') == expected[key], (key, groups, expected[key])
    for link in links.split():
        match = re.fullmatch(r'\[`(\w+)`\]\(shared/(\w+\.lsrk)\)', link)
        assert match and match[1] in ops[match[2]], link
    indexed.add(key)
assert indexed == set(expected), set(expected) - indexed
print(len(indexed), 'published entries link to their public K operations')
