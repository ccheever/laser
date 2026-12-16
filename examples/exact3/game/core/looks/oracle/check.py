import private, parity, observer, scalar, shared, link
from publications import projection
from rows import rows
from limits import limit
from pathlib import Path
import csv, os, sys, subprocess, json, platform, hashlib, re, shutil
here=Path(__file__).resolve().parent
group=here.parent
core=group.parent
work=Path(os.environ['TMPDIR']).resolve()
laser=os.environ['LASER']
def fingerprint():
    pin=os.getenv('K_PIN') or os.getenv('LASER_PIN') or os.getenv('COMPILER_PIN')
    if not pin: raise RuntimeError('Set K_PIN or LASER_PIN to the compiler commit')
    binary=Path(shutil.which(laser)).resolve()
    checker=Path(shutil.which(os.environ['LASER_LEAN_CHECK'])).resolve()
    # Check a shared installation even when the caller supplied only
    # absolute tool paths. Separate historical installations keep their pin.
    for root in binary.parents:
        if (root/'tools/laser/target/release/laser')!=binary: continue
        installed=root/'compiler-pin'
        if installed.exists() and installed.read_text().strip()!=pin:
            raise RuntimeError('stale compiler revision for shared installation')
    return (pin, *(hashlib.sha256(path.read_bytes()).hexdigest() for path in (binary,checker)))
def provenance():
    # A portable source archive can run without a .git directory.
    revision=None
    if (core.parents[3]/'.git').exists():
        def git(*args):
            return subprocess.check_output(['git',*args],cwd=core,text=True).strip()
        if not git('status','--porcelain','--','.'):
            revision=git('rev-parse','HEAD')
    h=hashlib.sha256()
    for path in sorted([group/'check.sh',group/'join',group/'coverage.csv',
                        *group.glob('*.lsrk'),*(group/'oracle').rglob('*')]):
        if path.is_file() and '__pycache__' not in path.parts:
            h.update(str(path.relative_to(group)).encode()+b'\0'+hashlib.sha256(path.read_bytes()).digest())
    return dict(revision=revision,looks_inputs_sha256=h.hexdigest())
source=provenance()
identity=fingerprint()
print('compiler',*identity,flush=True)
mode=sys.argv[1]
if mode not in ('build','test','check','bench','scan'): raise SystemExit('usage: ./check.sh [build|test|bench|scan]')
def run(*args, cwd=work, **kwargs):
    return subprocess.run(args,cwd=cwd,check=True,text=True,**kwargs)
def source_text(path):
    if path == core/'world/vendor/game/store/types.lsrk':
        return shared.with_meter(path.read_text())
    return path.read_text()
def join(directory, manifest, exclude=()):
    return ''.join(source_text(directory/name)+'\n' for name in manifest.read_text().splitlines()
                   if str((directory/name).relative_to(core)) not in exclude)
base=join(core,core/'base/join')
# Include the current traversal helper once, in PLAN's provider order.
data=(core/'base/data.join').read_text().splitlines()
from base import wire_provider
lib=base+join(core,core/'base/data.join')+wire_provider.source(core,False)
lib+=shared.joined(looks=True,meter=True,reads=True)
# Content and World now call the shared save parser and the live recorder.
for name in ('tree/api.lsrk','saves/head.lsrk','saves/parse.lsrk','shared/parsed.lsrk'):
    lib+=shared.internal(core/name)+'\n'
plan=(core/'saves/plan.lsrk').read_text()
lib+=plan[plan.index('pub fn gc_saves_name('):].split('\n\n',1)[0]+'\n'
lib+=''.join(join(core/name,core/name/'join',data) for name in ('delivery','schema','motion','world','reads','content','looks'))
declared=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',lib,re.M)
assert len(declared)==len(set(declared))
missing=set(re.findall(r'\b((?:gd|gc)_\w+)\(',lib))-set(declared)
assert not missing,sorted(missing)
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
if fingerprint()!=identity: raise RuntimeError('compiler changed during build')
link.build(work)
commands.append('laser build session.lsrk --owner GcLooksProjection --lean --release --emit-abi abi --static-lib ../libprojection.a')
projection_digest=hashlib.sha256((work/'projection/session.lsrk').read_bytes()).hexdigest()
if mode=='build': sys.exit()
# In addition to PLAN's flat join, check the imports and nested value
# layouts through a real module boundary.
for path in (here/'graph.lsrk',group/'lifecycle.lsrk'):
    shutil.copyfile(path,work/path.name)
