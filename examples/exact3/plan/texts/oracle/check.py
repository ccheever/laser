"""Build in lane scratch, with Rust as the independent source of answers."""
from pathlib import Path
import os, json, subprocess, platform, tempfile, struct, shlex, sys, hashlib, re
import shutil
from replay import joined, replay, src, parts
env=os.environ
oracle=src/'oracle'
only_k=sys.argv[1:]==['k-only']
bench=sys.argv[1:]==['bench']
rust=None if only_k else Path(env['RUST_TREE']).resolve()
work=Path(tempfile.mkdtemp(dir=env['TMPDIR'], prefix='texts-')).resolve()
for key in ['LASER_CACHE_DIR','CARGO_TARGET_DIR','LASER','LASER_LEAN_CHECK']:
    if key.startswith('LASER') and key!='LASER_CACHE_DIR':
        env[key]=str(Path(shutil.which(env[key]) or env[key]).absolute())
    else:
        env[key]=str(Path(env[key]).resolve())
libraries=[]
laser=env['LASER']
env['PLAN_RUSTC']=env.get('RUSTC','rustc')
report=dict(host=platform.platform(),rungs={'1':[],'2':[],'3':[]},ok=False)
print(work,flush=True)


def portable(value):
    text=str(value)
    for path,name in [(work,'WORK'), (src,'TEXTS'), (rust,'RUST_TREE'),
                      (laser,'LASER'), (sys.executable,'PYTHON'),
                      (env['CARGO_TARGET_DIR'],'CARGO_TARGET_DIR'),
                      (env.get('KPORT'),'KPORT'), (env.get('LASER_PIN_FILE'),'LASER_PIN_FILE')]:
        if path:
            text=text.replace(str(path),'$'+name)
    return text

def run(rung,*cmd,cwd=work,binary=False,negative=False):
    cmd=[str(x) for x in cmd]
    name=portable(shlex.join(cmd))
    print(name[:160],flush=True)
    record=dict(command=name,cwd=portable(cwd))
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
        if match and match[1]=='native':
            record['unicode_scalars']=int(re.search(r'whitespace matched (\d+)',log)[1])
            assert record['unicode_scalars']==0x110000-0x800
        if 'plan_texts_const' in cmd:
            record['fill_44x20000_us']=int(re.search(r'44 fills of 20000 placeholders in (\d+) us',log)[1])
        return result.stdout if binary else log
    record['failure']=log[-3000:]
    print(log[-3000:])
    raise RuntimeError(name)

def driver(name,*extra):
    dirs=sorted({p.parent for p in libraries})
    exact, = [p for p in libraries if p.name=='libexact_plan.rlib' or p.name.startswith('libexact_plan-')]
    run(2,env['PLAN_RUSTC'],'--edition=2021','-Copt-level=3','-Cpanic=abort','-Clto=fat',
        oracle/(name+'.rs'),'--extern',f'exact_plan={exact}',
        *['-Ldependency='+str(p) for p in dirs],*extra,'-o',name)

def provenance():
    # The distributed compiler's ABI banners say "git unknown". Record the
    # release's companion pin and identify the executable itself by digest.
    commit=env.get('K_PIN') or env.get('LASER_PIN')
    if not commit and ('LASER_PIN_FILE' in env or 'KPORT' in env):
        pin=Path(env['LASER_PIN_FILE']) if 'LASER_PIN_FILE' in env else Path(env['KPORT'])/'compiler-pin'
        commit=run(1,'cat',pin.resolve()).strip()
    elif not commit:
        commit=run(1,'git','rev-parse','HEAD',cwd=Path(laser).resolve().parent).strip()
    assert re.fullmatch('[0-9a-f]{40}',commit),commit
    report.update(compiler_pin=commit,compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest())
    if not only_k:
        report['rustc']=run(2,env['PLAN_RUSTC'],'--version',cwd=rust).strip()
        report['exact3_pin']=env.get('EXACT3_PIN') or run(2,'git','rev-parse','HEAD',cwd=rust).strip()
        channel=re.search(r'channel\s*=\s*"([^"]+)"',(rust/'rust-toolchain.toml').read_text())[1]
        assert report['rustc'].split()[1]==channel,report['rustc']

def build(name,source):
    path=work/(name+'.lsrk')
    from silent import audit
    report[name+"_audit"]=audit(source)
    path.write_text(source)
    run(1,laser,'verify',path,'--lean','--json')
    run(1,laser,'build',path,'--release','--lean','--emit-abi',name+'abi','--static-lib','lib'+name+'.a')

