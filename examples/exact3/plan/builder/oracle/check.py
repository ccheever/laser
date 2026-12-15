"""Reproduce the builder observations with the pinned stock library."""
import hashlib
import json
import os
from pathlib import Path
import platform
import shlex
import shutil
import subprocess
import sys
import tempfile

root=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(root/'codec/oracle'))
from source import source

env=os.environ
src=root/'builder'
oracle=src/'oracle'
work=Path(tempfile.mkdtemp(prefix='plan_builder_',dir=env['TMPDIR']))
print(work,flush=True)
laser=env['LASER']
rust=Path(env['RUST_TREE'])
rustc=env['PLAN_RUSTC']
target=Path(env['CARGO_TARGET_DIR'])/'release'
binary=Path(shutil.which(laser))
sha=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
evidence=dict(host=platform.platform(),rungs={'1':[],'2':[]},files={'plan/src/builder.rs':2},
              compiler_pin=env['K_PIN'],compiler_sha256=sha(binary),
              rustc=env['PLAN_TOOLCHAIN'],exact3_pin=env['EXACT3_PIN'])

def run(*cmd,cwd=work,rung=2,negative=False):
    label=shlex.join(list(map(str,cmd)))
    for folder,key in [(work,'WORK'),(root,'PLAN_SRC'),(target.parent,'CARGO_TARGET_DIR'),
                       (laser,'LASER'),(rustc,'PLAN_RUSTC')]:
        label=label.replace(str(folder),'$'+key)
    print(label,flush=True)
    p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    row=dict(command=label,cwd=str(cwd).replace(str(work),"$WORK").replace(str(rust),"$RUST_TREE"),exit=p.returncode)
    evidence['rungs'][str(rung)].append(row)
    if bool(p.returncode)!=negative:
        (work/'failure.log').write_text(p.stdout)
        raise RuntimeError(p.stdout[-1800:])
    if '--json' in cmd:
        info=json.loads(p.stdout)
        if 'arms' in info:
            assert set(info['arms'])=={'native-o3','native-asan-ubsan','pilot'}
            assert bool(info['failed'])==negative and (negative or info['passed']>0)
            row.update({k:info[k] for k in ['passed','failed','arms']})
        else:
            assert info['lean_certify_ok'] and info['verification_mode']=='lean4'
            row.update(approved=info['lean_approved_sites'],sites=info['lean_total_sites'],
                       residual=len(info['lean_residuals']))
    return p.stdout

def test(name,body,mutations=()):
    for suffix,old,new in [('',None,None),*mutations]:
        file=name+suffix+'.lsrk'
        if suffix:
            assert body.count(old)==1,old
        (work/file).write_text(body.replace(old,new) if suffix else body)
        run(laser,'test',file,'--target=native64','--json',negative=bool(suffix))
        if suffix:
            evidence['rungs']['2'][-1]['mutation']=[old,new]

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

def native(name,body):
    file=name+'.lsrk'
    (work/file).write_text(body)
    run(laser,'verify',file,'--target=native64','--lean','--json',rung=1)
    run(laser,'build',file,'--target=native64','--lean','--release','--static-lib',
        'lib'+name+'.a','--emit-abi',name+'abi',rung=1)
    env['BUILDER_BINDINGS']=str(work/(name+'abi')/(name+'.rs'))
    run(rustc,'--edition=2021','-O','-Cpanic=abort',oracle/(name+'.rs'),
        '--extern','exact_plan='+str(target/'libexact_plan.rlib'),*flags,
        '-L.','-lstatic='+name,'-o',name)
    return run('./'+name).strip()

output=run('cargo','build','--release','--offline','--locked','-p','exact-plan','--message-format=json',cwd=rust)
libs=[Path(path) for line in output.splitlines() if line.startswith('{')
      for path in json.loads(line).get('filenames',[]) if path.endswith('.rlib')]
flags=['-Ldependency='+str(p) for p in sorted({p.parent for p in libs})]
body=source((oracle/'intern.lsrk').read_text())
count=int(native('intern',body))
assert count==1050624
data=work/'intern.bin'
evidence['pool_calls']=dict(each=count,batches=4096,truncated=4096,sample=sha(data))
test('pools',body+f"""
pub fn test_plan_builder_pools() -> bool:
	facets no_gc, fuel
	return plan_builder_observe({literal(data.read_bytes())})==0
""",[
    ('_old','if same: return id','if same and id==0: return id'),
    ('_body','if id!=PLAN_NONE: return PlanCode(offset: bodies.at(id).offset, len: body.len)',
     'if id==PLAN_NONE: return PlanCode(offset: 0, len: body.len)'),
    ('_data','len: bytes.len-offset','len: bytes.len-offset+1')])
from samples import samples
run('python3',root/'oracle/format_inputs.py','builder')
folder=work/'format-inputs'
report=json.loads((folder/'builder.json').read_text())
assert report==json.loads((root/'oracle/builder_hashes.json').read_text())
replay=source((oracle/'replay.lsrk').read_text())
actual=json.loads(native('replay',replay))
names='str primitive list list_with_maximum option record string_enum code constant query_param theme_entry theme_token'.split()
assert len(actual)==len(names) and dict(zip(names,actual))==report['operations']
evidence['observations']=report
test('rows',source((oracle/'rows.lsrk').read_text()),[
    ('_member','first: i+1, second: PLAN_NONE','first: i, second: PLAN_NONE'),
    ('_maximum','value: as_u64(maximum)','value: 0')])
test('bounds',source((oracle/'bounds.lsrk').read_text()),[
    ('_tag','if invalid and not plan_builder_present','if not invalid and not plan_builder_present'),
    ('_validate','let supplied=(bits>>32)!=0 or','let supplied=(bits>>32)==0 or'),
    ('_presence','if id==PLAN_NONE: return PLAN_BUILDER_INVALID_ID','if id==PLAN_NONE: return 4294967295')])
test('steps',replay+'\n'.join(samples(folder,literal)))
test('finish',source((oracle/'finish.lsrk').read_text()))
run(rustc,'--edition=2021','-O','-Cpanic=abort',oracle/'scenario.rs',
    '--extern','exact_plan='+str(target/'libexact_plan.rlib'),*flags,'-o','scenario')
run('./scenario')
sample=work/'scenario.bin'
scenario=source('const PLAN_SCENARIO: Slice[u8]='+literal(sample.read_bytes())+'\n'+
                (oracle/'scenario.lsrk').read_text())
evidence['scenario']=dict(bytes=sample.stat().st_size,sha256=sha(sample))
(work/'scenario.lsrk').write_text(scenario)
run(laser,'verify','scenario.lsrk','--target=native64','--lean','--json',rung=1)
test('scenario',scenario,[
    ('_order','let at=looks.len-1-i','let at=i'),
    ('_initial','initial.len!=0 and args.len==0','initial.len!=0 and args.len>0'),
    ('_gate','if keyed:\n','if not keyed:\n')])
from integrate import integrated
integrated(run,work,oracle,rust,evidence)
evidence['files']['plan/src/builder.rs']=3
assert evidence['compiler_sha256']==sha(binary)
assert evidence['compiler_pin']==(Path(env['KPORT'])/'compiler-pin').read_text().strip()
evidence['ok']=True
(src/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
