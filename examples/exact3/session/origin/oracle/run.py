import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
from render import replay

env=os.environ
work=Path(env['TMPDIR']).resolve()
root=Path.cwd()
laser=env['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'all'
tree=Path(env.get('RUST_TREE','')).resolve()
def string(*args):
    return subprocess.check_output(args,text=True).strip()
version=string(laser,'--version')
log=dict(host=platform.platform(),rustc=string('rustc','--version'),rust_pin=env['EXACT3_PIN'],
         compiler=version,compiler_pin=re.search('git=([0-9a-f]+)',version)[1])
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
    if mode=='record': path.write_text(actual)
    assert actual==path.read_text()
    stage['drain_vectors']=len(actual.splitlines())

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
code=source+'\n'+replay()
check(code)
seeds=[('slot[0]=0','slot[0]=token'),('not failed','failed')]
for i,(old,new) in enumerate(seeds):
    assert source.count(old)==1
    check(source.replace(old,new)+'\n'+replay(),'seed'+str(i),True)
stage['rejected']=len(seeds)
print(log)
if mode!='k': Path('evidence.json').write_text(json.dumps(log,indent=2)+'\n')
