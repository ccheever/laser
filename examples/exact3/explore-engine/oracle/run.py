from pathlib import Path
import base, join, shutil, hashlib, json, os, platform, re, shlex, subprocess as sp, sys

root = Path.cwd()
env = os.environ
rust = Path(env['RUST_TREE']).resolve()
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target / ('ee_bench' if 'bench' in sys.argv else 'ee_sessions')
work.mkdir(exist_ok=True, parents=True)
laser = env['LASER']
bench = 'bench' in sys.argv
def identity():
    pin=env['K_PIN']
    assert pin==env.get('LASER_PIN',pin)
    assert re.fullmatch('[a-f0-9]{40}',pin)
    version=sp.check_output(['rustc','--version'],text=True,cwd=rust).strip()
    assert version.startswith('rustc 1.100.1 ')
    return dict(compiler_pin=pin, rustc=version,
                compiler_sha256=hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest(),
                lean_checker_sha256=hashlib.sha256(Path(shutil.which(env['LASER_LEAN_CHECK'])).read_bytes()).hexdigest())
if not bench:
    import controls, calls
    controls.verify(controls.sources(),calls.REQUIRED)
tools=identity()
report=dict(base=base.check(),rust_pin=env['EXACT3_PIN'],host=platform.platform(),**tools)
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

def rustc(name,checked=False):
    extra=[]
    if bench:
        extra=['-O','-Cpanic=abort','-L',work,'-lstatic=ee']
    if name=='grammar':
        env['BUILDERS']=str(work/'builders.rs')
        extra=['-O','-L',work,'-lstatic=ee']
    paths=sorted({Path(f).parent for f in artifacts})
    response=work/'search.args'
    response.write_text(''.join('-Ldependency='+str(p)+'\n' for p in paths))
    args=[]
    deps=['exact_explore_engine','exact_explore','exact_model']
    if name=='grammar': deps.extend(['exact_plan','toml'])
    if name=='private':
        extra=['-Coverflow-checks=on','-Cdebug-assertions=off'] if checked else ['-Coverflow-checks=off','-Cdebug-assertions=on']
        deps.extend('exact_plan contract_syntax contract_lower contract_types contract_analyze exact_core_engine exact_engine_api exact_scene exact_kernel_style toml'.split())
    for dep in deps:
        args.extend(['--extern',f'{dep}={rlibs[dep]}'])
    env['K_BINDINGS']=str(work/'ee.rs')
    run('rustc','--edition=2024',(work/'private.rs' if name=='private' else root/f'oracle/{name}.rs'),'@'+str(response),*args,*extra,'-o',work/('checked' if checked else name),cwd=rust)

raw=join.source()
if bench:
    raw=re.sub(r'(?m)^from "fields.lsrk" import [^\n]+', '',raw.split('// Caller supplies one byte')[0])
source=work/'ee.lsrk'
shutil.copyfile('fields.lsrk',work/'fields.lsrk')
source.write_text(raw)
group['fields_sha256']=hashlib.sha256(Path('fields.lsrk').read_bytes()).hexdigest()
group['audit']=join.audit(raw)
proof=json.loads(run(laser,'verify',source,'--lean','--json'))
assert proof['ok'] and proof['lean_certify_ok']
group.update(approved=proof['lean_approved_sites'], residual=proof['lean_total_sites']-proof['lean_approved_sites'],
             source_sha256=hashlib.sha256(raw.encode()).hexdigest())
library()
print('Lean',group['approved'],group['residual'],flush=True)
group=report['oracle']=dict(commands=[])
# Use the same Cargo graph in the benchmark. Selecting only three
# libraries can change feature unification and rebuild the engine.
args=['test','--no-run','--profile','host-dev','-p','exact-explore-engine']
messages=run('cargo',*args,'--locked','--offline','--message-format=json',cwd=rust)
messages=[m for m in map(json.loads,messages.splitlines()) if m['reason']=='compiler-artifact']
artifacts=[f for m in messages for f in m['filenames'] if f.endswith(('.rlib','.so','.dylib','.rmeta'))]
rlibs={m['target']['name']:f for m in messages for f in m.get('filenames',[]) if f.endswith('.rlib')}
if bench:
    rustc('bench')
    print(run(work/'bench'))
    sys.exit()
