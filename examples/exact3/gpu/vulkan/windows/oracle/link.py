"""Smoke-build the explicit manifests without scanning unlisted files in other groups in scratch."""
import csv
import json
import os
from pathlib import Path
import shutil
import sys

root = Path.cwd().parent
sys.path.insert(0, str(root/'oracle'))
import combined

scratch = Path(os.environ['S'])/'link'
if scratch.exists():
    shutil.rmtree(scratch)
scratch.mkdir()
combined.S = scratch/'build'
combined.S.mkdir()
with (root/'GROUPS.tsv').open() as handle:
    rows = list(csv.DictReader(handle,delimiter='\t'))
assert len(rows)==15
for row in rows:
    group = row['group']
    source = root/group
    target = scratch/group
    target.mkdir()
    names = (source/'join.txt').read_text().splitlines()
    for name in ['join.txt',*names]:
        if name and not name.startswith('#'):
            (target/name).parent.mkdir(exist_ok=True,parents=True)
            shutil.copyfile(source/name,target/name)
    if group=='windows':
        assert {p.name for p in source.glob('*.lsrk')}==set(names)
for name in ['shared','vendor']:
    shutil.copytree(root/name, scratch/name)
for name in ['shared.lsrk','SEAMS.tsv']:
    shutil.copyfile(root/name,scratch/name)
os.chdir(scratch)
result = combined.build(rows)
result['compiler'] = os.environ['K_PIN']
(root/'windows/link-evidence.json').write_text(json.dumps(result,indent=2)+'\n')
