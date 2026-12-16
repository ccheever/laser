import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path as P

env = os.environ
work = P(env['CARGO_TARGET_DIR']).resolve()/'inventory'
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
vectors = P('oracle/vectors.json')
cargo = 'cargo test --locked --offline -p exact-loop'.split()

def run(args, cwd=None, reject=False, **kw):
    p = subprocess.run(args,cwd=cwd,env={**env,**kw},text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if bool(p.returncode)!=reject:
        print(p.stdout[:1200],p.stdout[-1200:])
        raise RuntimeError(args)
    return p.stdout

def overlay(kind):
    dest = work/kind
    dest.mkdir(exist_ok=True)
    for p in tree.iterdir():
        if p.name not in ['loop','.git','target'] and not (dest/p.name).is_symlink():
            (dest/p.name).symlink_to(p)
    if kind=='capture' and (dest/'loop').exists(): return dest
    if (dest/'loop').exists():
        shutil.rmtree(dest/'loop')
    shutil.copytree(tree/'loop',dest/'loop',symlinks=True)
    return dest

if mode!='fault':
    tree = P(env['RUST_TREE']).resolve()
    import adapter
    if mode=='adapter':
        print(adapter.exercise(run,tree,overlay,work,work/'library',cargo))
        sys.exit()
    root = overlay('capture')
    target = work/'fresh.json'
    lib = root/'loop/src/lib.rs'
    fresh=(tree/'loop/src/lib.rs').read_text()+'\n'+P('oracle/harvest.rs').read_text()
    if lib.read_text()!=fresh: lib.write_text(fresh)
    harvest = cargo+['--lib','inventory_vectors','--','--exact']
    log = run(harvest, root, LO_VECTORS=str(target), CARGO_TARGET_DIR=str(work/'stock'))
    assert '1 passed' in log, log
    if mode=='record':
        shutil.copy(target,vectors)
        sys.exit()
    assert vectors.read_bytes()==target.read_bytes()

def literal(s):
    return 'b"'+''.join('\\x%02x'%x for x in s.encode())+'"'

def tests(rows):
    for i, (kind,*args) in enumerate(rows):
        yield f'pub fn test_lo_inventory_{i}() -> bool:\n\tfacets no_gc, fuel'
        if kind=='path':
            p,d,a,b,c=args
            yield f'\tlet p={literal(p)}'
            yield f'\tif lo_inventory_under(path:p,directory:{literal(d)})!={str(a).lower()}: return false'
            yield f'\tif lo_inventory_validate(p)!={str(b).lower()}: return false'
            yield f'\treturn lo_inventory_input(p)=={str(c).lower()}'
        elif kind=='locks':
            listing,reps,result=args
            yield f'\treturn lo_inventory_replay_locks(list:{literal(listing)},count:{result["locks_found"]},attempts:{result["cargo_checks"]},failures:{len(result["failures"])},reps:{reps},scenario:0,reason:b"",command:b"",fix:b"")'
        elif kind=='lock':
            text,name,answer=args
            yield f'\treturn lo_inventory_expect_graph(s:{literal(text)},name:{literal(name)},answer:{literal(answer or "")},valid:{str(answer is not None).lower()})'
        else:
            raise ValueError(kind)

rows=json.loads(vectors.read_text())
stage=work/'library'
stage.mkdir(exist_ok=True)
for path in P('vendor/base').rglob('*.lsrk'):
    if mode!='fault':
        newest=max(P('../../base/snapshot').glob('[0-9]*'))
        assert path.read_bytes()==(newest/path.relative_to('vendor/base')).read_bytes()
        print(path,newest.name)
    shutil.copy(path,stage)
source='\n'.join(P(p).read_text() for p in P('order').read_text().split())
parts=['fields','number','text','reader']
(stage/'base.lsrk').write_text('\n'.join(line for a in parts for line in (stage/(a+'.lsrk')).read_text().splitlines() if not line.startswith('from "')))
imports=re.findall('^from "(?:text|reader).lsrk" import (.*)$',source,re.M)
source='from "base.lsrk" import '+', '.join(imports)+'\n'+re.sub('^from "(?:text|reader).lsrk" import .*$','',source,flags=re.M)
(stage/'inventory.lsrk').write_text(source)
suite=P('oracle/graph.lsrk').read_text()+P('oracle/locks.lsrk').read_text()+'\n'.join(tests(rows))+'\n'
if mode=='fault':
    import fault
    rows,source,custom=fault.select(rows,source)
    if custom is not None: suite=custom+'\n'+'\n'.join(tests(rows))+'\n'
def exercise(body,reject=False):
    (stage/'replay.lsrk').write_text(body+'\n'+suite)
    result=json.loads(run([laser,'test','replay.lsrk','--json'],stage,reject))
    assert result['entries'][0]['status']=='complete' and len(result['arms'])==3
    assert (result['failed']>0 if reject else result['ok'] and result['passed']>=len(rows))
    return result['passed']
count=exercise(source)
if mode=='fault': sys.exit()
compiler=run([laser,'--version']).strip()
report=dict(group='inventory',host=platform.platform(),exact3=env.get('EXACT3_PIN') or run(['git','rev-parse','HEAD'],tree).strip(),
    laser=re.search('git=(\\w+)',compiler)[1],rustc=run(['rustc','--version']).strip(),
    harvest=' '.join(harvest),vectors=len(rows),test='laser test replay.lsrk --json',passed_per_arm=count)
for target,flags in [('native',['--emit-abi','abi','--static-lib','libinventory.a']),('wasm32',['--target=wasm32','-o','inventory.wasm'])]:
    args=['build','inventory.lsrk','--release','--lean',*flags,'--json']
    r=json.loads(run([laser,*args],stage))
    assert r['ok'] and r['verification_mode']=='lean4'
    report[target]=dict(command='laser '+' '.join(args),approved=r['lean_approved'],residual=r['lean_total']-r['lean_approved'])
shutil.copy(stage/'abi/inventory.rs',stage)
src=tree/'loop/src'
bench='use std::path::{Component,Path};\n'+P('oracle/bench.rs').read_text()
for file,name in [('lib','under'),('lib','validate_path'),('lockfiles','input')]:
    orig=(src/(file+'.rs')).read_text()
    start=orig.index('fn '+name+'(')
    bench+='\n'+orig[start:orig.index('\n}',start)+2]
(stage/'bench.rs').write_text(bench)
run(['rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=inventory'],stage)
raw=run(['./bench'],stage)
report['path_comparisons']=int(raw.splitlines()[0].split('=')[1])
if mode=='bench':
    print(raw)
    P('oracle/bench.csv').write_text('pair,engine,ns,matches\n'+'\n'.join(raw.splitlines()[1:])+'\n')
    sys.exit()
faults=[('directory.len==0','directory.len==1'),('end-start==2','end-start==3'),('Cargo.lock','Cargo.Lock')]
for old,new in faults:
    assert old in source
    exercise(source.replace(old,new,1),True)
report['refused']=[a for a,b in faults]
report['passed']=True
print(report)
P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
