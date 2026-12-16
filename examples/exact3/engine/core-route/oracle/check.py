import json,os,platform,sys,subprocess,re,shutil
from pathlib import Path
import replay
import hashlib
import shlex
laser=str(Path(shutil.which(os.environ['LASER'])).resolve())
here=Path.cwd()
rel=Path(*here.parts[-2:])
pkg='exact-'+'-'.join(rel.parts[-1:] if rel.parts[0]=='engine' else rel.parts)
target_dir=Path(os.environ['CARGO_TARGET_DIR']).resolve()
d=target_dir/'exact3-k'/pkg
if 'mutate' in sys.argv: d=here/'.mutation'
d.mkdir(parents=True,exist_ok=True)
os.environ['TMPDIR']=str(d)
os.environ['CARGO_TARGET_DIR']=str(target_dir)
os.environ['CARGO_NET_OFFLINE']='true'
rust=Path(os.getenv('RUST_TREE','.')).resolve()
if 'mutate' not in sys.argv:
    print('Check outputs',d,flush=True)
def portable(s):
    for name,value in [('LASER',laser),('LASER_BIN',Path(shutil.which(laser)).resolve().parent),('CRATE',here),('K_OUT',d),('CARGO_TARGET_DIR',target_dir),('RUST_TREE',rust)]:
        s=s.replace(str(value),'$'+name)
    return s
