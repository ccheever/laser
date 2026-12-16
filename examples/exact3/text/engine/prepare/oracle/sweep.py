"""Mutate only group K. Reuse the recorded replay, including all dependencies."""
from pathlib import Path
import csv
import hashlib
import json
import runpy
import subprocess
import sys

import section
from groups import fragment, members
from run import here, scratch, compiler_pin

root = here/'prepare'
section.folder = root/'oracle'
plan = runpy.run_path(str(section.folder/'stage.py'))
paths = [here/p for p in plan['support']] + members('prepare')
section.scratch=section.folder/'vectors'
replay, _, _ = section.replay(plan)
driver = (section.folder/'wasm.mjs').read_text()
cmd = """if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi
sed '/^from "/d' *.lsrk > cases.tmp && mv cases.tmp cases.lsrk &&
"$LASER" build cases.lsrk --target=wasm32 --lean --release -o replay.wasm && node wasm.mjs"""
pin = compiler_pin()
target = scratch/'sweep'
target.mkdir(exist_ok=True)
for old in target.glob("*.lsrk"): old.unlink()
files = {}
for i,path in enumerate(paths):
    name = f'{i:02d}-{path.name}'
    files[name] = fragment(path).encode() if path.parent!=root else path.read_bytes()
files['zz-replay.lsrk'] = replay.encode()
files['wasm.mjs'] = driver.encode()
digest = hashlib.sha256((cmd+pin).encode())
digest.update(Path(__file__).read_bytes())
for name, content in files.items():
    digest.update(name.encode())
    digest.update(content)
    (target/name).write_bytes(content)
meta = root/'mutation.json'
table = root/'mutation-sample.tsv'
if sys.argv[1:] == ['run']:
    with table.open('w') as output:
        for i,path in enumerate(paths):
            if path.parent!=root:
                continue
            name = f'{i:02d}-{path.name}'
            sample = scratch/(name+'.tsv')
            proc = subprocess.run(['kmutate',name,'--root','.', '--run',cmd,'--jobs','2',
                                   '--max','40','--out',str(sample)],cwd=target)
            assert proc.returncode in (0,1)
            lines = sample.read_text().splitlines(True)
            assert len(lines)>1
            if output.tell()==0:
                output.write(lines[0])
            output.writelines(line.replace(name, path.name) for line in lines[1:])
            output.flush()
    meta.write_text(json.dumps(dict(pin=pin,inputs=digest.hexdigest(),
        table=hashlib.sha256(table.read_bytes()).hexdigest()),indent=2)+'\n')
proof = json.loads(meta.read_text())
assert proof['inputs']==digest.hexdigest() and proof['pin']==pin, 'rerun check.sh sweep'
assert proof['table']==hashlib.sha256(table.read_bytes()).hexdigest()
with table.open() as f:
    rows = list(csv.DictReader(f,delimiter='\t'))
assert {r['file'] for r in rows}=={p.name for p in paths if p.parent==root}
survivors = [r for r in rows if r['result']!='refused']
if sys.argv[1:]!=['run']:
    with (root/'mutation-survivors.tsv').open() as f:
        reasons={(r['file'],r['line']) for r in csv.DictReader(f,delimiter='\t') if r['reason']}
    for row in survivors:
        assert row['result'].lower()=='survived' and (row['file'],row['line']) in reasons,row
print('Mutants',len(rows),'survivors',sum(r['result']!='refused' for r in rows))
