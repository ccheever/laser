"""Capture the ignored allocation regression and return Cargo's actual test status."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

root = Path(os.environ['RUST_TREE'])
out = Path.cwd()
tree = out/'workspace'
tree.mkdir()
for child in root.iterdir():
    if child.name not in ('plan','.git','target'):
        (tree/child.name).symlink_to(child)
shutil.copytree(root/'plan',tree/'plan')
test = tree/'plan/tests/collection_allocation.rs'
source = test.read_text()
prefix,case = source.split('fn damaged_tail_allocates_no_full_body_copy()')
marker = 'let (_, allocations) = WATCH.with(|watch| watch.replace((0, 0)));'
assert case.count(marker)==1
probe = '''
    let directory = std::path::PathBuf::from(std::env::var_os("PLAN_DAMAGED").unwrap());
    std::fs::write(directory.join("whole.bin"), &bytes).unwrap();
    std::fs::write(directory.join("damaged.bin"), &input).unwrap();
    let diagnostic = format!("{:?}", result.as_ref().err());
    std::fs::write(directory.join("diagnostic.txt"), diagnostic).unwrap();
    std::fs::write(directory.join("counts.txt"), format!("{damaged_len} {allocations}")).unwrap();
'''
text = prefix+'fn damaged_tail_allocates_no_full_body_copy()'+case.replace(marker,marker+probe)
assert text.replace(probe,'')==source
test.write_text(text)
cmd = ['cargo','test','--offline','--locked','-p','exact-plan','--test','collection_allocation',
       '--','--ignored','--exact','damaged_tail_allocates_no_full_body_copy']
env = dict(os.environ,PLAN_DAMAGED=str(out))
proc = subprocess.run(cmd,cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
(out/'cargo.log').write_text(proc.stdout)
print(proc.stdout,flush=True)
if (out/'counts.txt').exists():
    size,count = map(int,(out/'counts.txt').read_text().split())
    whole = (out/'whole.bin').read_bytes()
    damaged = (out/'damaged.bin').read_bytes()
    at = 16+int.from_bytes(whole[12:16],'little')
    assert int.from_bytes(whole[at:at+4],'little')==size+1==len(whole)-at-4
    assert damaged==whole[:at]+size.to_bytes(4,'little')+whole[at+4:-1]
    diagnostic = (out/'diagnostic.txt').read_text()
    assert diagnostic=='Some(Format(Truncated { needed: 4, available: 3 }))',diagnostic
    record = dict(command=cmd,exit=proc.returncode,body_size=size,allocations=count,
                  diagnostic=diagnostic,sha256=hashlib.sha256(damaged).hexdigest())
    (out/'damaged.json').write_text(json.dumps(record,indent=2)+'\n')
    print(record,flush=True)
elif not proc.returncode:
    raise RuntimeError('Ignored fixture did not run')
sys.exit(proc.returncode)
