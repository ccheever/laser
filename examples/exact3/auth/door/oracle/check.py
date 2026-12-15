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
    label = ' '.join(args).replace(str(work.parent/'debug/examples'),'$CARGO_TARGET_DIR/debug/examples').replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(root),'.')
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
            if link.is_symlink() or p.name=='Cargo.lock' and link.exists(): link.unlink()
            link.symlink_to(p)
    if door.exists(): shutil.rmtree(door)
    shutil.copytree(src/'auth/door',door)
    (door/'examples').mkdir(exist_ok=True)
    from decisions import original
    original(door)
    (door/'examples/workflow').mkdir()
    shutil.copy('oracle/workflow.rs',door/'examples/workflow/mod.rs')
    (door/'examples/store').mkdir()
    shutil.copy('oracle/store.rs',door/'examples/store/mod.rs')
    shutil.copy('oracle/vectors.rs',door/'examples/door_vectors.rs')

def lit(h):
    return 'b"'+''.join('\\x'+h[i:i+2] for i in range(0,len(h),2))+'"'

def replay(vectors):
    tests=[]
    slots=''
    for i,line in enumerate(vectors.splitlines()):
        kind,*args=line.split('\t')
        if kind in ('error','classified','scrub','spent'):
            from decisions import decision
            tests.append(decision(i,kind,args,lit))
            continue
        if kind in ('view','dispatch'):
            from views import view
            tests.append(view(i,kind,args))
            continue
        if kind=='slot':
            from store import reservation
            slots+=reservation(args)
            continue
        if kind=='fence':
            from store import fence
            tests.append(fence(i,args))
            continue
        if kind=='header':
            from headers import header
            tests.append(header(i,args,lit))
            continue
        if kind=='record':
            names,outcome,state,a,b,ok,retryable,n,expected=args
            tests.append(f'''pub fn test_ad_{i}() -> bool:
	var dst: FixedArray[u8, {abs(int(n))}]=fixed_new()
	let n=ad_record(names: {lit(names)}, outcome: {outcome}, state: {state}, a: {lit(a)}, b: {lit(b)}, ok: {ok}, retryable: {retryable}, edit dst: dst.as_mut_slice())
	return n=={n} and dst.as_slice().eq_at(0, {lit(expected)})
''')
            continue
        tag,name=args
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
    tests.append('pub fn test_ad_slots() -> bool:\n\tvar slot: FixedArray[u64, 5]=fixed_new()\n'+slots+'\treturn true\n')
    return '\n'.join(tests)

from join import join
source=join()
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
def integrate():
    import re
    from adapter.install import install
    install(door,abi)
    results={}
    for pkg in ('exact-auth-door','exact-apple-account-origin'):
        trace=work/(pkg+'-calls')
        if trace.exists(): shutil.rmtree(trace)
        trace.mkdir()
        env['AD_TRACE']=str(trace)
        log=run('cargo','test','--offline','--locked','--no-fail-fast','-p',pkg,cwd=tree)
        (work/(pkg+'.log')).write_text(log)
        counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
        assert counts and all(int(c[1])==0 for c in counts)
        calls=sorted(p.name.split('--') for p in trace.iterdir())
        assert calls
        (work/(pkg+'.tsv')).write_text(''.join(t+'\t'+f+'\n' for t,f in calls))
        results[pkg]=dict(passed=sum(int(c[0]) for c in counts),ignored=sum(int(c[2]) for c in counts),functions=sorted({f for _,f in calls}),threads=len({t for t,_ in calls}))
        print(results[pkg])
        evidence['integration']=results
        save()
    del env['AD_TRACE']
    linked=run('cargo','run','--offline','--locked','-p','exact-auth-door','--example','door_vectors',cwd=tree)
    assert linked==Path('oracle/vectors.tsv').read_text(), 'mixed results differ from stock'
    evidence['linked_vectors']=len(linked.splitlines())
    save()
def generated():
    env.update(AD_ABI=str(abi),AD_SOURCE=str(root/'oracle/adapter'))
    shutil.copy('oracle/generate.rs',door/'examples/door_generate.rs')
    run('cargo','rustc','--offline','--locked','-p','exact-auth-door','--example','door_generate','--','-O','-L',abi,'-lstatic=door',cwd=tree)
    counts=json.loads(run(work.parent/'debug/examples/door_generate'))
    assert min(counts)>=1000000
    evidence['generated']=dict(zip(['fill','account_value','outcome_value'],counts))
    save()
if mode==['generate']:
    generated()
    sys.exit()
if mode==['integrate']:
    integrate()
    sys.exit()
vectors=run('cargo','run','--offline','--locked','-p','exact-auth-door','--example','door_vectors',cwd=tree)
gold=Path('oracle/vectors.tsv')
if mode==['record']: gold.write_text(vectors)
assert vectors==gold.read_text()
suite=source+Path('oracle/private.lsrk').read_text()+replay(vectors)
(work/'replay.lsrk').write_text(suite)
t=json.loads(run(laser,'test','replay.lsrk','--json'))
assert t['ok'] and len(t['arms'])==3 and t['passed']>0
(work/'fault.lsrk').write_text(suite.replace('state==1','state==0',1))
m=json.loads(run(laser,'test','fault.lsrk','--json',reject=True))
assert m['failed'] and len(m['arms'])==3
evidence['rung2']=dict(tests=t['passed'],arms=t['arms'],vectors=len(vectors.splitlines()),refused=1)
save()
run(laser,'build','replay.lsrk','--target=wasm32','--lean','--release','-o','replay.wasm')
evidence['wasm']=int(run('node',root/'oracle/wasm.cjs','replay.wasm'))
assert evidence['wasm']==t['passed']
save()
if not mode:
    generated()
    integrate()
