import os, sys, json, shutil, platform, subprocess, re, collections
from pathlib import Path

build_root = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
here = Path.cwd()
crate = 'conformance'
s = build_root / ('store-'+crate)
mutate = sys.argv[1:2]==['mutate']
if not sys.argv[1:]:
    from pins import verify
    sweep = verify()
if mutate:
    import tempfile
    tmp = tempfile.TemporaryDirectory(dir=build_root)
    s = Path(tmp.name)
s.mkdir(exist_ok=True)
ref = s / 'reference'
laser = os.environ['LASER']
evidence = dict(host=platform.platform(), commands=[])
def run(*args, cwd=s, negative=False):
    cmd = list(map(str, args))
    p = subprocess.run(cmd, cwd=cwd, text=True, capture_output=True)
    evidence['commands'].append(' '.join(cmd).replace(laser,'$LASER').replace(str(build_root),'$CARGO_TARGET_DIR').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(str(here),'$CRATE'))
    if (p.returncode == 0) == negative:
        print(p.stdout, p.stderr)
        raise SystemExit(f"unexpected status {p.returncode}: {cmd}")
    return p.stdout

files=[here/'vendor/api'/f'{name}.lsrk' for name in ['bytes','api','batch','utf8']]
files+=[here/'vendor/memory'/f'{name}.lsrk' for name in ['types','registry','reads','writes']]
files+=sorted(here.glob('*.lsrk'))
code='\n'.join(f.read_text() for f in files)
def audit(source):
    clean=re.sub(r'//[^\n]*','',source)
    names=collections.Counter(re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',clean,re.M))
    assert not [k for k,n in names.items() if n>1], 'duplicate declaration'
    primitives=set('as_u8 as_u32 as_u64 as_i64 clz64 fixed_new as_mut_slice as_slice at eq_at read_u16_le read_u32_le read_u64_le tail take'.split())
    calls=re.sub(r'b"(?:[^"\\]|\\.)*"', '', clean)
    missing=set(re.findall(r'\b(\w+)\(',calls))-names.keys()-primitives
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
if mutate:
    vectors=(here/'oracle/vectors.txt').read_text()
else:
    if not sys.argv[1:]:
        evidence['seeded_refusals'] = sweep
    evidence.update(exact3=os.environ['EXACT3_PIN'],compiler=os.environ['K_PIN'],
                    rustc=run('rustc','--version').strip())
    rust=Path(os.environ['RUST_TREE']).resolve()
    def copy_workspace(dest):
        # Never copy a nested build directory into itself.
        def exclude(path,names):
            skip={'.git','target'}
            for name in names:
                src=Path(path)/name
                if src==build_root:
                    skip.add(name)
                if src.is_symlink():
                    copied=dest/src.relative_to(rust)
                    if copied.is_symlink() and copied.readlink()==src.readlink():
                        skip.add(name)
            return skip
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
    assert answers
    vectors+='\n'.join(answers)+'\n'
    (s/'vectors.txt').write_text(vectors)
    assert vectors==(here/'oracle/vectors.txt').read_text(), 'Rust answers differ from committed vectors'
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
    elif name=='refusal':
        status,a,b,reason,expected=v
        reason=literal(bytes.fromhex(reason[1:]).decode())
        expected=literal(bytes.fromhex(expected).decode())
        body=f'return sc_refusal_test(status: {status}, a: {a}, b: {b}, reason: {reason}, expected: {expected})'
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
exec((here/'oracle/requests.py').read_text())
for seed, data in schedules.items():
    expected=''.join(f'\\x{x:02x}' for x in data)
    tests.append(f'pub fn test_schedule_{seed}() -> bool:\n\tfacets no_gc, fuel\n\treturn sc_replay(seed: {seed}, expected: b"{expected}")\n')
replay=(here/'oracle/replay.lsrk').read_text()
audit(code+'\n'+replay)
def k_tests(path,negative):
    r=json.loads(run(laser,'test',path,'--json',negative=negative))
    assert r['test_report_version']==2 and r['entry_errors']==0
    assert [(e['path'],e['status']) for e in r['entries']]==[(path,'complete')]
    assert r['ok']==(not negative) and not r['fuel_exhausted']
    assert all(t['status'] in ('passed','failed') for t in r['entries'][0]['tests'])
    return r
def test(code, negative=False):
    (s/'tests.lsrk').write_text(code+'\n'+replay+'\n'+'\n'.join((tests[:len(tests)-len(schedules)+1] if negative else tests)))
    r=k_tests('tests.lsrk',negative)
    if negative:
        assert r['failed']>0
    else:
        assert r['passed']==len(tests) and len(r['arms'])==3
    return r
if mutate:
    tests.append((here/'oracle/audit.lsrk').read_text())
    if len(sys.argv)==3:
        # Keep every case which can reach the edited file, including calls
        # through private replay helpers and other implementation modules.
        target=here/sys.argv[2]
        assert target in files and target.parent==here
        declarations=r'(?m)^(?:pub )?fn (\w+)\('
        reachable=set(re.findall(declarations,target.read_text()))
        bodies=re.split(declarations,code+'\n'+replay)
        previous=-1
        while previous!=len(reachable):
            previous=len(reachable)
            for name,body in zip(bodies[1::2],bodies[2::2]):
                if reachable.intersection(re.findall(r'\b(\w+)\(',body)):
                    reachable.add(name)
        tests=[test for test in tests if reachable.intersection(re.findall(r'\b(\w+)\(',test))]
        assert tests, target
    (s/'tests.lsrk').write_text(code+'\n'+replay+'\n'+'\n'.join(tests))
    run(laser,'build','tests.lsrk','--lean','--release','--emit-abi','abi')
    # Include the smaller guard suite in every independent mutation trial.
    # Run every vector in one process. Keep this independent of Cargo.
    names=re.findall(r'^pub fn (test_\w+)\(', '\n'.join(tests), re.M)
    assert len(names)==len(tests) and names
    calls=''.join(f'if (laser_{name}(&ok) || !ok) return 1;\n' for name in names)
    (s/'main.c').write_text('#include "tests.h"\nint main(void) {bool ok;\n'+calls+'return 0;}\n')
    run('clang','-std=c11','-ffp-contract=off','-Iabi','abi/tests.c','main.c','-o','compare')
    run('./compare')
    print(len(names),'committed replay cases passed')
    sys.exit(0)
r=test(code)
evidence['rung2']=dict(arms=r['arms'], passed=r['passed'], mutations=[])
run(laser,'build','tests.lsrk','--release','--lean','--target=wasm32',
    '--wasm-ld-arg','-zstack-size=2097152','-o','tests.wasm')
evidence['wasm_tests']=int(run('node',here/'oracle/wasm.js'))
assert evidence['wasm_tests']==len(tests)
for line in (here/'oracle/mutations.tsv').read_text().splitlines():
    name, a, b = line.split('\t')
    print('Mutating',name,flush=True)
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
(s/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
print(evidence)
