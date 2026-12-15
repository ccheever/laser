from pathlib import Path
import hashlib, json, os, platform, re, shlex, subprocess as sp, sys

root = Path.cwd()
env = os.environ
rust = Path(env['RUST_TREE']).resolve()
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target / ('ee_bench' if 'bench' in sys.argv else 'ee')
work.mkdir(exist_ok=True, parents=True)
laser = env['LASER']
profile = 'host-dev' if 'bench' in sys.argv else 'dev'
lib = target / ('debug' if profile == 'dev' else profile)
report = dict(rust_pin=env.get('EXACT3_PIN','fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'),
              compiler_pin=env['K_PIN'], host=platform.platform())
group = report['rung1'] = dict(commands=[])

def run(*cmd, cwd=root, refuse=False):
    line = shlex.join(map(str,cmd))
    for path,token in [(laser,'$LASER'),(str(root),'.'),(str(target),'$CARGO_TARGET_DIR'),(str(rust),'$RUST_TREE')]:
        line = line.replace(path,token)
    group['commands'].append(line)
    p=sp.run(cmd,cwd=cwd,stdout=sp.PIPE,stderr=sp.PIPE,text=True)
    if bool(p.returncode)!=refuse:
        print(p.stdout[:650],p.stdout[-600:],p.stderr[-4000:])
        raise RuntimeError(line)
    return p.stdout

def library():
    run(laser,'build',source,'--release','--lean','--emit-abi',work,'--static-lib',work/'libee.a')

def rustc(name):
    extra=[]
    if profile!='dev':
        extra=['-O','-Cpanic=abort','-L',work,'-lstatic=ee']
    paths=sorted(lib.glob('build/*/*/out'))
    response=work/'search.args'
    response.write_text(''.join('-Ldependency='+str(p)+'\n' for p in [lib/'deps',*paths]))
    args=[]
    for dep in ['exact_explore_engine','exact_explore','exact_model']:
        args.extend(['--extern',f'{dep}={rlibs[dep]}'])
    env['K_BINDINGS']=str(work/'ee.rs')
    run('rustc','--edition=2024',root/f'oracle/{name}.rs','@'+str(response),*args,*extra,'-o',work/name,cwd=rust)

raw='\n'.join(Path(f).read_text() for f in Path('oracle/order').read_text().splitlines())
if profile!='dev': raw=raw.split('\n// Immutable source')[0]
source=work/'ee.lsrk'
source.write_text(raw)
proof=json.loads(run(laser,'verify',source,'--lean','--json'))
assert proof['ok'] and proof['lean_certify_ok']
group.update(approved=proof['lean_approved_sites'], residual=proof['lean_total_sites']-proof['lean_approved_sites'],
             source_sha256=hashlib.sha256(raw.encode()).hexdigest())
library()
print('Lean',group['approved'],group['residual'],flush=True)
group=report['oracle']=dict(commands=[])
args=['test','--no-run','-p','exact-explore-engine'] if profile=='dev' else [
    'build','--profile',profile,'--lib','-p','exact-explore-engine','-p','exact-model','-p','exact-explore']
messages=run('cargo',*args,'--locked','--offline','--message-format=json',cwd=rust)
rlibs={m['target']['name']:f for m in map(json.loads,messages.splitlines()) for f in m.get('filenames',[]) if f.endswith('.rlib')}
if profile!='dev':
    rustc('bench')
    print(run(work/'bench'))
    sys.exit()
rustc('main')
vectors=Path('oracle/replay.lsrk').read_text()+'\n'+run(work/'main')
snapshot=Path('oracle/vectors.txt')
if 'record' in sys.argv: snapshot.write_text(vectors)
assert snapshot.read_text()==vectors,'Rust output drift'
group.update(sha256=hashlib.sha256(vectors.encode()).hexdigest())
group=report['rung2']=dict(commands=[],mutations=[])
tests=work/'vectors.lsrk'
tests.write_text(raw+'\n'+vectors)
v=json.loads(run(laser,'test',tests,'--json'))
assert v['ok'] and set(v['arms'])=={'native-o3','native-asan-ubsan','pilot'}
assert v['passed']==vectors.count('pub fn test_')>0
print(v,flush=True)
group.update(tests=v['passed'],arms=v['arms'])
for row in Path('oracle/mutations.tsv').read_text().splitlines():
    old,new,*prefix=row.split('\t')
    assert old in raw,old
    subset=''.join(f for f in re.split('(?=^pub fn test_)',vectors,flags=re.M)
                   if not f.startswith('pub fn test_') or not prefix or any(f.startswith('pub fn test_ee_'+p) for p in prefix))
    mutant=work/'mutant.lsrk'
    if old.startswith("app!="): assert raw.count(old)==1
    mutant.write_text(raw.replace(old,new,1)+'\n'+subset)
    refused=json.loads(run(laser,'test',mutant,'--json',refuse=True))
    assert refused['failed']>0,row
    group['mutations'].append([old,new,refused['failed']])
    print('refused',old,flush=True)
group=report['wasm32']=dict(commands=[])
run(laser,'build',tests,'--target=wasm32','--release','--lean','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=4194304','-o',work/'ee.wasm')
group['passed']=int(run('node','oracle/wasm.js',work/'ee.wasm'))
assert group['passed']==v['passed']
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
