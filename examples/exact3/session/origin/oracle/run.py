import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
from render import replay

env=os.environ
work=Path(env['TMPDIR']).resolve()
root=Path.cwd()
laser=env['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'all'
if mode not in ('k','bench','all') or len(sys.argv)>2:
    sys.exit('usage: ./check.sh [k|bench]')
if mode!='k' and not env.get('RUST_TREE'): sys.exit('set RUST_TREE to the pinned Rust workspace')
tree=Path(env.get('RUST_TREE','')).resolve()
def string(*args):
    return subprocess.check_output(args,text=True).strip()
version=string(laser,'--version')
log=dict(host=platform.platform(),rustc=string('rustc','--version'),rust_pin=env['EXACT3_PIN'],
         compiler=version,compiler_pin=re.search('git=([0-9a-f]+)',version)[1])
assert log['compiler_pin']==env.get('K_PIN',log['compiler_pin'])
def run(*args,negative=False):
    stage.setdefault('commands',[]).append(' '.join(map(str,args)).replace(laser,'$LASER'))
    p=subprocess.run(args,cwd=work,text=True,stdout=subprocess.PIPE)
    if bool(p.returncode)!=negative:
        print(p.stdout[:800],p.stdout[-600:])
        raise RuntimeError(args)
    return p.stdout

def harvest():
    src=tree/'session/src'
    text=(src/'origin.rs').read_text()
    closure=text.split('observe_end(|| {',1)[1].split('        });',1)[0]
    (work/'read.rs').write_text(closure)
    observed=(src/'origin/observed.rs').read_text()
    (work/'stock.rs').write_text('impl<O: FnOnce(Result<usize, String>)> Observed<O> {\n'+observed[observed.index('    fn observe_end'):])
    shutil.copy('oracle/observe.rs',work)
    run('rustc','--edition=2021','-O','observe.rs')
    actual=run('./observe')
    path=Path('oracle/observe.tsv')
    assert actual==path.read_text()
    stage['drain_vectors']=len(actual.splitlines())
    guard=observed[observed.index('        if !prepared'):observed.index('        let app = app.to_owned')]
    (work/'guard.rs').write_text('{'+guard+'Ok(module)}')
    shutil.copy('oracle/observed_guard.rs',work)
    run('rustc','--edition=2021','-O','observed_guard.rs')
    guards=run('./observed_guard')
    assert guards==Path('oracle/guards.tsv').read_text()
    stage['guard_vectors']=len(guards.splitlines())

def check(code,name='test',negative=False):
    filename=name+'.lsrk'
    (work/filename).write_text(code)
    result=json.loads(run(laser,'test',filename,'--json',negative=negative))
    assert [(e['path'],e['status']) for e in result['entries']]==[(filename,'complete')],result
    assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    if negative:
        assert result['failed']>0 and not result['fuel_exhausted']
        return
    assert result['ok'] and result['passed']==code.count('pub fn test_')>0
    stage.update(passed=result['passed'],arms=result['arms'])
    shutil.copy('oracle/wasm.js',work)
    run(laser,'build',filename,'--lean','--release','--target=wasm32','-o','test.wasm')
    stage['wasm']=int(run('node','wasm.js','test.wasm'))
    assert stage['wasm']==result['passed']

from stage import assemble
source=assemble(work)
(work/'origin.lsrk').write_text(source)
stage=log['rung1']={}
for target in ['native64','wasm32']:
    r=json.loads(run(laser,'verify','origin.lsrk','--lean','--target='+target,'--json'))
    assert r['ok'] and r['lean_certify_ok']
    n=r['lean_approved_sites']
    stage[target]=dict(approved=n,residual=r['lean_total_sites']-n)
run(laser,'build','origin.lsrk','--lean','--release','--emit-abi','.','--static-lib','liborigin.a')
run(laser,'build','origin.lsrk','--lean','--release','--target=wasm32','-o','origin.wasm')
stage=log['rung2']={}
if mode!='k': harvest()
if mode=='bench':
    from bench import measure
    measure(work,run)
    sys.exit()
from adapter.compare import reference, linked, snapshot
from adapter.install import dependency
from generate import generate
from skip import reject_skips
from negative import negative
full=mode=='all'
if full:
    dependency(work)
    shutil.copy('oracle/restart.rs',work)
    run('rustc','--edition=2021','-Awarnings','restart.rs','-L.','-lstatic=origin')
    stage['dependency_command']='$LASER build ost.lsrk --lean --release --emit-abi . --static-lib libost.a'
    reference(tree,work,log)
    stage['generated']=generate(work)
    snapshot(log)
tests=replay()
check(source+'\n'+tests)
stage['omissions']=reject_skips(work,run)
stage['seeds']=negative(source,tests,run,work)
print('Portable',stage['passed'],'Wasm',stage['wasm'],'seeds',len(stage['seeds']),'omissions',stage['omissions']['skipped'],flush=True)
if mode=='k': sys.exit()
snapshot(log)
if full:
    passed=linked(tree,work,log)
    from mutations import sweep
    stage['kmutate']=sweep(work,log['compiler_pin'])
    snapshot(log)
    if not passed or not stage['kmutate']['ok']: sys.exit(1)
