from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile
import session

group = session.group
root = session.root
sys.path.insert(0,str(root/'oracle'))
from test_report import OPTIONS, validate

work=Path(tempfile.mkdtemp(prefix='session.',dir=os.environ['CARGO_TARGET_DIR']))
print('Owner checks', work, flush=True)
os.environ['TMPDIR']=str(work)
report={'sha256':session.build(work)}
laser=session.laser
commands=[]
def run(*args):
    commands.append(' '.join(map(str,args)).replace(str(root),'$root').replace(laser,'$LASER'))
    return subprocess.check_output(args,cwd=work,text=True)
src=session.source(False)
(work/'operations.lsrk').write_text(src)
for target in ('native64','wasm32'):
    proof=json.loads(run(laser,'verify','operations.lsrk','--lean','--json','--target='+target))
    assert proof['ok'] and proof['lean_certify_ok']
    report[target]={key:proof[key] for key in ('verified_fns','lean_total_sites','lean_approved_sites')}
    report[target]['residual_sites']=len(proof['lean_residuals'])
(work/'tests.lsrk').write_text(src+(group/'oracle/owner_test.lsrk').read_text())
report['native']=validate(run(laser,'test','tests.lsrk',*OPTIONS),'tests.lsrk')
run(laser,'build','tests.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm')
report['wasm']=int(run('node',root/'oracle/schedule/wasm.js'))
assert report['native']==report['wasm']
print(report, flush=True)
report['commands']=commands
if len(sys.argv)>1 and sys.argv[1]=='check':
    path=group/'evidence.json'
    data=json.loads(path.read_text())
    data['owner']=report
    path.write_text(json.dumps(data,indent=2)+'\n')
