"""Build in lane scratch, with Rust as the independent source of answers."""
from pathlib import Path
import os, json, subprocess, platform, tempfile, struct, shlex, sys, hashlib, re
env=os.environ
root=Path(env['TMPDIR']).parent
src=Path(__file__).resolve().parents[1]
oracle=src/'oracle'
rust=Path(env['RUST_TREE'])
work=Path(tempfile.mkdtemp(dir=env['TMPDIR'], prefix='texts-'))
release=Path(env['CARGO_TARGET_DIR'])/'release'
laser=env['LASER']
def pin(key,default):
    path=Path(env.get('KPORT',root))/key
    return path.read_text().strip() if path.is_file() else default
report=dict(host=platform.platform(),compiler_pin=pin('compiler-pin','dc92ac9bdf9c69cb80b57c2959c232341494323a'),
            exact3_pin=pin('exact3-pin','fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'),rungs={'1':[],'2':[],'3':[]},ok=False)
import shutil
if platform.system()=="Darwin":
    (work/"ar").symlink_to(shutil.which("llvm-ar"))
    env["PATH"]=str(work)+os.pathsep+env["PATH"]
print(work,flush=True)

def run(rung,*cmd,cwd=work,binary=False,negative=False):
    cmd=[str(x) for x in cmd]
    name=shlex.join(cmd).replace(str(work),'$WORK').replace(str(root),'$LANE_ROOT')
    print(name[:160],flush=True)
    record=dict(command=name,cwd=str(cwd).replace(str(work),'$WORK').replace(str(root),'$LANE_ROOT'))
    report['rungs'][str(rung)].append(record)
    result=subprocess.run(cmd,cwd=cwd,capture_output=True)
    log=(result.stdout+result.stderr).decode(errors='replace')
    (work/f'{rung}-{len(report["rungs"][str(rung)])}.log').write_text(log)
    record['exit']=result.returncode
    if negative:
        if result.returncode and 'FAIL test_plan_' in log:
            record['rejected']=True
            return
    elif not result.returncode:
        if '--json' in cmd:
            j=json.loads(result.stdout)
            assert j['ok']
            if 'test' in cmd:
                assert j['passed'] and not j['failed'] and set(j['arms'])=={'native-o3','native-asan-ubsan','pilot'}
                record.update(passed=j['passed'],arms=j['arms'])
            else:
                assert j['lean_certify_ok'] and j['verification_mode']=='lean4'
                record.update(approved=j['lean_approved_sites'],sites=j['lean_total_sites'],residual=len(j['lean_residuals']))
        if 'test result:' in log:
            rows=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',log)
            assert rows
            record.update(passed=sum(int(a) for a,b in rows),ignored=sum(int(b) for a,b in rows))
        match=re.search(r'(native|wasm) matched (\d+)',log)
        if match:
            record['matched']=int(match[2])
            assert record['matched']==(report['vectors'][1] if match[1]=='wasm' else sum(report['vectors'].values()))
        return result.stdout if binary else log
    record['failure']=log[-3000:]
    print(log[-3000:])
    raise RuntimeError(name)

def driver(name,*extra):
    dirs=sorted({p.parent for p in release.rglob('*.rlib')})
    run(2,env['PLAN_RUSTC'],'--edition=2021','-Copt-level=3','-Cpanic=abort','-Clto=fat',
        oracle/(name+'.rs'),'--extern',f'exact_plan={release}/libexact_plan.rlib',
        *['-Ldependency='+str(p) for p in dirs],*extra,'-o',name)