run('rustc','--edition=2024',root/'oracle/capacity.rs','-o',work/'capacity',cwd=rust)
run(work/'capacity')
import harvest
import targeted
harvest.prepare(rust,work,root)
rustc('private',checked=True)
group['overflow_probe']=run(work/'checked','checked').strip()
assert group['overflow_probe']=='checked multiplication panicked before publication'
rustc('private')
rustc('main')
rustc('grammar')
run('rustc','--edition=2021','-O',root/'oracle/debug_data.rs','-o',work/'debug_data',cwd=rust)
assert run(work/'debug_data')==Path('vendor/kernel/style/debug_data.lsrk').read_text()
group['debug_data_sha256']=hashlib.sha256(Path('vendor/kernel/style/debug_data.lsrk').read_bytes()).hexdigest()
vectors=Path('oracle/replay.lsrk').read_text()+'\n'+run(work/'main')
snapshot=Path('oracle/vectors.txt')
if 'record' in sys.argv: snapshot.write_text(vectors)
assert snapshot.read_text()==vectors,'Rust output drift'
extra=run(work/'private')
private_snapshot=Path('oracle/internal.txt')
if 'record' in sys.argv: private_snapshot.write_text(extra)
assert private_snapshot.read_text()==extra,'Private Rust output drift'
vectors=Path('oracle/private.lsrk').read_text()+Path('oracle/misuse.lsrk').read_text()+Path('oracle/edges.lsrk').read_text()+vectors+extra+join.guards()
group.update(guards=join.guards().count('pub fn test_'),public_cases=snapshot.read_text().count('pub fn test_'),edges=Path('oracle/edges.lsrk').read_text().count('pub fn test_'),private_cases=extra.count('pub fn test_'),misuse=Path('oracle/misuse.lsrk').read_text().count('pub fn test_'),sha256=hashlib.sha256(vectors.encode()).hexdigest())
grammar=json.loads(run(work/'grammar'))
assert grammar['cases_per_entry']>=1000000
print('Grammar',grammar,flush=True)
group['grammar']=grammar
# Avoid running Cargo concurrently with two mutation workers.
sp.run([sys.executable,'oracle/integration.py','suites'],check=True)
group=report['rung2']=dict(commands=[],mutations=[])
tests=work/'vectors.lsrk'
tests.write_text(raw+'\n'+vectors)
group['audit']=join.audit(tests.read_text())
v=json.loads(run(laser,'test',tests,'--native-timeout-ms','3600000','--json'))
assert v['ok'] and set(v['arms'])=={'native-o3','native-asan-ubsan','pilot'}
assert v['passed']==vectors.count('pub fn test_')>0
assert [(e['path'],e['status']) for e in v['entries']]==[(str(tests),'complete')]
print('Replays', v['passed'], v['arms'],flush=True)
group.update(tests=v['passed'],arms=v['arms'])
group.update(targeted.run(laser,work,raw,vectors))
group=report['wasm32']=dict(commands=[])
run(laser,'build',tests,'--target=wasm32','--release','--lean','--wasm-ld-arg','-zstack-size=4194304','-o',work/'ee.wasm')
group['passed']=int(run('node','oracle/wasm.js',work/'ee.wasm'))
assert group['passed']==v['passed']
assert tools==identity()
(work/'differential.json').write_text(json.dumps(report,indent=2)+'\n')
print('Wasm32',group['passed'],flush=True)
sp.run([sys.executable,'oracle/sample.py','run'],check=True)
assert tools==identity()
