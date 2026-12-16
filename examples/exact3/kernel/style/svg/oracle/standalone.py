"""Use the lead's join and workspace, replacing only the six SVG modules."""
from pathlib import Path
import hashlib, json, os, re, shutil, sys

here = Path('svg/oracle')
sys.path.insert(0, str(Path('oracle').resolve()))
import check as c
import snapshot, run as group, overlay

work = c.work = c.target / 'svg-run'
abi = work / 'abi'
report = c.report
report['group'] = 'svg'
work.mkdir(exist_ok=True, parents=True)

def workspace(key):
    shutil.rmtree(work/key, ignore_errors=True)
    w = c.workspace(key)
    src = w/'kernel/style'
    with (src/'Cargo.toml').open('a') as f:
        f.write('\n[dev-dependencies]\nlibm="=0.2.16"\nserde={version="1.0",features=["derive"]}\nserde_json="1.0"\n')
    ex = src/'examples'
    ex.mkdir(exist_ok=True)

    import observe
    if key=='integrated': overlay.apply(w)
    observe.install(src,key=='integrated')
    for origin,target in [('published.inc','published.inc'),('examples.rs','svg.rs'),('reference.inc','svg_reference.inc'),('cases.txt','svg_cases.inc')]:
        shutil.copy(here/origin,ex/target)
    return ex

def example(key,env):
    data=c.cargo(key,'run','-p','exact-kernel-style','--example','svg',env=env)
    if key=='stock':
        import maths
        data,stats=data.split('platform ')
        c.stage['platform']=maths.metrics(stats)
    added=(here/'published.txt').read_text()
    want=(here/'vectors.txt').read_text()+added
    if data!=want:
        for i,(a,b) in enumerate(zip(data.splitlines(),want.splitlines())):
            assert a==b,(key,i,a,b)
        raise AssertionError((key,len(data),len(want)))
    c.stage['vectors']=dict(count=len(data.splitlines()),sha256=hashlib.sha256(data.encode()).hexdigest())
    c.stage['published']=len(added.splitlines())
    print(key,c.stage['vectors'],flush=True)

def library():
    c.stage=report['rung1']
    shutil.rmtree(abi,ignore_errors=True)
    abi.mkdir()
    import join
    body=join.prepare(work,c)
    c.declared(body)
    path=work/'style.lsrk'
    path.write_text(body)
    c.stage.update(sha256=hashlib.sha256(body.encode()).hexdigest(),
                   compiler_sha256=hashlib.sha256(Path(c.laser).read_bytes()).hexdigest())
    c.verify(path,'native64')
    print(c.stage['native64'],flush=True)
    c.run(c.laser,'build',path,'--release','--lean','--emit-abi',abi,'--static-lib',abi/'libstyle.a','--json')
    if not c.bench:
        c.stage=report['wasm32']
        c.verify(path,'wasm32')
        c.run(c.laser,'build',path,'--release','--lean','--target=wasm32','-o',work/'style.wasm','--json')
    if c.standalone: return
    if not c.bench:
        # Instrument the actual provider exports as well as style bindings.
        import types
        instrument=types.ModuleType('instrument')
        code=Path('oracle/bypass.py').read_text().replace(r'(ks_\w+)',r'((?:ks_|svg_)\w+)')
        exec(compile(code,'oracle/bypass.py','exec'),instrument.__dict__)
        instrument.instrument(abi/'style.rs')
    c.run('rustc','-O','--edition=2021','--crate-name','laser_style','--crate-type','rlib',
          abi/'style.rs','-Lnative='+str(abi),'-lstatic=style','--out-dir',abi)
    flags=f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
    return dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)

def suites(key,env):
    result={}
    for package in ('exact-kernel-style','exact-svg-file'):
        trace=work/('trace_'+package)
        trace.write_text('')
        opts=dict(env,KS_TRACE_PATH=str(trace)) if env else None
        text=c.cargo(key,'test','-p',package,'--','--nocapture',env=opts)
        rows=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; .*? (\d+) filtered out',text)
        assert rows and all(a==b==d=='0' for _,a,b,d in rows),text
        result[package]=sum(int(n) for n,*_ in rows)
        assert result[package]>0
        if env:
            calls=sorted(set(trace.read_text().splitlines()))
            c.stage.setdefault('suite_bindings',{})[package]=calls
            print(package,result[package],calls,flush=True)
    return result

