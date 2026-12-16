"""Rebuild a mutated unit against the last Rust-harvested replay for that group."""
from pathlib import Path
import os
import re
import subprocess
import sys
import tempfile

group=sys.argv[1]
test=Path(sys.argv[2])
root=Path.cwd()
if group not in ('schedule','storage'):
    sys.path.insert(0,str(root/'oracle'))
    if group=="device":
        from device_group import source
    else:
        from group import source
    names=[]
    production='unit.lsrk'
elif group=='storage':
    sys.path.insert(0,str(root/'oracle'))
    from providers import pose_math,index_data
    names=(root/group/'sources.order').read_text().split()
    production='storage.lsrk'
else:
    assert group=='schedule'
    names=['builders.lsrk','projection.lsrk','depth_fit.lsrk']
    production='rc.lsrk'
reference=(test/production).read_text()
suite=(test/'tests.lsrk').read_text()
assert suite.startswith(reference)
src=source(root/group) if production=='unit.lsrk' else (root/'types.lsrk').read_text()
for name in names:
    if name=='index.lsrk': src+='\n'+index_data()
    if name=='endpoints.lsrk': src+='\n'+pose_math()
    src+='\n'+re.sub(r'^from .*','',(root/group/name).read_text(),flags=re.M)
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
    (Path(d)/'tests.lsrk').write_text(src+suite[len(reference):])
    subprocess.run([os.environ['LASER'],'build','tests.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm'],cwd=d,check=True)
    subprocess.run(['node',root/('storage/oracle/wasm.js' if group=='storage' else 'oracle/schedule/wasm.js')],cwd=d,check=True)
