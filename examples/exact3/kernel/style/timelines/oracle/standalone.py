"""Use the lead's join and workspace, replacing only the three assigned Rust modules."""
from pathlib import Path
import hashlib, json, os, re, shutil, sys

here = Path('timelines/oracle')
sys.path.insert(0, str(Path('oracle').resolve()))
import check as c
import snapshot, run as group, overlay

work = c.work = c.target / ('timelines-bench' if c.bench else 'timelines-run')
abi = work / 'abi'
report = c.report
report['group'] = 'timelines'
work.mkdir(exist_ok=True, parents=True)

def workspace(key):
    from slice import workspace as stage
    w = stage(key)
    ex = w / "kernel/style/examples"
    if key == "integrated":
        overlay.apply(w)
        stock = c.work / "stock/kernel/style/src/timeline.rs"
        candidate = w / "kernel/style/src/timeline.rs"
        assert stock.read_text().split("#[cfg(test)]")[1] == candidate.read_text().split("#[cfg(test)]")[1]
    if c.bench:
        shutil.copy(here/'bench.rs',ex)
    return ex

def example(key,env):
    opts = ["--jobs=1"] if c.bench else []
    data=c.cargo(key,'run','-p','exact-kernel-style','--example','timelines',*opts,env=env)
    want=(here/'vectors.txt').read_text()
    if data!=want:
        for i,(a,b) in enumerate(zip(data.splitlines(),want.splitlines())):
            assert a==b,(key,i,a,b)
        raise AssertionError((key,len(data),len(want)))
    c.stage['vectors']=dict(count=len(data.splitlines()),sha256=hashlib.sha256(data.encode()).hexdigest())
    print(key,c.stage['vectors'],flush=True)

def library():
    c.stage=report['rung1']
    shutil.rmtree(abi,ignore_errors=True)
    abi.mkdir()
    body=c.production(c.prepare(work,{},False))
    c.declared(body)
    assert all((here.parent/file).read_text().split('\n',1)[-1] in body for file in (here.parent/'SOURCES.txt').read_text().splitlines())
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
    if not c.bench: c.bypass.instrument(abi/'style.rs')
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
    exe=c.target/'integrated/release/examples/timelines'
    def invoke(skip):
        trace.write_text('')
        p=subprocess.run([exe],env=dict(os.environ,KS_TRACE_PATH=str(trace),KS_SKIP_K=skip),
                         cwd=work/'integrated',capture_output=True,timeout=60)
        return p,set(trace.read_text().splitlines())
    positive,seen=invoke('')
    assert positive.returncode==0 and positive.stdout==(here/'vectors.txt').read_bytes()
    source=''.join((work/'integrated/kernel/style/src'/f).read_text() for f in ('timeline.rs','timeline/scroll.rs','timeline/range.rs'))
    required=set(re.findall(r'k::(ks_\w+)\(',source))
    assert required==seen and required,required^seen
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
    c.stage['vectors']=report['setup']['vectors']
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
    from generated import generated
    generated(c.cargo,ex,c.stage,env)
    c.stage=report['rung3']
    c.stage['stock']=suites('stock',None)
    c.stage['overlay']=suites('integrated',env)
    assert c.stage['stock']==c.stage['overlay']
    c.stage['skipped_calls']=skipped()
    c.stage=report['rung2']
    assert c.report['rung3']['suite_bindings']['exact-kernel-style']
    c.stage.update(c.writers.mutation_pass(here,body,fixture,c.run,c.laser,c.arms,work))
    print(c.stage['passed'],len(c.stage['refused']),'faults refused',flush=True)

def check():
    report['compiler_pin']=c.run('git','rev-parse','--verify',os.environ['K_PIN']+'^{commit}').strip()
    c.stage['base']=snapshot.validate()
    if c.standalone: return library()
    report['rustc']=c.run('rustc','--version').strip()
    assert report['rustc'].split()[1]==os.environ['RUSTUP_TOOLCHAIN'] and report['rust_pin']
    ex=workspace('stock')
    example('stock',None)
    env=library()
    workspace('integrated')
    c.stage=report['rung3']
    example('integrated',env)
    if c.bench:
        from measure import bench
        return bench(c,env)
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
