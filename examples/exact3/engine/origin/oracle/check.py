import hashlib, json, os, platform, re, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
from replay import generate
files = ['vendor/store/collection-api/lib','vendor/store/collection-api/digest','types','lib','links','paged','catalog']
src = '\n'.join(Path(f+'.lsrk').read_text() for f in files)
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
commands = []

def run(*args, cwd=work, bad=False, overrides=None):
    cmd = ' '.join(map(str,args)).replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(Path.cwd()),'.').replace(str(Path(env['CARGO_TARGET_DIR'])),'$CARGO_TARGET_DIR')
    options = dict(env, CCC_OVERRIDE_OPTIONS='x-fuse-ld=lld') if args[:2]==(laser,'test') else env
    p = subprocess.run(args, env=dict(options, **(overrides or {})), cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if args[0]=='rustc' and '-o' in args:
        cmd=re.sub(r'(-Ldependency=\S+ )+',r'[Cargo artifact search paths] ',cmd)
    commands.append({'command':cmd,'exit':p.returncode})
    if (p.returncode!=0)!=bad:
        print(cmd,p.stdout[-3000:])
        raise RuntimeError(cmd)
    return p.stdout

def rust(file, release=False, extra=()):
    args=['cargo','build','--offline','--locked','-p','exact-engine-origin','--message-format=json']
    if release: args.append('--release')
    log=run(*args,cwd=tree)
    artifacts=[json.loads(line) for line in log.splitlines() if line.startswith('{')]
    libs={r['target']['name']:p for r in artifacts if r['reason']=='compiler-artifact'
          for p in r['filenames'] if p.endswith('.rlib')}
    run('rustc','--edition=2021',Path('oracle',file+'.rs').resolve(),'-o',file,
        *['-Ldependency='+p for p in sorted({str(Path(f).parent) for r in artifacts if r['reason']=='compiler-artifact' for f in r['filenames']})],
        '--extern','exact_engine_origin='+libs['exact_engine_origin'],*extra)
    return run(work/file,cwd=tree)

from vectors import cases

def replay(source,tests,bad=False):
    (work/'cases.lsrk').write_text(source+tests)
    log=run(laser,'test','cases.lsrk',bad=bad)
    if bad:
        assert 'FAIL test_eo_' in log, log[:800]
        return
    ok,total=map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
    assert ok==total==(source+tests).count('pub fn test_'),log[:400]
    return ok

def library():
    (work/'origin.lsrk').write_text(src)
    log=run(laser,'build','origin.lsrk','--release','--lean','--emit-abi','abi','--static-lib','liborigin.a')
    ok,n,left=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',log).groups())
    assert ok+left==n
    return dict(approved=ok,sites=n,residual=left,sha256=hashlib.sha256(src.encode()).hexdigest())

vectors=Path('oracle/vectors.txt')
trace=Path('oracle/observed.txt').read_text()
if mode=='replay':
    print(replay(src,cases(vectors.read_text())+generate(trace)))
    sys.exit()
tree=Path(env['RUST_TREE'])
rustc=run('rustc','--version').strip()
assert rustc.startswith('rustc 1.100.1 ')
lean=library()
if mode=='bench':
    original=(tree/'engine/origin/src/lib.rs').read_text()
    field=re.search(r'pub const fn field_number.*?\n}',original,re.S)[0]
    (work/'field.rs').write_text(field)
    env.update(EO_ABI=str(work/'abi/origin.rs'),EO_FIELD=str(work/'field.rs'))
    run('rustc','--edition=2021','-O',Path('oracle/bench.rs').resolve(),'-L','.', '-lstatic=origin','-o','bench')
    print(run(work/'bench'),end='')
    sys.exit()
data=rust('reference')
if vectors.exists(): assert vectors.read_text()==data
else: vectors.write_text(data)
import suite
control,events=suite.harvest(run)
tests=cases(data)+generate(trace)
passed=replay(src,tests)
mutations=[('place+1','place+2'),('bits&4','bits&2'),('bits|2','bits|4'),
           ('first[i]=prev','first[i]=0'),('accepted or refused','accepted and refused'),
           ('number>=limit','number>limit'),('if repeated: return 2','if repeated: return 1'),
           ('links&31','links&15'),('links=links|64','links=links|32'),
           ('b"served-v2"','b"served-v3"'),('dst[x+1]=1','dst[x+1]=2')]
for original,wrong in mutations:
    assert src.count(original)==1,original
    replay(src.replace(original,wrong),tests,True)
wasm=run(laser,'build','origin.lsrk','--target=wasm32','--release','--lean','-o','origin.wasm')
ok,n=map(int,re.search(r'LEAN (\d+)/(\d+)',wasm).groups())
lean['wasm']=dict(approved=ok,sites=n,residual=n-ok)
integrated=suite.integrate(run)
assert integrated==control
evidence=dict(host=platform.platform(),rustc=rustc,compiler=env['LASER_PIN'],exact3=env['EXACT3_PIN'],
              rung1=lean,rung2=dict(vectors=len(data.splitlines()),events=events,unique=len(trace.splitlines()),observer=control,passed=passed,mutations=mutations),
              mixed_integration=integrated,rung3=None,commands=commands)
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
print(lean,passed)