def skipped():
    import subprocess
    trace=work/'called'
    exe=c.target/'integrated/release/examples/svg'
    def invoke(skip):
        trace.write_text('')
        p=subprocess.run([exe],env=dict(os.environ,KS_TRACE_PATH=str(trace),KS_SKIP_K=skip),
                         cwd=work/'integrated',capture_output=True,timeout=60)
        return p,set(trace.read_text().splitlines())
    positive,seen=invoke('')
    assert positive.returncode==0 and positive.stdout==(here/'vectors.txt').read_bytes()+(here/'published.txt').read_bytes()
    src=work/'integrated/kernel/style/src/svg'
    source=''.join(f.read_text() for f in src.glob('*.rs'))
    source+=(here/'adapter/transform.inc').read_text().split('pub fn parse_length(')[0]
    source+=(here/'adapter/transform.inc').read_text().split('#[derive(Debug, Clone, Copy, PartialEq)]')[1]
    source+=(here/'adapter/view_box.inc').read_text().split('pub fn view_box_transform(')[1]
    required=set(re.findall(r'(?:k|laser_style)::((?:ks_|svg_)\w+)\(',source))
    assert required<=seen,required-seen
    refused={}
    for name in sorted(seen):
        neg,touched=invoke(name)
        assert name in touched,name
        if neg.returncode or neg.stdout!=positive.stdout:
            refused[name]=dict(exit=neg.returncode,output_changed=neg.stdout!=positive.stdout)
    assert refused.keys()==seen,seen-refused.keys()
    return refused

def validate(ex,env):
    c.stage=report['rung2']
    fixture=group.tests()
    body=group.code()
    path=work/'replay.lsrk'
    path.write_text(body+'\n'+fixture)
    result=json.loads(c.run(c.laser,'test',path,'--json'))
    assert result['ok'] and result['arms']==c.arms and result['passed']>0
    assert len(result['entries'])==1 and result['entries'][0]['status']=='complete'
    c.stage.update(passed=result['passed'],arms=c.arms)
    wasm=work/'replay.wasm'
    c.run(c.laser,'build',path,'--release','--lean','--target=wasm32','-o',wasm,'--json')
    tests=json.loads(c.run('node','oracle/wasm.mjs',wasm))
    assert len(tests)==result['passed']
    report['wasm32']['tests']=tests

    import published
    published.check_imports(c,work)
    import runpy,maths
    # The shapes oracle supplies the exact arc math comparison.
    shapes=runpy.run_path('shapes/oracle/maths.py')
    extra=ex/'shapes.rs'
    shutil.copy('shapes/oracle/examples.rs',extra)
    try:
        with shapes['reference'](ex.parents[2]), maths.reference(ex.parents[2]):
            c.stage=report['setup']
            example('stock',None)
            report['rung2']['vectors']=dict(count=len((here/'vectors.txt').read_text().splitlines()),sha256=hashlib.sha256((here/'vectors.txt').read_bytes()).hexdigest())
            c.stage=report['rung2']
            maths.generated(c.cargo,ex,c.stage,env)
    finally:
        extra.unlink()
    c.stage=report['rung3']
    c.stage['stock']=suites('stock',None)
    c.stage['overlay']=suites('integrated',env)
    assert c.stage['stock']==c.stage['overlay']
    assert all(c.stage['suite_bindings'].values())
    c.stage['skipped_calls']=skipped()
    print(len(c.stage['skipped_calls']),'skipped bindings refused',flush=True)
    c.stage=report['rung2']
    from faults import checked
    c.stage.update(checked(body,fixture))
    import sweep
    c.stage['kmutate']=sweep.audit(body,fixture)
    from audit_imports import audit
    c.stage['published_imports']['kmutate']=audit(work/'api.lsrk')
    print(c.stage['passed'],len(c.stage['refused']),'faults refused',flush=True)

def check():
    report['compiler_pin']=c.run('git','rev-parse','--verify',os.environ['K_PIN']+'^{commit}').strip()
    c.stage['base']=snapshot.validate()
    if c.standalone: return library()
    report['rustc']=c.run('rustc','--version').strip()
    assert report['rustc'].split()[1]==os.environ['RUSTUP_TOOLCHAIN'] and report['rust_pin']
    ex=workspace('stock')
    env=library()
    workspace('integrated')
    c.stage=report['rung3']
    example('integrated',env)
    validate(ex,env)

if __name__=='__main__':
    try: check()
    except Exception as e:
        report['failures'].append(repr(e))
        raise
    finally:
        if not c.standalone:
            out=here.parent/('baseline.json' if c.bench else 'evidence.json')
            out.write_text(json.dumps(report,indent=2)+'\n')