graph_count=parity.check(laser,work,'graph.lsrk')
tree=Path(os.environ['RUST_TREE']).resolve()
game=tree/'game'
with (group/'coverage.csv').open() as stream:
    rows_claimed=list(csv.DictReader(stream))
assert len(rows_claimed)==len({r['rust_path'] for r in rows_claimed})
for r in rows_claimed:
    assert int(r['rust_lines'])==(tree/r['rust_path']).read_bytes().count(b'\n'),r['rust_path']
    assert all((core/p).is_file() for p in r['k_paths'].split())
    if r['kind']=='test': assert r['status']=='replayed'
    if r['status']=='complete': assert r['rung']=='3'
artifacts=run('cargo','build','--offline','--locked','-p','exact-game-core','--message-format=json',cwd=game,stdout=subprocess.PIPE).stdout
files=[Path(p) for item in map(json.loads,artifacts.splitlines()) if item['reason']=='compiler-artifact' for p in item['filenames']]
deps=sorted({f'-Ldependency={p.parent}' for p in files})
rlib,=[p for p in files if p.name.startswith('libexact_game_core') and p.suffix=='.rlib']
(work/'restarts.rs').symlink_to(game/'core/src/restarts.rs')
if mode=='bench':
    (work/'bench.rs').write_text((here/'bench.rs').read_text())
    run('rustc','--edition=2021','-O','-Coverflow-checks=yes',work/'bench.rs','--extern',
        f'exact_game_core={rlib}',*deps,'-Lnative='+str(work),'-lstatic=looks','-o',work/'bench',
        cwd=game,env=dict(os.environ,LOOKS_ABI=str(work/'abi/looks.rs')))
    run('./bench')
    sys.exit()
(work/'publications.rs').write_text((game/'core/tests/publications.rs').read_text()+'\n'+(here/'publications.rs').read_text())
(work/'hints.rs').write_text((game/'core/tests/hints.rs').read_text()+'\n'+(here/'hints.rs').read_text())
(work/'tracks.rs').write_text((here/'tracks.rs').read_text())
(work/'limits.rs').write_text((here/'limits.rs').read_text())
(work/'declaration.rs').write_text((here/'adapter/limit.rs').read_text().split('fn publication_limit')[0])
(work/'names.rs').write_text((here/'names.rs').read_text())
(work/'record.rs').write_text((here/'record.rs').read_text()+
    '\n#[allow(dead_code,unused_imports)] mod gc { include!("abi/looks.rs"); }\n')
run('rustc','--edition=2021',work/'record.rs','--extern',f'exact_game_core={rlib}',
    *deps,'-o',work/'record',cwd=game,env=dict(os.environ,CARGO_PKG_NAME='exact-game-core'))
raw=run('./record',stdout=subprocess.PIPE).stdout
(work/'vectors.txt').write_text(raw)
assert raw==(here/'vectors.txt').read_text()
tests=[]
for line in raw.splitlines():
    if line[0] in 'HROKTAVDEJF': continue
    if line.startswith('P '):
        tests.extend(limit(line,len(tests)))
        continue
    if line.startswith("N "):
        _,fault,i,op,key,want,cost,shift=line.split()
        if i=='0':
            tests.append(f'pub fn test_gc_looks_names_{fault}() -> bool:\n\tvar s: FixedArray[u64, 64]=fixed_new()\n\tvar b: FixedArray[u8, 64]=fixed_new()')
        if i=='12' and fault!='0':
            tests.append(f'\tif gc_looks_name_op(edit s: s.as_mut_slice(), edit bytes: b.as_mut_slice(), name: b"", op: {3+int(fault)}, value: 0)!=0: return false')
        tests.append(f'\tif not gc_looks_check_name(edit s: s.as_mut_slice(), edit b: b.as_mut_slice(), op: {op}, key: {key}, v: {i}, want: {int(want)%(2**64)}, comparisons: {cost}, shifted: {shift}): return false')
        if i=='51': tests.append('\treturn true')
        continue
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
replay=(here/'limit_tests.lsrk').read_text()+(here/'name_tests.lsrk').read_text()+'\n'.join(tests)+'\n'
replay+=(here/'row_tests.lsrk').read_text()+'\n'.join(rows(raw))+'\n'
replay+='\n'.join(projection(raw))+'\n'
import generated, refusals
projection_trace=link.trace(game,work,rlib,deps,'original',os.environ)
refusal_cases=refusals.check(game,work,rlib,deps)
observer_cases=observer.check(game,work,rlib,deps)
differential=generated.check(game,work,rlib,deps)
records,private_cases=private.harvest(game,work)
assert records==(here/'private.txt').read_text()
replay+=(here/'incremental.lsrk').read_text()+(here/'proof_tests.lsrk').read_text()+(here/'summary_tests.lsrk').read_text()+'\n'.join(private.replay(records))+'\n'
def test(body):
    (work/'testlooks.lsrk').write_text(body+replay)
    return parity.check(laser,work,'testlooks.lsrk')
