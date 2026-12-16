"""Rebuild one group's reference, bindings, replays and seeded faults."""
from test_report import checked
import hashlib
import json
import os
from pathlib import Path
import platform
import runpy
from replies import intercept
import shutil
import subprocess as sp
import sys
import tempfile
from seams import stage_shared

def literal(raw):
    return 'b"'+''.join('\\x%02x'%i for i in raw)+'"'

def execute(root, work, mode):
    env=os.environ
    laser=env['LASER']
    commands=[]
    tree=Path(env.get('RUST_TREE','.')).resolve()
    src=tree/'semantics/difftest/src'
    dest=root/'oracle'
    controls=[]
    selected=[]
    def run(*cmd, reject=None, witness=None):
        if root.name!='generate' and cmd[0]=='rustc' and work/'main.rs' in cmd:
            main=work/'main.rs'
            source,count=intercept(main.read_text(),(work/'abi/unit.rs').read_text())
            selected.append(count)
            main.write_text(source)
        command=' '.join(map(str,cmd))
        for name,value in [('BUILD',work),('CARGO_TARGET_DIR',env['CARGO_TARGET_DIR']),('LASER',laser),('RUST_TREE',tree)]:
            command=command.replace(str(value),'$'+name)
        commands.append(command)
        proc=sp.run(cmd,stdout=sp.PIPE,stderr=sp.PIPE)
        if reject:
            if proc.returncode and reject in proc.stderr and (not witness or witness in proc.stderr):
                if selected and cmd[0]==work/'ref':
                    trial=sp.run(cmd,stdout=sp.PIPE,stderr=sp.PIPE,
                        env={**env,'DT_ALTER_REPLY':'1'},timeout=90)
                    commands.append('DT_ALTER_REPLY=1 '+command)
                    if not (trial.returncode and b'changed dt_' in trial.stderr and reject in trial.stderr):
                        raise RuntimeError((command,trial.returncode,trial.stderr[:400]))
                    controls.append(cmd[1])
                return
        elif proc.returncode==0:
            return proc.stdout
        print(proc.stdout[-2000:].decode(errors='replace'),proc.stderr[-3200:].decode(errors='replace'))
        raise RuntimeError(command)
    spec=runpy.run_path(str(dest/'spec.py'))
    info=dict(compiler=env['K_PIN'],exact3=env['EXACT3_PIN'],host=platform.platform(),commands=commands)
    for p in Path('vendor/base').glob('*.lsrk'):
        shutil.copyfile(p,work/p.name)
    shutil.copyfile('shared.lsrk',work/'shared.lsrk')
    if (root/'imports').exists():
        imports=(root/'imports').read_text()
        info['shared']={name:digest for name,digest in stage_shared(work).items()
                        if f'from "{Path(name).name}" import ' in imports}
    paths=[Path(p) for p in spec.get('providers',[])]+[root/p for p in (root/'order').read_text().split()]
    code='\n'.join([spec.get('header','')]+[p.read_text() for p in paths])
    source=work/'unit.lsrk'
    source.write_text(code)
    replay=work/'test.lsrk'
    wasm=work/'test.wasm'
    def build_wasm(body):
        replay.write_text(body)
        obj=json.loads(run(laser,'build',replay,'--target=wasm32','--release','--lean','-o',wasm,'--json'))
        assert obj['ok'] and obj['verification_mode']=='lean4'
        return obj
    if mode!='mutate':
        meta=json.loads(run(laser,'build',source,'--lean','--release','--emit-abi',work/'abi',
                            '--static-lib',work/'libunit.a','--json'))
        assert meta['ok'] and meta['verification_mode']=='lean4'
        info.update(approved=meta['lean_approved'],residual=meta['lean_total']-meta['lean_approved'],
                    source_sha256=hashlib.sha256(code.encode()).hexdigest())
    vectors=dest/'vectors.txt'
    if mode in ('','harvest'):
        info['rustc']=run('rustc','--version').decode().strip()
        spec['reference'](run,work,src,dest,info)
        if root.name!='generate':
            assert selected==[len(controls)] and controls==info['bypasses']
            info['reply_controls']=controls
        raw=(work/'vectors.txt').read_bytes()
        if mode=='harvest':
            vectors.write_bytes(raw)
        assert vectors.read_bytes()==raw, 'Rust vectors differ'
    data=vectors.read_text().splitlines()
    info['vectors']=len(data)
    info['vectors_sha256']=hashlib.sha256(vectors.read_bytes()).hexdigest()
    tests=spec['replay'](data,literal)
    build_wasm(code+'\n'+tests)
    info['wasm']=int(run('node','oracle/wasm.js',wasm))
    if 'guards' in spec:
        info['abi_guards']=spec['guards'](run,wasm)
    if mode=='mutate': return
    report=json.loads(run(laser,'test',replay,'--pilot-fuel','200000000','--json'))
    checked(report,replay)
    assert report['ok'] and len(report['arms'])==3 and report['passed']==info['wasm']>0
    info.update(tests=report['passed'],arms=report['arms'],refused=[])
    print(root,{k:v for k,v in info.items() if k!='commands'},flush=True)
    for old,new in spec['faults']:
        assert code.count(old)==1,old
        build_wasm(code.replace(old,new)+'\n'+tests)
        run('node','oracle/wasm.js',wasm,reject=b'Error: laser_test_dt_')
        info['refused'].append([old,new])
    print(root,'rejected',len(info['refused']),'faults',flush=True)
    if mode in ('','harvest'):
        (root/'evidence.json').write_text(json.dumps(info,indent=2)+'\n')

if __name__=='__main__':
    root=Path(sys.argv[1])
    mode=sys.argv[2] if len(sys.argv)>2 else ''
    assert mode in ('','mutate','k','harvest')
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
        execute(root,Path(work),mode)
