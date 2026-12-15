"""Shared driver for the two crates of this lane. Run from either crate."""
from pathlib import Path
import hashlib, os, platform, shlex, shutil, subprocess as sp, sys, json, re

root = Path.cwd()
lane = Path(os.environ['LANE_ROOT'])
rust = lane/'rust'
actor = root.name == 'actor-api'
crate = 'exact-data-actor-api' if actor else 'exact-explore'
name = 'actor' if actor else 'explore'
work = lane/'scratch'/name
work.mkdir(exist_ok=True)
laser = os.environ['LASER']
target = Path(os.environ['CARGO_TARGET_DIR'])/'release'
evidence = dict(rust_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
                compiler_pin=(Path(os.environ['KPORT'])/'compiler-pin').read_text().strip(),
                host=platform.platform(), entry='./check.sh')
def group(key):
    global results
    results = evidence[key] = dict(commands=[])
def run(*cmd, refuse=False, **kw):
    results['commands'].append(shlex.join(list(map(str,cmd))).replace(laser,'$LASER').replace(str(lane),'$LANE_ROOT'))
    p=sp.run(cmd,stdout=sp.PIPE,stderr=sp.STDOUT,text=True,**kw)
    if (p.returncode==0)==refuse:
        print(p.stdout[-4000:])
        raise RuntimeError(results['commands'][-1])
    return p.stdout

def source():
    return '\n'.join(Path(f).read_text() for f in Path('oracle/order').read_text().splitlines())
def compile_k(src):
    run(laser,'build',src,'--release','--lean','--emit-abi',work,'--static-lib',work/f'lib{name}.a')
def rustc(src,out,link=False):
    args=[]
    for dep in [crate,'exact-model']:
        lib=dep.replace('-','_')
        args+=['--extern',f'{lib}={target}/lib{lib}.rlib']
    if link:
        args+=['-L',work,'-l',f'static={name}']
    for d in target.glob('build/*/*/out'):
        args+=['-L','dependency='+str(d)]
    run('rustc','--edition=2021','-Cpanic=abort','-Clto=thin','-O',root/src,'-L','dependency='+str(target/'deps'),*args,'-o',out,cwd=rust)
def main():
    group('oracle')
    run('cargo','build','--offline','--locked','--release','--lib','-p',crate,'-p','exact-model',cwd=rust)
    raw=source()
    src=work/(name+'.lsrk')
    src.write_text(raw)
    if sys.argv[1:]==['bench']:
        compile_k(src)
        rustc('oracle/bench.rs',work/'bench',True)
        print(run('/usr/bin/time','-l',work/'bench'))
        return
    rustc('oracle/main.rs',work/'oracle')
    vectors=(Path('oracle/replay.lsrk').read_text() if Path('oracle/replay.lsrk').exists() else '')+'\n'+run(work/'oracle')
    snapshot=Path('oracle/vectors.txt')
    if sys.argv[1:]==['record']:
        snapshot.write_text(vectors)
    assert snapshot.read_text()==vectors,'Rust vector drift'
    results.update(vectors_sha256=hashlib.sha256(vectors.encode()).hexdigest(),cases=vectors.count('pub fn test_'))
    group('rung1')
    results['source_sha256']=hashlib.sha256(raw.encode()).hexdigest()
    proof=json.loads(run(laser,'verify',src,'--lean','--json'))
    assert proof['ok'] and proof['lean_certify_ok']
    results.update(approved=proof['lean_approved_sites'],residual=proof['lean_total_sites']-proof['lean_approved_sites'])
    compile_k(src)
    group('rung2')
    tests=work/'vectors.lsrk'
    tests.write_text(raw+'\n'+vectors)
    v=json.loads(run(laser,'test',tests,'--json'))
    assert v['ok'] and set(v['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    assert v['passed']==tests.read_text().count('pub fn test_')>0
    results.update(tests=v['passed'],arms=v['arms'],mutations=[])
    print(name, v,flush=True)
    for line in Path('oracle/mutations.tsv').read_text().splitlines():
        old,new=line.split('\t')
        assert old in raw,old
        mutant=work/'mutant.lsrk'
        mutant.write_text(raw.replace(old,new,1)+'\n'+vectors)
        failed=json.loads(run(laser,'test',mutant,'--json',refuse=True))
        assert failed['failed']>0,line
        results['mutations'].append([old,new,failed['failed']])
        print('refused',old,flush=True)
    group('wasm32')
    run(laser,'build',tests,'--target=wasm32','--release','--lean','-o',work/'vectors.wasm')
    results['passed']=int(run('node',Path(__file__).with_name('wasm.js'),work/'vectors.wasm'))
    assert results['passed']==v['passed']
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
main()
