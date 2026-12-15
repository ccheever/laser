from pathlib import Path
import hashlib, json, os, platform, re, shlex, subprocess as sp, sys

root = Path.cwd()
env = os.environ
rust = Path(env['RUST_TREE']).resolve()
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target / ('ee_bench' if 'bench' in sys.argv else 'ee_native')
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
    deps=['exact_explore_engine','exact_explore','exact_model']
    if name=='private':
        deps.extend('exact_plan contract_syntax contract_lower contract_types contract_analyze exact_core_engine exact_engine_api exact_scene exact_kernel_style toml'.split())
    for dep in deps:
        args.extend(['--extern',f'{dep}={rlibs[dep]}'])
    env['K_BINDINGS']=str(work/'ee.rs')
    run('rustc','--edition=2024',(work/'private.rs' if name=='private' else root/f'oracle/{name}.rs'),'@'+str(response),*args,*extra,'-o',work/name,cwd=rust)

raw='\n'.join(Path(f).read_text().replace('from "fields.lsrk" import base_Decimal, base_Width','') for f in Path('oracle/order').read_text().splitlines())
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
import harvest
import mutate
harvest.prepare(rust,work,root)
rustc('private')
rustc('main')
vectors=Path('oracle/replay.lsrk').read_text()+'\n'+run(work/'main')
snapshot=Path('oracle/vectors.txt')
if 'record' in sys.argv: snapshot.write_text(vectors)
assert snapshot.read_text()==vectors,'Rust output drift'
extra=run(work/'private')
private_snapshot=Path('oracle/internal.txt')
if 'record' in sys.argv: private_snapshot.write_text(extra)
assert private_snapshot.read_text()==extra,'Private Rust output drift'
vectors=Path('oracle/private.lsrk').read_text()+Path('oracle/misuse.lsrk').read_text()+vectors+extra
group.update(public_cases=snapshot.read_text().count('pub fn test_'),private_cases=extra.count('pub fn test_'),misuse=Path('oracle/misuse.lsrk').read_text().count('pub fn test_'),sha256=hashlib.sha256(vectors.encode()).hexdigest())
group=report['rung2']=dict(commands=[],mutations=[])
tests=work/'vectors.lsrk'
tests.write_text(raw+'\n'+vectors)
v=json.loads(run(laser,'test',tests,'--json'))
assert v['ok'] and set(v['arms'])=={'native-o3','native-asan-ubsan','pilot'}
assert v['passed']==vectors.count('pub fn test_')>0
print(v,flush=True)
group.update(tests=v['passed'],arms=v['arms'])
group['mutations']=mutate.run_all(laser,work,raw,vectors,run)
group=report['wasm32']=dict(commands=[])
run(laser,'build',tests,'--target=wasm32','--release','--lean','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=4194304','-o',work/'ee.wasm')
group['passed']=int(run('node','oracle/wasm.js',work/'ee.wasm'))
assert group['passed']==v['passed']
(work/'differential.json').write_text(json.dumps(report,indent=2)+'\n')