# ProbeScene additionally exercises the frame owner and its dependency recorder.
replay_lib=base+scalar.extensions()+link.provider()+scalar.providers()+scalar.dispatch()+scalar.index()+scalar.codec()+(core/'motion/sampling.lsrk').read_text()+'\n'+join(group,group/'join')
replay_lib+=(core/"reads/recorder.lsrk").read_text()+"\n"
replay_lib+="".join((core/"frames"/name).read_text()+"\n" for name in (core/"frames/join").read_text().splitlines() if name!="keys.lsrk")
(work/'replay_lib.lsrk').write_text(replay_lib)
count=test(replay_lib)
(work/'replay.lsrk').write_text(replay_lib+replay.replace('pub fn test_gc_looks_', '@export_abi\npub fn test_gc_looks_'))
run(laser,'build','replay.lsrk','--target=wasm32','--release','--lean','-o','replay.wasm',stdout=(work/'wasm_tests.log').open('w'))
run('node',here/'wasm.mjs',str(count))
import fixtures
extra=fixtures.check(replay_lib,game,work,rlib,deps,records,laser)
if fingerprint()!=identity: raise RuntimeError('compiler changed during replay')
(work/'replay.json').write_text(json.dumps(dict(compiler_pin=identity[0],compiler_sha256=identity[1],lean_checker_sha256=identity[2],
    library_sha256=hashlib.sha256(lib.encode()).hexdigest(),fixtures=extra,import_tests=graph_count,tests=count,wasm_tests=count)))
if mode=='scan':
    run(sys.executable,here/'scan.py',work)
if mode in ('test','scan'): sys.exit()
from mutations import mutate
# The overlay and mutants use disjoint scratch files. Limit concurrency
# to one test driver in addition to the configured Cargo worker pool.
with subprocess.Popen([sys.executable,here/'adapter/overlay.py',work],cwd=work) as adapter:
    seeds=mutate(laser,work,replay)
    if adapter.wait(): raise RuntimeError('Rust overlay failed')
if fingerprint()!=identity: raise RuntimeError('compiler changed during check')
exact=os.getenv('EXACT3_PIN')
if not exact: exact=run('git','rev-parse','HEAD',cwd=game,stdout=subprocess.PIPE).stdout.strip()
if provenance()!=source: raise RuntimeError('source changed during check')
source['projection_sha256']=projection_digest
source['trace_sha256']=hashlib.sha256(projection_trace).hexdigest()
source['fixture_sha256']=hashlib.sha256((work/'fixture-clean.lsrk').read_bytes()).hexdigest()
source['replay_sha256']=hashlib.sha256((work/'testlooks.lsrk').read_bytes()).hexdigest()
evidence=dict(source=source,compiler_pin=identity[0],compiler_sha256=identity[1],lean_checker_sha256=identity[2],rustc=run('rustc','--version',cwd=game,stdout=subprocess.PIPE).stdout.strip(),
    exact3_pin=exact,host=platform.platform(),
    library_sha256=hashlib.sha256(lib.encode()).hexdigest(),rungs={
    '3':json.loads((work/'adapter.json').read_text()),
    '1':dict(commands=commands,**lean),
    '2':dict(commands=['laser test graph.lsrk','cargo build --offline --locked -p exact-game-core','rustc oracle/record.rs (see oracle/check.py)','./record','rustc oracle/refusals.rs (see refusals.py)','./refusals','rustc oracle/observer.rs (see observer.py)','./candidate compare and challenge, ./shadow compare and challenge','rustc -O oracle/generated.rs (see generated.py)','./generated','rustc oracle/projection.rs and compare live and cloned readers (oracle/link.py, adapter/skip.py)',' '.join(private.cmd),'laser test testlooks.lsrk',
                'laser build replay.lsrk --target=wasm32 --release --lean -o replay.wasm','node oracle/wasm.mjs','laser test mutant.lsrk (oracle/mutations.py)'],
             fixtures=extra,import_tests=graph_count,tests=count,wasm_tests=count,projection_observations=len(projection_trace.splitlines()),panic_cases=refusal_cases,observer=observer_cases,generated=differential,private_rust_cases=private_cases,private_records=len(records.splitlines()),vectors=len(raw.splitlines()),mutations=seeds)})
(work/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
print('Evidence in',work/'evidence.json',flush=True)
