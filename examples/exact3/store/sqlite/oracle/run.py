import os, sys, json, shutil, platform, subprocess, pathlib
from pathlib import Path

root = Path(os.environ["LANE_ROOT"])
here = Path.cwd()
crate = here.name
s = root / 'scratch' / crate
s.mkdir(exist_ok=True)
ref = s / 'reference'
laser = os.environ['LASER']
evidence = dict(exact3=os.environ['EXACT3_PIN'], compiler=os.environ['K_PIN'],
                host=platform.platform(), commands=[])
def run(*args, cwd=s, negative=False):
    cmd = list(map(str, args))
    p = subprocess.run(cmd, cwd=cwd, text=True, capture_output=True)
    evidence['commands'].append(' '.join(cmd).replace(str(root),'$LANE_ROOT').replace(laser,'$LASER'))
    if (p.returncode == 0) == negative:
        print(p.stdout, p.stderr)
        raise SystemExit(f"unexpected status {p.returncode}: {cmd}")
    return p.stdout

if sys.argv[1:]==['bench']:
    paths=[here/'vendor/api'/f'{name}.lsrk' for name in ['bytes','api','batch','utf8']]
    paths+=sorted(here.glob('*.lsrk'))
    (s/'store.lsrk').write_text('\n'.join(f.read_text() for f in paths))
    run(laser,'build','store.lsrk','--release','--lean','--target=native64','--emit-abi','abi')
    exec((here/'oracle/integrate.py').read_text())
if not ref.exists():
    shutil.copytree(root/'rust',ref,symlinks=True)
pkg = ref/'store'/crate
example = pkg/'examples'/'vectors'
example.mkdir(parents=True,exist_ok=True)
for file in (here/'oracle').glob('*.rs'):
    shutil.copy(file,example/file.name)
(example/'native').mkdir(exist_ok=True)
shutil.copy(pkg/'src/native/kind.rs',example/'native/kind.rs')
(example/'native.rs').write_text((pkg/'src/native.rs').read_text()+'\n'+(here/'oracle/policy.rs').read_text())
vectors = run('cargo','run','--offline','--locked','--release','-p','exact-store-'+crate,'--example','vectors',cwd=ref)
(here/'oracle/vectors.txt').write_text(vectors)
tests=[f'pub fn test_{name}() -> bool:\n\tfacets no_gc, fuel\n\treturn sq_{name}()\n' for name in ['misuse','denied']]
for i, line in enumerate(vectors.splitlines()):
    name,*v = line.split()
    if name=='policy':
        body='return '+' '.join(v)
    elif name=='marker':
        path,unit,staged,data,answer=v
        outer,_,inner=path.partition('/')
        b=''.join(f'\\x{x:02x}' for x in bytes.fromhex(data))
        body=f'return sq_replay(name: b"{outer}", inner: b"{inner}", bytes: b"{b}", slot: {unit}, staged: {staged})=={answer}'
    elif name=='pick':
        seed,width,answer=v
        body=f'var stream=ScStream(state: {seed})\n\treturn sc_pick(edit stream:, width: {width})=={answer}'
    elif name=='cell':
        k,n,limit,answer=v
        body=f'return sq_cell(key: {k}, value: {n}, local: {limit})=={answer}'
    else:
        raise ValueError(line)
    tests.append(f'pub fn test_{name}_{i}() -> bool:\n\tfacets no_gc, fuel\n\t{body}\n')
files=[here/'vendor/api'/f'{name}.lsrk' for name in ['bytes','api','batch','utf8']]
files+=sorted(here.glob('*.lsrk'))
code='\n'.join(f.read_text() for f in files)
replay=(here/'oracle/replay.lsrk').read_text()
(s/'store.lsrk').write_text(code)
def test(code, negative=False):
    (s/'tests.lsrk').write_text(code+'\n'+replay+'\n'+'\n'.join(tests))
    r=json.loads(run(laser,'test','tests.lsrk','--json',negative=negative))
    if negative:
        assert r['failed']>0
    else:
        assert r['passed']==len(tests) and len(r['arms'])==3
    return r
r=test(code)
evidence['rung2']=dict(arms=r['arms'], passed=r['passed'], mutations=[])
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
