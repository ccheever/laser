import os, sys, json, shutil, platform, subprocess, re, collections
from pathlib import Path

target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
here = Path.cwd()
crate = here.name
s = target / ('store-'+crate)
s.mkdir(exist_ok=True)
ref = s / 'reference'
laser = os.environ['LASER']
evidence = dict(exact3=os.environ.get('EXACT3_PIN','fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'), compiler=os.environ.get('K_PIN','dc92ac9bdf9c69cb80b57c2959c232341494323a'),
                host=platform.platform(), commands=[])
def run(*args, cwd=s, negative=False):
    cmd = list(map(str, args))
    p = subprocess.run(cmd, cwd=cwd, text=True, capture_output=True)
    evidence['commands'].append(' '.join(cmd).replace(laser,'$LASER').replace(str(target),'$CARGO_TARGET_DIR').replace(str(here),'$CRATE'))
    if (p.returncode == 0) == negative:
        print(p.stdout, p.stderr)
        raise SystemExit(f"unexpected status {p.returncode}: {cmd}")
    return p.stdout

files=[here/'vendor/api'/f'{name}.lsrk' for name in ['bytes','api','batch','utf8']]
files+=[here/'vendor/memory'/f'{name}.lsrk' for name in ['registry','reads','writes']]
files+=sorted(here.glob('*.lsrk'))
code='\n'.join(f.read_text() for f in files)
def audit(source):
    clean=re.sub(r'//[^\n]*','',source)
    names=collections.Counter(re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',clean,re.M))
    assert not [k for k,n in names.items() if n>1], 'duplicate declaration'
    primitives=set('as_u8 as_u32 as_u64 as_i64 clz64 fixed_new as_mut_slice as_slice at eq_at read_u16_le read_u32_le read_u64_le tail take'.split())
    missing=set(re.findall(r'\b(\w+)\(',clean))-names.keys()-primitives
    assert not missing, missing
    assert not re.search(r'\beq_at\([^,]*,(?![ \t]*b")|Slice\[i64\]|\bf32\b|\bArena\b', clean)
audit(code)
(s/'store.lsrk').write_text(code)
if sys.argv[1:] in (['bench'],['build']):
    run(laser,'build','store.lsrk','--release','--lean','--target=native64','--emit-abi','abi')
    if sys.argv[1:]==['build']:
        if crate=='conformance':
            run(laser,'build','store.lsrk','--release','--lean','--target=wasm32','-o','store.wasm')
        sys.exit(0)
rust=Path(os.environ['RUST_TREE']).resolve()
def copy_workspace(dest):
    # Never copy a nested build directory into itself.
    def exclude(path,names):
        return {n for n in names if n in ('.git','target') or (Path(path)/n).resolve()==target}
    shutil.copytree(rust,dest,symlinks=True,ignore=exclude,dirs_exist_ok=True)
if sys.argv[1:]==['bench']:
    exec((here/'oracle/integrate.py').read_text())
copy_workspace(ref)
pkg = ref/'store'/crate
example = pkg/'examples'/'vectors'
example.mkdir(parents=True,exist_ok=True)
shutil.copy(here/'oracle/main.rs', example/'main.rs')
vectors = run('cargo','run','--offline','--locked','--release','-p','exact-store-'+crate,'--example','vectors',cwd=ref)
exec((here/'oracle/fixture.py').read_text())
answers=fixture(pkg)
assert len(answers)==14
vectors+='\n'.join(answers)+'\n'
(here/'oracle/vectors.txt').write_text(vectors)
import struct
schedules={}
import re
def literal(v):
    return 'b"'+''.join(f'\\x{x:02x}' for x in v.encode())+'"'
tests=['pub fn test_progress() -> bool:\n\tfacets no_gc, fuel\n\treturn sc_progress_test()\n']
for i, line in enumerate(vectors.splitlines()):
    name,*v = line.split()
    if name=='pick':
        seed,width,answer=v
        body=f'var stream=ScStream(state: {seed})\n\treturn sc_pick(edit stream:, width: {width})=={answer}'
    elif name=='schedule':
        seed,step,n,h=map(int,v)
        schedules.setdefault(seed,bytearray()).extend(struct.pack('<IIQ',step,n,h))
        continue
    elif name=='model':
        old,new,a,b=v
        body=f'return sc_model_test(old: {old}, new: {new}, a: {a}, b: {b})'
    elif name=='defect':
        message=line.split(' ',2)[2]
        seed,step,op,detail=re.fullmatch(r'seed (\d+) step (\d+) \((.+?)\): (.*)', message).groups()
        body=f'return sc_error_test(seed: {seed}, step: {step}, operation: {literal(op)}, detail: {literal(detail)}, expected: {literal(message)})'
    else:
        raise ValueError(line)
    tests.append(f'pub fn test_{name}_{i}() -> bool:\n\tfacets no_gc, fuel\n\t{body}\n')
for seed, data in schedules.items():
    expected=''.join(f'\\x{x:02x}' for x in data)
    tests.append(f'pub fn test_schedule_{seed}() -> bool:\n\tfacets no_gc, fuel\n\treturn sc_replay(seed: {seed}, expected: b"{expected}")\n')
replay=(here/'oracle/replay.lsrk').read_text()
audit(code+'\n'+replay)
def test(code, negative=False):
    (s/'tests.lsrk').write_text(code+'\n'+replay+'\n'+'\n'.join((tests[:len(tests)-len(schedules)+1] if negative else tests)))
    r=json.loads(run(laser,'test','tests.lsrk','--json',negative=negative))
    if negative:
        assert r['failed']>0
    else:
        assert r['passed']==len(tests) and len(r['arms'])==3
    return r
r=test(code)
evidence['rung2']=dict(arms=r['arms'], passed=r['passed'], mutations=[])
run(laser,'build','tests.lsrk','--release','--lean','--target=wasm32',
    '--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=2097152','-o','tests.wasm')
evidence['wasm_tests']=int(run('node',here/'oracle/wasm.js'))
assert evidence['wasm_tests']==len(tests)
for line in (here/'oracle/mutations.tsv').read_text().splitlines():
    name, a, b = line.split('\t')
    assert code.count(a)==1, a
    test(code.replace(a,b), True)
    evidence['rung2']['mutations'].append(name)
targets=['native64']
if crate=='conformance': targets.append('wasm32')
evidence['rung1']={}
for target in targets:
    r=json.loads(run(laser,'verify','store.lsrk','--lean','--target='+target,'--json'))
    assert r['ok']
    evidence['rung1'][target]=dict(approved=r['lean_approved_sites'], residual=r['lean_total_sites']-r['lean_approved_sites'])
    flags=['--emit-abi','abi'] if target=='native64' else ['-o','store.wasm']
    run(laser,'build','store.lsrk','--release','--lean','--target='+target,*flags)
exec((here/'oracle/integrate.py').read_text())
(here/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
print(evidence)