commands=[]
def run(*args,cwd=None,expect=True):
    cmd=list(map(str,args))
    if cmd[1:2]==['build'] and '--target=wasm32' in cmd:
        cmd.extend(['--wasm-ld-arg','-zstack-size=1048576'])
    commands.append(portable('cd '+str(cwd or here)+' && '+shlex.join(cmd)))
    print('+',*cmd[:5],flush=True)
    p=subprocess.run(cmd,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (d/'latest.log').write_text(p.stdout)
    if expect and p.returncode:
        print(p.stdout[-3500:])
        sys.exit(p.returncode)
    if expect is False:
        assert p.returncode and 'FAIL test_' in p.stdout,p.stdout[-900:]
    return p.stdout
# Check the flattened source, including generated replay functions.
def audit(program):
    clean=re.sub(r'b"(?:\\.|[^"\\])*"|//[^\n]*',lambda m:'LITERAL' if m[0].startswith('b') else '',program)
    names=re.findall(r'^(?:pub )?(?:fn|record|sum|owner|const) (\w+)',clean,re.M)
    assert len(names)==len(set(names)), 'duplicate K declaration'
    builtins=set("""and or if not return as_i32 as_i64 as_mut_slice as_slice as_u32 as_u64 as_u8
        at clz32 clz64 eq_at f32_from_bits f32_to_bits f32_to_f64 f64_from_bits f64_to_bits
        f64_to_f32 f64_to_i32_sat fixed_new i64_to_f64 read_u32_le read_u64_le tail tail_mut
        take take_mut""".split())
    unknown=set(re.findall(r'\b(\w+)\s*\(',clean))-set(names)-builtins
    assert not unknown, unknown
    for line in clean.splitlines():
        assert not re.search(r'\beq_at\s*\((?![^,]+,\s*LITERAL\s*\))|Slice\s*\[\s*i64|arena_new\((?!0\))',line),line
    for fn in re.split(r'^(?:pub )?fn ',clean,flags=re.M):
        frame=sum(int(bits)*int(count)//8 for bits,count in re.findall(r'FixedArray\[[uif](\d+),\s*(\d+)\]',fn))
        assert frame<49152,fn[:80]
def join():
    parts=[]
    for stem in Path('order').read_text().split():
        code=Path(stem+'.lsrk').read_text()
        if stem.startswith('vendor/'):
            # Keep the imported files byte-for-byte; drop only imports and ABI marks.
            code=re.sub('^(from .*|@export_abi)$','',code,flags=re.M)
            # Base indents with tabs and location with spaces. One file needs one style.
            code=re.sub(r'^\t+',lambda m:'  '*len(m[0]),code,flags=re.M)
        parts.append(code)
    return '\n'.join(parts)
code=join()
src=d/'port.lsrk'
audit(code)
src.write_text(code)
if 'mutate' in sys.argv:
    # Run only against the committed reference. kmutate gives each K
    # variant its own directory. Build with Lean and call every test ABI.
    vectors=Path('oracle/vectors.txt').read_text()
    suite=code+'\n'+'\n'.join(replay.replay(vectors.splitlines()))
    audit(suite)
    test=d/'suite.lsrk'
    test.write_text(suite)
    build=run(laser,'build',test,'--dev','--lean','--emit-abi',d)
    obj=Path(re.search(r'^  obj: (.+)$',build,re.M)[1])
    names=re.findall(r'^uint32_t (laser_test_\w+)\(bool \*out_ret\);',(d/'suite.h').read_text(),re.M)
    assert names and len(names)==suite.count('pub fn test_')
    main=['#include "suite.h"', '#include <stdio.h>', 'int main(void) { bool yes;']
    for name in names:
        main.append(f'yes=false; if ({name}(&yes) || !yes) {{ puts("FAIL {name}"); return 1; }}')
    main.append('return 0; }')
    (d/'main.c').write_text('\n'.join(main))
    run('clang','-O0',d/'main.c',obj,'-o',d/'replay')
    try:
        p=subprocess.run([d/'replay'],timeout=4)
    except subprocess.TimeoutExpired:
        sys.exit('K replay did not terminate')
    sys.exit(p.returncode)
# A recorded mutation sweep holds while its hashes match (sweep rule 3).
import provenance
sweeps=provenance.verify()
if 'provenance' in sys.argv:
    print(sweeps)
    sys.exit(0 if sweeps['current'] else 1)
wasm=bool(shutil.which('wasm-ld'))
if not wasm: print('wasm-ld unavailable. wasm32 Lean verification only. Wasm execution not run.')
if 'build' in sys.argv:
    for target in ('native64','wasm32'):
        if target=='wasm32' and not wasm:
            run(laser,'verify',src,'--lean','--target='+target)
            continue
        run(laser,'build',src,'--lean','--release','--target='+target,*(['--emit-abi',d] if target=='native64' else ['-o',d/'port.wasm']))
    sys.exit()
if 'dev' in sys.argv:
    print(run(laser,'verify',src,'--lean',expect=None)[:900])
    sys.exit()
if not os.getenv('RUST_TREE') or not (rust/rel/'Cargo.toml').is_file(): sys.exit('Set RUST_TREE to the Exact3 checkout')
os.environ['RUST_TREE']=str(rust)
pin=os.getenv('K_PIN') or os.environ['LASER_PIN']
compiler_root=Path(laser).parent
if any((p/'.git').exists() for p in compiler_root.parents):
    assert run('git','--no-optional-locks','rev-parse','HEAD',cwd=compiler_root).strip()==pin
assert re.fullmatch('[a-f0-9]{40}',pin)
rustc=run('rustc','--version',cwd=rust).strip()
if (rust/'.git').exists():
    reference=run('git','--no-optional-locks','rev-parse','HEAD',cwd=rust).strip()
else:
    reference=os.environ['EXACT3_PIN']
def stock():
    log=run('cargo','build','--release','--offline','--locked','--message-format=json','-p',pkg,cwd=rust)
    names={}; paths=set()
    for l in log.splitlines():
        if not l.startswith('{'): continue
        item=json.loads(l)
        for f in item.get('filenames',[]):
            if f.endswith((".dylib",".so")): paths.add(str(Path(f).parent))
            if f.endswith('.rlib'): names[item['target']['name']]=f; paths.add(str(Path(f).parent))
    return ['-Cpanic=abort']+['-Ldependency='+p for p in sorted(paths)]+[x for n,f in names.items() if n.startswith('exact_') for x in ['--extern',n+'='+f]]
import integrate
if "capture" in sys.argv:
    print(integrate.harvest(d,rust,rel,pkg,run))
    sys.exit()
def integration():
    return integrate.integrate(d,rust,rel,pkg,'exact-core-eval',run)
if 'overlay' in sys.argv:
    run(laser,'build',src,'--target=native64','--lean','--release','--emit-abi',d)
    integrate.link(d,run)
if 'overlay' in sys.argv or 'retry' in sys.argv:
    sys.exit(int(not all(r.get('passed') and not r['failed'] and not r['errors'] for r in integration().values())))
deps=stock()
import surface
def check_surface():
    start=len(commands)
    count=surface.compare(d,rust,deps,run)
    assert count>0
    extra=dict(entity_cases=count,commands=commands[start:],source_sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    (d/'surface.json').write_text(json.dumps(extra,indent=2)+'\n')
    print('entity cases:',count)
if 'surface' in sys.argv:
    run(laser,'build',src,'--target=native64','--lean','--release','--emit-abi',d)
    integrate.link(d,run)
    check_surface()
    sys.exit()
def compile_rs(name,extra=[]):
    run('rustc','--edition=2021','-O',here/f'oracle/{name}.rs',*deps,*extra,'-o',d/name,cwd=rust)
import integrate
import grammar
import entries
if 'entries' in sys.argv:
    run(laser,'build',src,'--target=native64','--lean','--release','--emit-abi',d)
    integrate.link(d,run)
    print(json.dumps({k:v for k,v in entries.controls(d,rust,deps,run).items() if k!='rows'},indent=2))
    sys.exit()
if 'generated' in sys.argv:
    run(laser,'build',src,'--target=native64','--lean','--release','--emit-abi',d)
    integrate.link(d,run)
    grammar.compare(d,rust,deps,run)
    sys.exit()
def bench():
    integrate.link(d,run)
    run('rustc','--edition=2021','-O','--crate-type=rlib',d/'port.rs','-Lnative='+str(d),'-lstatic=port','--out-dir',d,cwd=rust)
    compile_rs('bench',['--extern','port='+str(d/'libport.rlib')])
    log=run(d/'bench')
    print(log)
    (d/'bench.csv').write_text(log)
if 'bench' in sys.argv:
    run(laser,'build',src,'--target=native64','--lean','--release','--emit-abi',d)
    bench()
    sys.exit()
compile_rs('main')
vectors=run(d/'main')
(d/'vectors.txt').write_text(vectors)
if "harvest" in sys.argv: sys.exit()
assert vectors==Path('oracle/vectors.txt').read_text(), 'Rust vectors changed, compare scratch vectors.txt'
tests='\n'.join(replay.replay(vectors.splitlines()))
test=d/'suite.lsrk'
suite=code+'\n'+tests
test.write_text(suite)
audit(suite)
# The vendored location and route modules also contribute tests.
test_count=suite.count('pub fn test_')
log=run(laser,'test',test,'--native-timeout-ms','3600000')
assert f'{test_count}/{test_count} passed' in log,log[-400:]
print(log[-400:])
if 'trial' in sys.argv: sys.exit()
lean={}
for target in ['native64','wasm32']:
    v=json.loads(run(laser,'verify',src,'--target='+target,'--lean','--json'))
    assert v['ok'] and v['lean_certify_ok']
    lean[target]=dict(approved=v['lean_approved_sites'],residual=v['lean_total_sites']-v['lean_approved_sites'])
    if target=='wasm32' and not wasm: continue
    run(laser,'build',src,'--target='+target,'--lean','--release',*(['--emit-abi',d] if target=='native64' else ['-o',d/'port.wasm']))
seeds=Path('seeds').read_text().splitlines()
killed=[]
for seed in seeds:
    before,after=seed.split('@')
    assert code.count(before)==1, before
    mutant=d/'seed.lsrk'
    mutant.write_text(code.replace(before,after,1)+'\n'+tests)
    result=run(laser,'test',mutant,'--native-timeout-ms','3600000',expect=False)
    killed.append(dict(seed=before,failures=result.count('FAIL test_')))
    print(result[-230:])
evidence=dict(reference=reference,compiler=pin,rustc=rustc,compiler_sha256=hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest(),host=platform.platform(),rung1=lean,rung2=dict(vectors=len(vectors.splitlines()),tests=test_count,seeds=len(seeds),killed=killed),commands=commands)
evidence['mutation_sweeps']=sweeps
assert sweeps['current'],('mutation sweep record is stale or incomplete',sweeps)
integrate.link(d,run)
evidence['generated']=grammar.compare(d,rust,deps,run)
evidence['entry_controls']=entries.controls(d,rust,deps,run)
if wasm:
    run(laser,'build',test,'--release','--lean','--target=wasm32','-o',d/'suite.wasm')
    evidence['wasm']=int(run('node','oracle/wasm.js',d/'suite.wasm'))
    assert evidence['wasm']==test_count
else: evidence['wasm']='not run (missing wasm-ld)'
capture=integrate.harvest(d,rust,rel,pkg,run)
run('rustc','--edition=2021','-O','--crate-type=rlib',d/'port.rs','-Lnative='+str(d),'-lstatic=port','--out-dir',d,cwd=rust)
run('rustc','--edition=2021','-O',here/'oracle/full.rs','--extern','port='+str(d/'libport.rlib'),'-Lnative='+str(d),'-o',d/'full',cwd=rust)
capture['native']=int(run(d/'full',d/'harvested.txt'))
capture['wasm']=None
if wasm: capture['wasm']=int(run('node','oracle/full.js',d/'port.wasm',d/'harvested.txt'))
forced=d/'forced'
forced.mkdir(exist_ok=True)
run(laser,'build',src,'--release','--lean','--force-all-checks','--emit-abi',forced)
run('clang','-std=c11','-O1','-ffp-contract=off','-fsanitize=address,undefined','-fno-sanitize-recover=all','-I'+str(forced),'oracle/forced.c',forced/'port.c','-o',forced/'full')
capture['forced']=int(run(forced/'full',d/'harvested.txt'))
assert capture['native']==capture['forced']==capture['calls']>0
if wasm: assert capture['wasm']==capture['calls']
evidence['capture']=capture
evidence['rung3']=integration()
assert capture['cases']==evidence['rung3'][pkg]['passed']>0
check_surface()
(d/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
assert all(r.get('passed') and not r['failed'] and not r['errors'] for r in evidence['rung3'].values())
