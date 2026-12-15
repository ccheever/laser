import hashlib, json, os, platform, re, shlex, subprocess, sys
from pathlib import Path
from prepare import tree, work, original
from integrate import integrate
from framework import framework
import faults

laser = os.environ['LASER']
report = dict(host=platform.platform(), rust_pin=os.environ['EXACT3_PIN'],
              compiler_pin=os.environ['K_PIN'], rung1={}, rung2={}, rung3={})
commands = report['rung1']['commands'] = []
src = work/'aa.lsrk'
archive = work/'libaa.a'
binding = work/'abi/aa.rs'
cargo = ['--locked','--offline','-p','exact-apple-auth']
def providers():
    current=Path('../..')
    base=current/'base/snapshot'
    latest=sorted(p for p in base.iterdir() if p.is_dir())[-1]
    for p in sorted(Path('vendor').glob('*/*.lsrk')):
        crate=p.parent.name
        repo={'base':latest,'oauth':current/'auth/oauth'}.get(crate,current/crate)
        assert p.read_bytes()==(repo/p.name).read_bytes(), f'Changed vendor {p}'
    print('base text snapshot',latest.name)
    report['base_snapshot']=latest.name

def run(*args, cwd=None, negative=False):
    cmd = shlex.join(map(str,args))
    if cwd: cmd = f'(cd {cwd} && {cmd})'
    for key,value in [('LASER',laser),('WORK',work),('CARGO_TARGET_DIR',work.parent),('RUST_TREE',tree),('CRATE',Path.cwd())]:
        cmd = cmd.replace(str(value),'$'+key)
    commands.append(cmd)
    print(cmd, flush=True)
    p = subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if bool(p.returncode) != negative:
        (work/'failed.log').write_text(p.stdout)
        raise RuntimeError(cmd+'\n'+p.stdout[-6000:])
    return p.stdout

from replay import joined as source, cases

def build():
    providers()
    report['rustc']=run('rustc','--version').strip()
    src.write_text(source())
    report['rung1']['sha256']=hashlib.sha256(src.read_bytes()).hexdigest()
    proof=json.loads(run(laser,'verify',src,'--lean','--json'))
    assert proof['ok'] and proof['lean_certify_ok']
    approved=proof['lean_approved_sites']
    report['rung1'].update(approved=approved,residual=proof['lean_total_sites']-approved)
    run(laser,'build',src,'--lean','--release','--emit-abi',binding.parent,'--static-lib',archive)
    os.environ['AA_BINDING']=str(binding)
    os.environ['AA_LIB']=str(work)

def replay():
    global commands
    info=report['rung2']
    commands=info['commands']=[]
    framework(run,info)
    cwd=original()
    run('cargo','build',*cargo,'--release','--example','vectors',cwd=cwd)
    vectors=run(work.parent/'release/examples/vectors')
    saved=Path('oracle/vectors.lsrk')
    (work/'vectors.lsrk').write_text(vectors)
    assert saved.read_text()==vectors, 'different Rust answers in $WORK/vectors.lsrk'
    info['vectors']=vectors.count('pub fn test_aa_')
    info['sha256']=hashlib.sha256(vectors.encode()).hexdigest()
    tests=work/'replay.lsrk'
    data=source()+'\n'+cases()
    tests.write_text(data)
    result=json.loads(run(laser,'test',tests,'--json'))
    assert result['ok'] and result['passed']==data.count('pub fn test_aa_')>0,result
    assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    info.update(arms=result['arms'],tests=result['passed'])
    wasm=work/'replay.wasm'
    run(laser,'build',tests,'--target=wasm32','--lean','--release','-o',wasm)
    info['wasm32']=int(run('node','oracle/wasm.js',wasm))
    assert info['wasm32']==result['passed']
    mutants,keys=faults.program()
    path=work/'mutants.lsrk'
    path.write_text(mutants)
    result=json.loads(run(laser,'test',path,'--json',negative=True))
    assert not result['ok'] and result['passed']==0 and result['failed']==len(keys),result
    info['rejected']=keys
    info['generated']=json.loads(example('direct',cwd))
    assert set(info['generated'])=={'sheet','read','answer','namespace','name'}
    assert all(sum(v)==1000000 and min(v)>0 for v in info['generated'].values())

def example(name,cwd):
    # rustc sees a new metadata key after an external archive change.
    digest=hashlib.sha256(archive.read_bytes()).hexdigest()[:16]
    run('cargo','rustc',*cargo,'--release','--example',name,'--',
        '-Lnative='+str(work),'-lstatic=aa','-Cmetadata='+digest,cwd=cwd)
    return run(work.parent/'release/examples'/name)

def integration():
    global commands
    commands=report['rung3']['commands']=[]
    integrate(run,report)

if __name__=='__main__':
    build()
    if sys.argv[1:]==['bench']:
        print(example('bench',original()),end='')
        sys.exit()
    replay()
    integration()
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
