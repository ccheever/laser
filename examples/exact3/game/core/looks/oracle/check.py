from pathlib import Path
import os, sys, subprocess, json, platform, hashlib, re
here=Path(__file__).resolve().parent
group=here.parent
core=group.parent
work=Path(os.environ['TMPDIR']).resolve()
laser=os.environ['LASER']
mode=sys.argv[1]
def run(*args, cwd=work, **kwargs):
    return subprocess.run(args,cwd=cwd,check=True,text=True,**kwargs)
def join(directory, manifest):
    return ''.join((directory/name).read_text()+'\n' for name in manifest.read_text().splitlines())
lib=join(core,core/'base/join')+join(core/'motion',core/'motion/join')+join(group,group/'join')
(work/'looks.lsrk').write_text(lib)
commands=[]
lean={}
for target in ('native64','wasm32'):
    for args in [['verify','looks.lsrk','--lean','--target='+target,'--json'],
                 ['build','looks.lsrk','--lean','--target='+target,'--release']+
                 (['--static-lib','liblooks.a','--emit-abi','abi'] if target=='native64' else ['-o','looks.wasm'])]:
        commands.append('laser '+' '.join(args))
        log=work/(target+args[0]+'.log')
        with log.open('w') as stream:
            run(laser,*args,stdout=stream)
        if args[0]=='verify':
            data=json.loads(log.read_text())
            assert data['ok'] and data['lean_certify_ok'] and data['verification_mode']=='lean4'
            a,n=data['lean_approved_sites'],data['lean_total_sites']
            lean[target]=dict(approved=a,total=n,residual=n-a)
print(lean,flush=True)
if mode=='build': sys.exit()
game=Path(os.environ['RUST_TREE']).resolve()/'game'
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
artifacts=run('cargo','build','--offline','--locked','-p','exact-game-core','--message-format=json',cwd=game,stdout=subprocess.PIPE).stdout
deps=sorted({f'-Ldependency={Path(p).parent}' for item in map(json.loads,artifacts.splitlines()) for p in item.get('filenames',[])})
(work/'restarts.rs').symlink_to(game/'core/src/restarts.rs')
(work/'record.rs').write_text((here/'record.rs').read_text())
run('rustc','--edition=2021',work/'record.rs','--extern',f'exact_game_core={target}/debug/libexact_game_core.rlib',
    *deps,'-o',work/'record',cwd=game)
raw=run('./record',stdout=subprocess.PIPE).stdout
(work/'vectors.txt').write_text(raw)
assert raw==(here/'vectors.txt').read_text()
tests=[]
for line in raw.splitlines():
    r,s,op,t,since,tag,tick=map(int,line.split())
    if s==1 and since<0:
        tests.append(f'pub fn test_gc_looks_observer_{r}() -> bool:\n\tvar a: FixedArray[u64, 16]=fixed_new()')
    if since<0:
        for code,arg in [(min(op,1),s)]+([(2,t)] if op>=2 else []):
            tests.append(f'\tif gc_looks_restart_step(edit s: a.as_mut_slice(), op: {code}, arg: {arg}, serial: 0, present: false, separate: false)!=0: return false')
    if since!=-2:
        tests.append(f'\tif gc_looks_restart_step(edit s: a.as_mut_slice(), op: 3, arg: {max(0,since)}, serial: {s}, present: {str(since>=0).lower()}, separate: false)!={tag}: return false')
        if tag==1: tests.append(f'\tif a[15]!={tick}: return false')
    if s==16 and since==13: tests.append('\treturn true')
replay='\n'.join(tests)+'\n'
def test(body,mutant=False):
    (work/'testlooks.lsrk').write_text(body+replay)
    p=subprocess.run([laser,'test','testlooks.lsrk'],cwd=work,text=True,capture_output=True)
    msg=p.stdout+p.stderr
    if mutant and p.returncode and 'FAIL' in msg: return
    print(msg[-1600:],flush=True)
    if mutant or p.returncode: raise ValueError('unexpected test result')
    passed,total=re.search(r'(\d+)/(\d+) passed',msg).groups()
    assert passed==total
    return int(passed)
count=test(lib)
seeds=[('s[5]<tick','s[5]>tick'),('arg<s[3]','arg<=s[3]'),('s[at]<=arg','s[at]<arg'),('s[4]==2','s[4]==9')]
for old,new in seeds:
    assert lib.count(old)==1,old
    test(lib.replace(old,new),True)
pin=os.getenv('COMPILER_PIN') or (Path(os.environ['KPORT'])/'compiler-pin').read_text().strip()
evidence=dict(compiler_pin=pin,exact3_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',host=platform.platform(),
    library_sha256=hashlib.sha256(lib.encode()).hexdigest(),rungs={
    '1':dict(commands=commands,**lean),
    '2':dict(commands=['cargo build --offline --locked -p exact-game-core','rustc oracle/record.rs (see oracle/check.py)','./record','laser test testlooks.lsrk'],
             tests=count,vectors=len(raw.splitlines()),mutations=seeds)})
(group/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
