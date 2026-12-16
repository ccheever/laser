"""Verify the seven original samples against their unchanged file set."""
from pathlib import Path
import csv
import hashlib
import json
import runpy

import section
from groups import fragment, members
from run import here, compiler_pin

root=here/'prepare'
section.folder=root/'oracle'
plan=runpy.run_path(str(section.folder/'stage.py'))
proof=json.loads((root/'mutation.json').read_text())
assert proof['pin']==compiler_pin()
# Separate batch modules have separate replays and sweeps.
paths=[here/p for p in plan['support']]+[p for p in members('prepare') if p.stem not in plan['batches']]
files={}
for i,path in enumerate(paths):
    files[f'{i:02d}-{path.name}']=fragment(path).encode() if path.parent!=root else path.read_bytes()
section.scratch=section.folder/'vectors'
files['zz-replay.lsrk']=section.replay(plan)[0].encode()
files['wasm.mjs']=(section.folder/'wasm.mjs').read_bytes()
assert {k:hashlib.sha256(v).hexdigest() for k,v in files.items()}==proof['files']
table=root/'mutation-sample.tsv'
assert proof['table']==hashlib.sha256(table.read_bytes()).hexdigest()
with table.open() as f:
    rows=list(csv.DictReader(f,delimiter='\t'))
assert {r['file'] for r in rows}=={p.name for p in paths if p.parent==root}
survivors=[r for r in rows if r['result']!='refused']
with (root/'mutation-survivors.tsv').open() as f:
    reasons={(r['file'],r['line']) for r in csv.DictReader(f,delimiter='\t') if r['reason']}
for row in survivors:
    assert row['result'].lower()=='survived' and (row['file'],row['line']) in reasons,row
print('Mutants',len(rows),'survivors',len(survivors))