def vectors():
    driver('harvest')
    b=run(2,'./harvest',binary=True)
    (work/'vectors.bin').write_bytes(b)
    assert b==(oracle/'vectors.bin').read_bytes(), 'uncommitted vector changes'
    report['vectors_sha256']=hashlib.sha256(b).hexdigest()
    pos=0
    counts={}
    batches={}
    while pos<len(b):
        start=pos
        op=b[pos]
        pos+=1
        for _ in range(2):
            n=struct.unpack_from('<I',b,pos)[0]
            pos+=4+n
        counts[op]=counts.get(op,0)+1
        key=(op,(counts[op]-1)//24)
        batches[key]=batches.get(key,b'')+b[start:pos]
    for (op,k),block in sorted(batches.items()):
        data=''.join(f'\\x{x:02x}' for x in block)
        yield f'pub fn test_plan_texts_{op}_{k}() -> bool:\n\tfacets no_gc, fuel\n\treturn plan_texts_replay(b"{data}")\n'
    assert pos==len(b)
    report['vectors']=counts

def build(name,source):
    path=work/(name+'.lsrk')
    from silent import audit
    report[name+"_audit"]=audit(source)
    path.write_text(source)
    run(1,laser,'verify',path,'--lean','--json')
    run(1,laser,'build',path,'--release','--lean','--emit-abi',name+'abi','--static-lib','lib'+name+'.a')

def main():
    assert len(sys.argv)==1 or sys.argv[1:]==['bench']
    run(2,'cargo','build','--release','--offline','--locked','-p','exact-plan',cwd=rust)
    source=(src/'hour.lsrk').read_text()
    parts='../types ../entry vendor/base/002/text ../reader ../writer ../debug ../pool vendor/base/002/number hour requests common strings locales plural message audit surface api'.split()
    if len(sys.argv)==1:
        source='\n'.join((src/(s+'.lsrk')).read_text() for s in parts)
    build('texts',source)
    from adapter.decode import decode
    run(1,laser,'verify',src/'requests.lsrk','--lean','--target=wasm32','--json')
    run(1,laser,'build',src/'requests.lsrk','--lean','--release','--target=wasm32','-o','requests.wasm')
    (work/'program.rs').write_text(decode(work/'requests.wasm'))
    shutil.copy(oracle/'adapter/wasm.rs',work)
    env['PLAN_WASM']=str(work/'wasm.rs')
    if sys.argv[1:]==['bench']:
        env['PLAN_BINDINGS']=str(work/'textsabi/texts.rs')
        driver('bench','-L.','-lstatic=texts')
        samples=run(2,'./bench')
        print(samples)
        (src/'bench.csv').write_text(samples)
        joined='\n'.join((src/(s+'.lsrk')).read_text() for s in parts)
        build('costlib',joined)
        env['PLAN_BINDINGS']=str(work/'costlibabi/costlib.rs')
        run(2,env['PLAN_RUSTC'],'--edition=2021',oracle/'adapter/constants.rs','-L.','-lstatic=costlib','-o','constants')
        (work/'marker.rs').write_text(run(2,'./constants').strip().splitlines()[-1])
        env['PLAN_MARKER']=str(work/'marker.rs')
        driver('cost','-L.','-lstatic=costlib')
        data=run(2,'./cost')
        print(data)
        (src/'cost.csv').write_text(data.split('Rust string capacity')[0])
        return
    run(2,'node',oracle/'scalar.js')
    report['scalar_cases']=(work/'scalar.bin').stat().st_size//48
    assert report['scalar_cases']>=10000
    run(1,sys.executable,src/'../oracle/records.py',work/'texts.lsrk')
    imports=json.loads((work/'imports.json').read_text())
    report['records']=dict(qualified=len(imports['supported']),used=imports['used'],refused=len(imports['rejected']))
    run(1,laser,'build','imported.lsrk','--release','--lean','--static-lib','libimported.a')
    tests=source+(oracle/'replay.lsrk').read_text()+'\n'.join(vectors())
    from silent import audit
    report['test_audit']=audit(tests)
    (work/'test.lsrk').write_text(tests)
    run(2,laser,'test','test.lsrk','--json')
    env['PLAN_BINDINGS']=str(work/'textsabi/texts.rs')
    run(2,env['PLAN_RUSTC'],'--edition=2021',oracle/'native.rs','-L.','-lstatic=texts','-o','native')
    print(run(2,'./native'))
    run(2,env['PLAN_RUSTC'],'--edition=2021',oracle/'native.rs','-L.','-lstatic=imported','-o','shared')
    print(run(2,'./shared'))
    run(1,laser,'verify',src/'hour.lsrk','--lean','--target=wasm32','--json')
    run(1,laser,'build',src/'hour.lsrk','--lean','--release','--target=wasm32','-o','hour.wasm')
    print(run(2,'node',oracle/'wasm.js'))
    from mutations import changes
    for label,old,new in changes:
        path=work/(label+'.lsrk')
        assert tests.count(old)==1,(label,tests.count(old))
        path.write_text(tests.replace(old,new))
        run(2,laser,'test',path,negative=True)
    from adapter.integrate import integrate
    integrate(run,work,rust,oracle,env)
    report['files']={'plan/src/strings.rs':3,'plan/src/i18n.rs':3,'plan/src/surface_arguments.rs':3}
    report['ok']=True

try:
    main()
finally:
    if len(sys.argv)==1: (src/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
