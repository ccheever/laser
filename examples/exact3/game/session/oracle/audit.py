"""Cross-check the two runs, coverage inventory and integration evidence."""
import csv
import hashlib
import json
import os
from collections import Counter
from pathlib import Path

rust = Path(os.environ['RUST_TREE'])
proof = Path('evidence.json')
evidence = json.loads(proof.read_text())
guards = json.loads(Path('oracle/guards.json').read_text())
sources = Path('join').read_text().split()
code = '\n'.join(Path(f).read_text() for f in sources)
digest = hashlib.sha256(code.encode()).hexdigest()
assert evidence['rung1']['source_sha256'] == digest == guards['source_sha256']
assert len(set(sources)) == len(sources)
assert all(len(Path(f).read_text().splitlines()) <= 1500 for f in sources)
assert set(Path('.').glob('*.lsrk')) <= set(map(Path, sources))

with Path('coverage.csv').open() as file:
    rows = list(csv.DictReader(file))
paths = {r['rust_path'] for r in rows}
files = {str(f.relative_to(rust)) for f in (rust/'game/session').rglob('*.rs')}
assert files == paths and len(paths) == len(rows) == 51, files ^ paths
for row in rows:
    file = rust / row['rust_path']
    assert len(file.read_text().splitlines()) == int(row['rust_lines']), file
    assert row['notes'], file
    if row['status'] == 'untouched':
        assert row['rung'] == '0'
    else:
        assert row['k_paths'] and all(Path(f).is_file() for f in row['k_paths'].split()), file
        assert int(row['rung']) in (1, 2, 3), file

for path, witnesses in [('mutations', evidence['rung2']['witnesses']), ('guards', guards['mutations'])]:
    labels = [row.split('\t')[0] for row in Path('oracle', path+'.tsv').read_text().splitlines()]
    assert len(set(labels)) == len(labels) and set(labels) == set(witnesses)
assert evidence['rung2']['clock_rows'] == evidence['rung2']['clock_wasm']
for package, n in [('exact-game-session', 261), ('exact-game-hosted', 37)]:
    assert evidence['rung3'][package] == {'passed': n, 'ignored': 0}
assert evidence['rung3']['elapsed_level'] and evidence['rung3']['appkit_trace']
evidence['guards'] = guards
evidence['coverage'] = {key: dict(sorted(Counter(row[key] for row in rows).items()))
                        for key in ['status', 'rung', 'kind']}
proof.write_text(json.dumps(evidence, indent=2)+'\n')
print('Verified', len(rows), 'file rows and', len(guards['mutations']) +
      len(evidence['rung2']['witnesses']), 'distinctly labelled mutation runs')
