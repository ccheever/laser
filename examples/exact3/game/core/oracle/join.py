"""Check the launch plan and assemble production sources in dependency order."""
import csv
import json
from pathlib import Path
import re
import sys

sys.dont_write_bytecode = True
from paths import inventory
from shared import internal, with_meter

g = Path(__file__).resolve().parents[1]
out = Path(sys.argv[1])
rows = inventory()
files = {r['rust_path']: int(r['rust_lines']) for r in rows}
with (g / 'GROUPS.tsv').open() as f:
    plan = list(csv.DictReader(f, delimiter='\t'))
assert set(plan[0]) == {'group', 'paths', 'needs', 'ready', 'state'}
sources = []
checks = [row['group'] for row in plan if re.fullmatch('[a-z0-9_]+', row['group'])
          and (g / row['group'] / 'check.sh').is_file()]
(out / 'checks').write_text(''.join(f'{name}\n' for name in checks))
assigned = {}
groups = set()


def append(directory, names):
    for name in names:
        if not name or name.startswith('#'):
            continue
        path = (directory / name).resolve()
        assert path.is_relative_to(directory) and path.suffix == '.lsrk', name
        assert path.is_file() and path not in sources, path
        sources.append(path)


append(g, (g / 'base/join').read_text().splitlines())
# Only the integrated library needs this extension of the base prelude.
# Delivery also lists the same paths for its standalone build.
shared = (g / 'base/data.join').read_text().splitlines()
append(g, shared)
append(g / 'shared', (g / 'shared/join').read_text().splitlines())
for entry in plan:
    group = entry['group']
    assert re.fullmatch('[a-z0-9_]+', group) and group not in groups
    assert entry['ready'] in ('yes', 'no') and entry['state'] in ('done', 'lead', 'open')
    assert entry['needs'] == '-' or set(entry['needs'].split(',')) <= groups, entry
    groups.add(group)
    paths = entry['paths'].split(',')
    assert 800 <= sum(files[p] for p in paths) <= 6000, group
    for p in paths:
        assert p not in assigned
        assigned[p] = group
    directory = g / group
    if not directory.is_dir():
        continue
    notes = directory / 'NOTES.md'
    if notes.exists() and '## For the lead' in notes.read_text():
        print('Read shared requests in', notes.relative_to(g))
    manifest = directory / 'join'
    if manifest.exists():
        local = [s.strip() for s in manifest.read_text().splitlines()]
        assert len(local) == len(set(local)), manifest
        append(directory, [name for name in local if f'{group}/{name}' not in shared])
    else:
        # A first commit can land before a group's manifest.
        names = [p.name for p in sorted(directory.glob('*.lsrk')) if 'test' not in p.stem]
        if names:
            print(group, 'has no join manifest. Checking top-level sources', *names)
            append(directory, names)
assert len(assigned) == len(files) == 166 and sum(files.values()) == 55081
assert {r['rust_path']: r['notes'] for r in rows} == assigned
(out / 'sources.json').write_text(json.dumps([str(p.relative_to(g)) for p in sources]))
with (out / 'joined.lsrk').open('w') as stream, (out / 'locations').open('w') as locations:
    line = 1
    declared = {}
    references = {}
    for path in sources:
        s = internal(path).rstrip('\n') + '\n'
        if path == g/'world/vendor/game/store/types.lsrk':
            assert declared.get('GsPresentWork') == Path('shared/meter.lsrk')
            s = with_meter(s)
        for name in re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)', s, re.M):
            if name in declared:
                raise ValueError(f'duplicate {name} in {path.relative_to(g)} and {declared[name]}')
            declared[name] = path.relative_to(g)
        # On dc92ac9b an unresolved helper in a condition can compile as false.
        for code in s.splitlines():
            for name in re.findall(r'\b((?:gc|gd|gs|gm)_[A-Za-z0-9_]+)\s*\(', code.partition('//')[0]):
                references[name] = path.relative_to(g)
        print(line, path.relative_to(g), file=locations)
        stream.write(s)
        line += s.count('\n')
for name in references.keys() - declared.keys():
    raise ValueError(f'undefined K helper {name} in {references[name]}')
print(f'Joined {len(sources)} sources. Group checks', *checks)
