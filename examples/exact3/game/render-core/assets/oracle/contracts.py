"""Compare against the unmodified contracts omitted from the lead's join."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

assets=Path(__file__).resolve().parents[1]
root=assets.parent
sys.path.insert(0,str(root/'oracle'))
from providers import index_data
from group import source
from test_report import OPTIONS,validate

work=Path(tempfile.mkdtemp(dir=os.environ['CARGO_TARGET_DIR'],prefix='asset-contracts.'))
os.environ['TMPDIR']=str(work)
shared=root/'shared/contracts'
joined=source(assets)+'\n'+index_data()
for name in ['reach','passes','writer']:
    joined+='\n'+re.sub('^from .*','',(shared/(name+'.lsrk')).read_text(),flags=re.M)
joined+='\n'+(assets/'oracle/contracts.lsrk').read_text()
(work/'tests.lsrk').write_text(joined)
laser=os.environ['LASER']
def run(*args):
    return subprocess.check_output(args,cwd=work,text=True)
count=validate(run(laser,'test','tests.lsrk',*OPTIONS),'tests.lsrk')
run(laser,'build','tests.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm')
assert count==int(run('node',root/'oracle/schedule/wasm.js'))==3
if __name__=='__main__' and len(sys.argv)==1:
    path=assets/'evidence.json'
    data=json.loads(path.read_text())
    data['contracts']=dict(command='python3 oracle/contracts.py',tests=count,arms=3,wasm=count,
                           sha256=hashlib.sha256(joined.encode()).hexdigest())
    path.write_text(json.dumps(data,indent=2)+'\n')
