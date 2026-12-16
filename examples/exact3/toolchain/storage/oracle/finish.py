"""Attach the separately compiled boundary probes to the same storage run."""
import hashlib
import json
import os
from pathlib import Path

src = Path('storage')
main = src/'evidence.json'
report = json.loads(main.read_text())
edges = json.loads((Path(os.environ['CARGO_TARGET_DIR'])/'xtc/storage/edges.json').read_text())
for key in ('host','compiler','rust','source_sha256','modules'):
    assert report[key] == edges[key],key
assert report['passed'] and edges['passed']
for name, field in [('edges.lsrk','tests_sha256'), ('edge-seeds.json','seeds_sha256')]:
    assert hashlib.sha256((src/'oracle'/name).read_bytes()).hexdigest() == edges[field]
assert edges['refused'] == len(json.loads((src/'oracle/edge-seeds.json').read_text()))
assert edges['three_arm'] == edges['wasm32'] and edges['three_arm'] > 0
report['boundary_probes'] = edges
main.write_text(json.dumps(report,indent=2)+'\n')
