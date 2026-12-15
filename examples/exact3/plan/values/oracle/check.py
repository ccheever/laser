import hashlib, json, os, platform, shlex, subprocess, sys
from pathlib import Path

env = os.environ
src = Path(__file__).resolve().parents[1]
root = Path(env['LANE_ROOT'])
pins = Path(env['KPORT'])
work = root/'scratch'/'values'
work.mkdir(exist_ok=True)
laser = env['LASER']
os.chdir(work)
receipt = dict(compiler_pin=(pins/'compiler-pin').read_text().strip(),
               exact3_pin=(pins/'exact3-pin').read_text().strip(),
               host=platform.platform(), rungs={'1':[], '2':[], '3':[]}, ok=False)

def run(rung, *args, cwd=work, expect_fail=None):
    args = list(map(str, args))
    name = shlex.join(args).replace(str(root), '$LANE_ROOT')
    print(name,flush=True)
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    track = dict(command=name, exit=p.returncode, cwd=str(cwd.relative_to(root)))
    receipt['rungs'][str(rung)].append(track)
    if expect_fail and p.returncode and 'FAIL test_plan_'+expect_fail in p.stdout:
        track['rejected']=expect_fail
        return
    if p.returncode or expect_fail:
        track['failure']=p.stdout[-2000:]
        print(p.stdout[-3000:])
        raise RuntimeError(name)
    if '--json' in args:
        data=json.loads(p.stdout)
        assert data['ok']
        if 'passed' in data:
            assert data['passed'] and not data['failed'] and set(data['arms'])=={'native-o3','native-asan-ubsan','pilot'}
            track.update(passed=data['passed'], arms=data['arms'])
        else:
            assert data['verification_mode']=='lean4' and data['lean_certify_ok']
            track.update(approved=data['lean_approved_sites'], sites=data['lean_total_sites'],residual=len(data['lean_residuals']))
        print(track,flush=True)
    return p.stdout

def rust(name, *extra):
    release = Path(env['CARGO_TARGET_DIR'])/'release'
    paths = sorted({str(p.parent) for p in release.rglob('*.rlib')})
    run(2,env['PLAN_RUSTC'],'--edition=2021','-Copt-level=3','-Cpanic=abort','-Clto=fat',src/'oracle'/(name+'.rs'),
        '--extern','exact_plan='+str(release/'libexact_plan.rlib'),*['-Ldependency='+p for p in paths],*extra,'-o',name)
    return run(2,'./'+name)

def join(*parts):
    return '\n'.join((src/(part+'.lsrk')).read_text() for part in parts)

def build(name,body):
    path=Path(name+'.lsrk')
    path.write_text(body)
    run(1,laser,'verify',path,'--target=native64','--lean','--json')
    run(1,laser,'build',path,'--target=native64','--release','--lean','--emit-abi',name+'abi','--static-lib','lib'+name+'.a')

def replay(name,body,vectors):
    blob=Path(name+'.bin').read_bytes()
    receipt.setdefault('vectors',{})[name]=dict(count=vectors,sha256=hashlib.sha256(blob).hexdigest())
    data=''.join(f'\\x{x:02x}' for x in blob)
    test=body+join('oracle/'+name)+f'\npub fn test_plan_{name}() -> bool:\n\tfacets no_gc, fuel\n\treturn plan_values_{name}s(b"{data}")\n'
    path=Path(name+'_test.lsrk')
    path.write_text(test)
    run(2,laser,'test',path,'--target=native64','--json')
    return test

def mutate(name,body,edits):
    for key,old,new in edits:
        assert body.count(old)==1,old
        path=Path('fault_'+key+'.lsrk')
        path.write_text(body.replace(old,new))
        run(2,laser,'test',path,'--target=native64',expect_fail=name)

def integrate(name):
    import re
    from adapter.prepare import prepare
    dest=work/'integrated'
    prepare(root/'rust',dest)
    run(3,env['PLAN_RUSTC'],'--edition=2024','-O','--crate-name','plan_values_k','--crate-type','rlib',
        name+'abi/'+name+'.rs','-Lnative='+str(work),'-lstatic='+name,'--out-dir',work)
    env['RUSTFLAGS']=env['RUSTDOCFLAGS']='-Ldependency='+str(work)+' --extern plan_values_k='+str(work/'libplan_values_k.rlib')
    receipt['flags']=env['RUSTFLAGS'].replace(str(root),'$LANE_ROOT')
    log=run(3,'cargo','test','--offline','--locked','--release','--target-dir',work/'integrated-target',
            '-p','exact-plan','-p','exact-plan-observe',cwd=dest)
    Path('integrated.log').write_text(log)
    totals=re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',log)
    assert totals and 'state_schema_is_deterministic_on_empty_plan' in log
    receipt['rungs']['3'][-1].update(passed=sum(int(p) for p,_ in totals),ignored=sum(int(i) for _,i in totals))

def main():
    run(2,'cargo','build','--release','--offline','--locked','-p','exact-plan',cwd=root/'rust')
    page=join('../types','../entry','../reader','scalar','page')
    if sys.argv[1:]==['bench']:
        build('page',page)
        env['PLAN_BINDINGS']=str(work/'pageabi/page.rs')
        print(rust('bench','-L.','-lstatic=page'))
        return
    rust('harvest')
    page_test=replay('page',page,290)
    build('page',page)
    mutate('page',page_test,[('override','(page.bits&32768)','(page.bits&1)'),('mask','bits&0xffff7fff','bits&0xffffffff'),('field','(b&8192)!=0','(b&4096)!=0'),('tier','high\\x00mid','high\\x00bad')])
    run(1,laser,'verify','page.lsrk','--target=wasm32','--lean','--json')
    run(1,laser,'build','page.lsrk','--target=wasm32','--release','--lean','-o','page.wasm')
    assert int(run(2,'node',src/'oracle/page.js'))==290
    integrate('page')
    receipt['files']={'plan/src/page.rs':3}
    receipt['ok']=True

try:
    main()
finally:
    if len(sys.argv)==1: (src/'evidence.json').write_text(json.dumps(receipt,indent=2)+'\n')
