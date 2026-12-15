import json, os, platform, shutil, subprocess, sys
from pathlib import Path

env = os.environ
root = Path.cwd()
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'auth_door'
work.mkdir(exist_ok=True, parents=True)
env.update(TMPDIR=str(work), RUST_TEST_THREADS='2')
laser = env['LASER']
mode = sys.argv[1:]
tree = work / 'tree'
door = tree / 'auth/door'
evidence = dict(compiler=env['K_PIN'], reference=env['EXACT3_PIN'], host=platform.platform(),
                rustc=subprocess.check_output(['rustc','--version'], text=True).strip(), commands=[])

def save():
    if not mode:
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

def run(*args, cwd=work, reject=False):
    args = list(map(str,args))
    label = ' '.join(args).replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(root),'.')
    print(label, flush=True)
    ctx = dict(env)
    if sys.platform=='darwin' and args[0]==laser:
        ctx['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    p = subprocess.run(args,cwd=cwd,env=ctx,text=True,capture_output=True)
    log = p.stdout+p.stderr
    (work/'latest.log').write_text(log)
    evidence['commands'].append(dict(command=label,exit=p.returncode))
    if (p.returncode!=0) != reject:
        evidence['failure']=log[-2000:].replace(str(work),'$WORK')
        save()
        sys.exit(log[-2500:] or 'mutation survived')
    return p.stdout

def overlay():
    src=Path(env['RUST_TREE']).resolve()
    assert evidence['rustc'].split()[1] in (src/'rust-toolchain.toml').read_text()
    for rel, special in [('.', 'auth'), ('auth','door')]:
        dst=tree/rel
        dst.mkdir(parents=True,exist_ok=True)
        for p in (src/rel).iterdir():
            if p.name in {special,'.git','target'}: continue
            link=dst/p.name
            if link.is_symlink(): link.unlink()
            link.symlink_to(p)
    if door.exists(): shutil.rmtree(door)
    shutil.copytree(src/'auth/door',door)
    (door/'examples').mkdir(exist_ok=True)
    shutil.copy('oracle/vectors.rs',door/'examples/door_vectors.rs')

def replay(vectors):
    tests=[]
    for i,line in enumerate(vectors.splitlines()):
        kind,tag,name=line.split('\t')
        assert kind=='state'
        tests.append(f'''pub fn test_ad_{i}() -> bool:
	var dst: FixedArray[u8, 11]=fixed_new()
	let n=ad_state_name(state: {tag}, edit dst: dst.as_mut_slice())
	return n=={len(name)} and dst.as_slice().eq_at(0, b"{name}")
''')
    tests.append('''pub fn test_ad_capacity() -> bool:
	var dst: FixedArray[u8, 10]=fixed_new()
	dst[0]=42
	if ad_state_name(state: 4, edit dst: dst.as_mut_slice())!=0: return false
	if ad_state_name(state: 3, edit dst: dst.as_mut_slice())!=0: return false
	return dst[0]==42 and ad_state_name(state: 0, edit dst: dst.as_mut_slice())==10
''')
    return '\n'.join(tests)

source=Path('account.lsrk').read_text()
(work/'door.lsrk').write_text(source)
abi=work/'abi'
if abi.exists(): shutil.rmtree(abi)
b=json.loads(run(laser,'build','door.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libdoor.a','--json'))
assert b['verification_mode']=='lean4' and b['ok']
evidence['rung1']=dict(approved=b['lean_approved'],residual=b['lean_total']-b['lean_approved'])
if mode==['build']: sys.exit()
overlay()
if mode==['bench']:
    env['AD_ABI']=str(abi)
    shutil.copy('oracle/bench.rs',door/'examples/door_bench.rs')
    run('cargo','rustc','--offline','--locked','--config','profile.dev.package.exact-auth-door.opt-level=3','-p','exact-auth-door','--example','door_bench','--','-O','-L',abi,'-lstatic=door',cwd=tree)
    exe=work.parent/'debug/examples/door_bench'
    run('time','-l' if sys.platform=='darwin' else '-v',exe)
    print((work/'latest.log').read_text())
    sys.exit()
vectors=run('cargo','run','--offline','--locked','-p','exact-auth-door','--example','door_vectors',cwd=tree)
gold=Path('oracle/vectors.tsv')
if mode==['record']: gold.write_text(vectors)
assert vectors==gold.read_text()
suite=source+replay(vectors)
(work/'replay.lsrk').write_text(suite)
t=json.loads(run(laser,'test','replay.lsrk','--json'))
assert t['ok'] and len(t['arms'])==3 and t['passed']>0
(work/'fault.lsrk').write_text(suite.replace('state==1','state==0',1))
m=json.loads(run(laser,'test','fault.lsrk','--json',reject=True))
assert m['failed'] and len(m['arms'])==3
evidence['rung2']=dict(tests=t['passed'],arms=t['arms'],vectors=len(vectors.splitlines()),refused=1)
save()
