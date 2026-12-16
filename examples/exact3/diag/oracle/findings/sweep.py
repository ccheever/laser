"""Verify the sampled finding faults against the exact importing client."""
import csv
import hashlib
import json
import os
from pathlib import Path
import sys

module = Path('shared/findings.lsrk')
here = Path('oracle/findings')
manifest = here / 'inputs.json'
paths = [module, Path('vendor/base/text.lsrk'), Path('oracle/env.sh'),
         Path('oracle/wasm.js'), here / 'check.sh', here / 'client.lsrk',
         here / 'vectors', here / 'findings.tsv']
with paths[-1].open() as f:
    rows = list(csv.DictReader(f, delimiter='\t'))
lines = module.read_text().splitlines()
assert len(rows) == 40
for r in rows:
    assert r['file'] == str(module) and r['result'] == 'refused', r
    assert r['source'] == lines[int(r['line'])-1].strip(), r
record = dict(
    compiler_pin=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
    command="kmutate shared/findings.lsrk --root . --fast 'bash oracle/findings/check.sh fault' "
            "--run 'bash oracle/findings/check.sh' --max 40 --jobs 2 --timeout 80",
    refused=len(rows),
    sha256={str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in paths})
if sys.argv[1:] == ['--record']:
    manifest.write_text(json.dumps(record, indent=2)+'\n')
if record != json.loads(manifest.read_text()):
    raise SystemExit('Finding mutation evidence is stale')
print('Verified inputs and 40 refused finding mutations')
