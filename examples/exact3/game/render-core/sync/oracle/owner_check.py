from pathlib import Path
import json
import re
import os
import subprocess
import sys
import tempfile
import session
import extra

group = session.group
root = session.root
sys.path.insert(0,str(root/'oracle'))
from test_report import OPTIONS, validate

work=Path(tempfile.mkdtemp(prefix='session.',dir=os.environ['CARGO_TARGET_DIR']))
print('Owner checks', work, flush=True)
os.environ['TMPDIR']=str(work)
report={'sha256':session.build(work)}
laser=session.laser
commands=['$LASER build rcsync.lsrk --release --lean --owner RcSyncSession --emit-abi bindings --static-lib librcsync.a']
def run(*args):
    cmd=' '.join(map(str,args)).replace(str(root),'$root').replace(laser,'$LASER')
    cmd=cmd.replace(os.environ['RUST_TREE'],'$RUST_TREE').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    commands.append(cmd.split(' --extern')[0])
    result=subprocess.run(args,cwd=work,text=True,stdout=subprocess.PIPE)
    if result.returncode: raise SystemExit(result.stdout[-3000:])
    return result.stdout
report['vectors'],literal=extra.harvest(work,group,'record' in sys.argv,run)
(work/'owner.rs').write_bytes((group/'oracle/owner.rs').read_bytes())
run('rustc','--edition=2021','-O','owner.rs','-Lnative=.','-lstatic=rcsync','-o','probe')
run('./probe')
# Observe the real generated calls and verify refusal of each independent
# bypass in the same positive binding probe, including diagnostic methods.
session.witness(work/'bindings/rcsync.rs')
(work/'traced_probe.rs').write_text((work/'owner.rs').read_text().replace('bindings/rcsync.rs','bindings/traced.rs'))
run('rustc','--edition=2021','-O','traced_probe.rs','-Lnative=.','-lstatic=rcsync','-o','traced_probe')
run('./traced_probe')
methods=re.findall(r'^\tfn (\w+)',(group/'native/owner.lsrk').read_text(),re.M)
for name in methods:
    entry='rc_owner_'+name
    result=subprocess.run(['./traced_probe'],env=dict(os.environ,RC_CHECK_CALL=entry),cwd=work,
                          stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    assert result.returncode and 'BYPASSED '+entry in result.stdout,entry
    commands.append('RC_CHECK_CALL='+entry+' ./traced_probe')
report['probe_bypasses']=methods
src=session.source(False)
(work/'operations.lsrk').write_text(src)
for target in ('native64','wasm32'):
    proof=json.loads(run(laser,'verify','operations.lsrk','--lean','--json','--target='+target))
    assert proof['ok'] and proof['lean_certify_ok']
    report[target]={key:proof[key] for key in ('verified_fns','lean_total_sites','lean_approved_sites')}
    report[target]['residual_sites']=len(proof['lean_residuals'])
(work/'tests.lsrk').write_text(src+'\nconst RC_SYNC_EXTRA: Slice[u8]='+literal+'\n'+(group/'oracle/owner_test.lsrk').read_text())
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
