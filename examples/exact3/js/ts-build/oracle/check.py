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
    for line in output.splitlines():
        row=json.loads(line)
        if row['reason']=='compiler-message':
            print(row['message']['rendered'])
        if row['reason']!='compiler-artifact': continue
        for filename in row['filenames']:
            path=Path(filename)
            if path.suffix in ['.rlib','.so','.dylib','.dll']:
                paths.add(path.parent)
                libs[row['target']['name']]=path
    run(sys.executable,'oracle/harvest.py',cwd=root)
    args=[]
    for name in ['exact_js_ts_build','serde_json','serde','sha2','exact_js_admit','exact_js_prelude','exact_module_schema']:
        args+=['--extern',name+'='+str(libs[name])]
    args+=['-Ldependency='+str(p) for p in sorted(paths)]
    if 'bench' in sys.argv:
        from bench import bench
        bench(d,rust,args)
        sys.exit(0)
    cases={}
    for module,name in [('env','env'),('maps','maps'),('rules','rules'),('local','bindings'),('flows','flows'),('direct','direct'),('driver','harness')]:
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
    evidence['rung2']=two
    evidence['rung3']={'status':'unproven'}
    subprocess.run([sys.executable,'oracle/adapter/integration.py','exact-js-ts-build','exact-static-web'],check=False)
    results=json.loads((d/'integration.json').read_text())
    evidence['mixed']=results
    ok=len(results)==2 and all(row['passed'] and not row['exit'] and row['calls'] for row in results.values())
    evidence['mixed_pass']=ok
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    if not ok: raise SystemExit('mixed integration failed')
if __name__=='__main__': check()