def main():
    assert len(sys.argv)==1 or only_k or bench
    provenance()
    source=(src/'hour.lsrk').read_text() if bench else joined()
    report['source_sha256']=hashlib.sha256(source.encode()).hexdigest()
    if not bench:
        report['shared_sha256']={p:hashlib.sha256((src/(p+'.lsrk')).read_bytes()).hexdigest()
                                 for p in parts if p.startswith('../')}
    build('texts',source)
    from adapter.decode import decode
    run(1,laser,'verify',src/'requests.lsrk','--lean','--target=wasm32','--json')
    run(1,laser,'build',src/'requests.lsrk','--lean','--release','--target=wasm32','-o','requests.wasm')
    (work/'program.rs').write_text(decode(work/'requests.wasm'))
    shutil.copy(oracle/'adapter/wasm.rs',work)
    env['PLAN_WASM']=str(work/'wasm.rs')
    if not only_k:
        artifacts=run(2,'cargo','build','--release','--offline','--locked','--message-format=json',
                      '-p','exact-plan',cwd=rust,binary=True)
        for item in map(json.loads, artifacts.splitlines()):
            if item['reason']=='compiler-artifact':
                libraries.extend(Path(p) for p in item['filenames'] if p.endswith('.rlib'))
    if bench:
        env['PLAN_BINDINGS']=str(work/'textsabi/texts.rs')
        driver('bench','-L.','-lstatic=texts')
        samples=run(2,'./bench')
        print(samples)
        (work/'bench.csv').write_text(samples)
        build('costlib',joined())
        env['PLAN_BINDINGS']=str(work/'costlibabi/costlib.rs')
        run(2,env['PLAN_RUSTC'],'--edition=2021',oracle/'adapter/constants.rs','-L.','-lstatic=costlib','-o','constants')
        (work/'marker.rs').write_text(run(2,'./constants').strip().splitlines()[-1])
        env['PLAN_MARKER']=str(work/'marker.rs')
        driver('cost','-L.','-lstatic=costlib')
        data=run(2,'./cost')
        print(data)
        (work/'cost.csv').write_text(data.split('Rust string capacity')[0])
        return
    run(2,'node',oracle/'scalar.js')
    report['scalar_cases']=(work/'scalar.bin').stat().st_size//48
    assert report['scalar_cases']>=10000
    run(1,sys.executable,src/'../oracle/records.py',work/'texts.lsrk')
    imports=json.loads((work/'imports.json').read_text())
    report['records']=dict(qualified=len(imports['supported']),used=imports['used'],refused=len(imports['rejected']))
    run(1,laser,'build','imported.lsrk','--release','--lean','--static-lib','libimported.a')
    b=(oracle/'vectors.bin').read_bytes()
    if not only_k:
        driver('harvest')
        fresh=run(2,'./harvest',binary=True)
        (work/'harvest.bin').write_bytes(fresh)
        assert fresh==b, 'capture differs from the pinned Rust oracle'
    (work/'vectors.bin').write_bytes(b)
    report['vectors_sha256']=hashlib.sha256(b).hexdigest()
    report['vectors'],cases=replay(b)
    tests=source+cases
    from silent import audit
    report['test_audit']=audit(tests)
    (work/'test.lsrk').write_text(tests)
    run(2,laser,'test','test.lsrk','--json')
    run(1,laser,'verify',src/'hour.lsrk','--lean','--target=wasm32','--json')
    run(1,laser,'build',src/'hour.lsrk','--lean','--release','--target=wasm32','-o','hour.wasm')
    print(run(2,'node',oracle/'wasm.js'))
    if only_k:
        report['ok']=True
        return
    env['PLAN_BINDINGS']=str(work/'textsabi/texts.rs')
    run(2,env['PLAN_RUSTC'],'--edition=2021',oracle/'native.rs','-L.','-lstatic=texts','-o','native')
    print(run(2,'./native'))
    run(2,env['PLAN_RUSTC'],'--edition=2021',oracle/'native.rs','-L.','-lstatic=imported','-o','shared')
    print(run(2,'./shared'))
    from capacity import prepare
    run(2,*prepare(work,work/'textsabi','texts'))
    coverage=run(2,'./capacity','vectors.bin')
    print(coverage)
    measured=re.fullmatch(r'(\d+) cases, (\d+) append refusals, (\d+) functions\s*',coverage)
    report['capacity_cases'],report['forced_refusals'],report['functions_exercised']=map(int,measured.groups())
    assert report['capacity_cases']==sum(report['vectors'].values())
    from campaign import verify
    report['kmutate_table']=verify()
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
    (work/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
