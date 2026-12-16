from pathlib import Path
import os,platform,re,subprocess,json,sys,shutil,hashlib
from replay import prepare,replay
from verify import verify,suite
env=os.environ
root=Path.cwd()
rust=Path(env['RUST_TREE']).resolve()
d=Path(env['TMPDIR']).resolve()
laser=env['LASER']
def run(*cmd,cwd=d):
    print('Running',*cmd[:7],flush=True)
    return subprocess.check_output(cmd,cwd=cwd,text=True)
def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()
def reference():
    cmd='cargo build --offline --locked -p exact-js-ts-build --lib --message-format=json'
    output=run(*cmd.split(),cwd=rust)
    (d/'cargo.jsonl').write_text(output)
    paths=set()
    libs={}
    choices={}
    for line in output.splitlines():
        row=json.loads(line)
        if row['reason']=='compiler-message':
            print(row['message']['rendered'])
        if row['reason']!='compiler-artifact': continue
        for filename in row['filenames']:
            path=Path(filename)
            if path.suffix in ['.rlib','.so','.dylib','.dll']:
                paths.add(path.parent)
                name=row['target']['name']
                choices.setdefault(name,[]).append(path)
                libs[name]=path
    run(sys.executable,'oracle/harvest.py',cwd=root)
    # Cargo may also produce host copies of serde with different features.
    # Link a type witness instead of depending on artifact order or hashes.
    deps=['-Ldependency='+str(p) for p in sorted(paths)]
    (d/'probe.rs').write_text('pub fn check<T:serde::Serialize>(t:T){let _=serde_json::to_string(&t);}')
    def compatible():
        for s in choices['serde']:
            for j in choices['serde_json']:
                result=subprocess.run(['rustc','--crate-type=lib','--emit=metadata','probe.rs',
                    '--extern','serde='+str(s),'--extern','serde_json='+str(j),*deps],cwd=d,stderr=subprocess.PIPE)
                if not result.returncode: return s,j
        raise RuntimeError(result.stderr.decode())
    libs['serde'],libs['serde_json']=compatible()
    args=[]
    for name in ['exact_js_ts_build','serde_json','serde','sha2','exact_js_admit','exact_js_prelude','exact_module_schema','oxc_allocator','oxc_parser','oxc_ast_visit','oxc_ast','oxc_span']:
        args+=['--extern',name+'='+str(libs[name])]
    args+=['-Ldependency='+str(p) for p in sorted(paths)]
    (d/'args.json').write_text(json.dumps(args))
    if 'bench' in sys.argv:
        from bench import bench
        bench(d,rust,args)
        sys.exit(0)
    cases={}
    for module,name in [('env','env'),('maps','maps'),('rules','rules'),('local','bindings'),('flows','flows'),('direct','direct'),('driver','harness'),('cli','responses'),('format','format'),('manifest','manifest')]:
        run('rustc','--edition=2021',module+'.rs','-o','harvest',*args)
        out=run('./harvest')
        tmp=d/(name+'.answers')
        tmp.write_text(out)
        assert out==Path('oracle/'+name+'.lsrk').read_text(), name+' Rust vectors changed'
        cases[name]=dict(vectors=out.count('fn test_'),sha256=digest(tmp))
    return dict(command=cmd+' then rustc --edition=2021 for each oracle and ./harvest',cases=cases)
def build():
    base=Path('../../base/snapshot/007')
    for f in Path('vendor/base/007').glob('*.lsrk'):
        assert f.read_bytes()==(base/f.name).read_bytes(),f
    print('Base snapshot 007 matches',flush=True)
    for f in Path('vendor/admit').glob('*.lsrk'):
        assert f.read_bytes()==(Path('../admit')/f.name).read_bytes()
    assert Path('vendor/schema/module_schema.lsrk').read_bytes()==Path('../../modules/schema/shared/module_schema.lsrk').read_bytes()
    schema=Path('vendor/schema')
    for f in (schema/'oracle/order').read_text().split():
        if f!='shared/module_schema.lsrk':
            assert (schema/f).read_bytes()==(Path('../../modules/schema')/f).read_bytes()
    prepare(d)
    evidence={}
    for target in ['native64','wasm32']:
        args=['build','define.lsrk','--lean','--release','--target='+target]
        if target=='native64': args+=['--emit-abi','abi']
        out=run(laser,*args)
        (d/(target+'.log')).write_text(out)
        a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',out).groups())
        evidence[target]=dict(command='laser '+' '.join(args),approved=a,residual=t-a)
    assert env['K_PIN'][:12] in (d/'abi/define.rs').read_text().splitlines()[0]
    evidence['wasm32']['node']=int(run('node',root/'oracle/wasm.js'))
    return evidence
def check():
    evidence={'K_PIN':env['K_PIN'],'EXACT3_PIN':env['EXACT3_PIN'],'rustc':run('rustc','--version').strip(),'host':platform.system()+' '+platform.machine()}
    evidence['rung1']=build()
    if 'bench' in sys.argv: reference()
    evidence['rung1'].update(verify(d))
    others=suite(d)
    report=replay(d)
    print('Passed',report['passed'],flush=True)
    if 'k' in sys.argv: return
    two=dict(command='laser test vectors.lsrk --json',passed=report['passed'],arms=report['arms'])
    two['additional']=others
    two['reference']=reference()
    src=d/'define.lsrk'
    original=src.read_text()
    try:
        src.write_text(original.replace('key.len>128','key.len>=128'))
        p=subprocess.run([laser,'test','vectors.lsrk','--json'],cwd=d,stdout=subprocess.PIPE)
        fail=json.loads(p.stdout)
        assert p.returncode==1 and fail['failed'] and fail['entry_errors']==0
        two['mutation']={'change':'key.len>128 to >=128','failed':fail['failed']}
    finally:
        src.write_text(original)
    import recheck
    two['seeds']=dict(command='python3 oracle/recheck.py',results=recheck.check())
    evidence['rung2']=two
    evidence['rung3']={'status':'unproven'}
    sys.path.insert(0,str(root/'oracle/adapter'))
    import integration
    integration.overlay()
    cmd='rustc --edition=2021 -O -Awarnings exercise.rs -Lnative=. -lstatic=tsbuild'
    run(*cmd.split(),*json.loads((d/'args.json').read_text()))
    count=int(run('./exercise'))
    assert count==1000000
    two['native']=dict(command=cmd+' with reference libraries then ./exercise',iterations=count)
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    results={}
    for package in ['exact-js-ts-build','exact-macos']:
        results[package]=integration.run(package)
        (d/'integration.json').write_text(json.dumps(results,indent=2))
        if results[package]['exit']: break
    if not results['exact-js-ts-build']['exit']:
        evidence['reach']=integration.reach()
        evidence['cli']=integration.cli_cases()
        evidence['skip_test']=integration.skip_test()
    evidence['mixed']=results
    ok=len(results)==2 and all(row['passed'] and not row['exit'] and row['calls'] for row in results.values())
    evidence['mixed_pass']=ok
    if ok:
        calls=results['exact-js-ts-build']['calls']
        assert all(calls.get(f,0)>0 for f in ('ts_insert','ts_key','ts_define','ts_env_error'))
        evidence['rung3']=dict(status='mixed',complete=['src/define.rs'],test_inputs=['src/admit_tests.rs','src/tests.rs','tests/seeded.rs'],
            limitation='The dependent enters tool resolution only. Other source files have incomplete replacements or no integrated calls.')
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    if not ok: raise SystemExit('mixed integration failed')
if __name__=='__main__': check()
