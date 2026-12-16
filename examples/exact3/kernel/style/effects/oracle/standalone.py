"""Use the lead's join and workspace, replacing only the seven assigned Rust modules."""
from pathlib import Path
import hashlib, json, os, re, shutil, statistics, sys

here = Path('effects/oracle')
sys.path.insert(0, str(Path('oracle').resolve()))
import check as c
import snapshot, run as group, overlay, observe, maths

work = c.work = c.target / 'effects-run'
abi = work / 'abi'
report = c.report
report['group'] = 'effects'
work.mkdir(exist_ok=True, parents=True)

def workspace(key):
    shutil.rmtree(work/key, ignore_errors=True)
    w = c.workspace(key)
    src = w/'kernel/style'
    with (src/'Cargo.toml').open('a') as f:
        f.write('\n[dev-dependencies]\nlibm="=0.2.16"\nserde={version="1.0",features=["derive"]}\nserde_json="1.0"\n')
    ex = src/'examples'
    ex.mkdir(exist_ok=True)
    if key=='integrated':
        overlay.apply(w)
    observe.install(src,key=='integrated')
    with (src/'src/style.rs').open('a') as f:
        f.write('\n'+(here/'access.rs').read_text())
    shutil.copy(here/'examples.rs', ex/'effects.rs')
    shutil.copy(here/'reference.inc', ex/'effects_reference.inc')
    shutil.copy(here/'cases.txt', ex/'effects_cases.inc')
    for name in ('backdrop','space','border','effects','shadow','symbols','stroke'):
        path=Path('src/style')/(name+'.rs')
        original=(c.rust/'kernel/style'/path).read_bytes()
        if b'#[cfg(test)]' in original:
            assert (src/path).read_bytes().endswith(original[original.index(b'#[cfg(test)]'):]),name
    if c.bench:
        shutil.copy(here/'bench.rs',ex)
        shutil.copy('oracle/bench.rs',ex/'fallback.rs')
        if key=='integrated':
            # Exercise the shared workload against its real owner.
            source=src/'src/position_try.rs'
            tests=source.read_text().split('#[cfg(test)]',1)[1]
            source.write_text(Path('oracle/adapter/position_try.rs').read_text()+'\n#[cfg(test)]'+tests)
    return ex

def example(key,env):
    data=c.cargo(key,'run','-p','exact-kernel-style','--example','effects',env=env)
    if 'platform ' in data:
        data,stats=data.split('platform ')
        c.stage['platform']=maths.metrics(stats)
    want=(here/'vectors.txt').read_text()
    if data!=want:
        for i,(a,b) in enumerate(zip(data.splitlines(),want.splitlines())):
            assert a==b,(key,i,a,b)
        raise AssertionError((key,len(data),len(want)))
    c.stage['vectors']=dict(count=len(data.splitlines()),sha256=hashlib.sha256(data.encode()).hexdigest())
    print(key,c.stage['vectors'],flush=True)

def bench(env,program,workload):
    for key in ('stock','integrated'):
        c.cargo(key,'build','--example',program,'-p','exact-kernel-style',env=env if key=='integrated' else None)
    pairs=[]
    expected=None
    for i in range(9):
        pair={}
        order=['stock','integrated','control']
        order=order[i%3:]+order[:i%3]
        for name in order[::(-1 if i%2 else 1)]:
            key='stock' if name=='control' else name
            exe=c.target/key/'release/examples'/program
            rss=work/'rss'
            if sys.platform=='darwin':
                result=c.run('/usr/bin/time','-l','-o',rss,exe)
                peak=int(re.search(r'(\d+)\s+maximum resident set size',rss.read_text())[1])
            else:
                result=c.run('/usr/bin/time','-f','%M','-o',rss,exe)
                peak=int(rss.read_text())*1024
            *answers,total=result.splitlines()
            ns,check=map(int,total.split())
            if expected is None: expected=answers,check
            assert len(answers)==7 and expected==(answers,check)
            pair[name]=dict(ns=ns,peak_rss_bytes=peak)
        pairs.append(pair)
        print(pair,flush=True)
    report.setdefault('workloads',{})[program]=dict(workload=workload,calls=140000,
        warmup=7000,samples=pairs,outputs=expected,paired_change_pct=statistics.median(
        100*(p['integrated']['ns']/p['stock']['ns']-1) for p in pairs))

def library():
    c.stage=report['rung1']
    shutil.rmtree(abi,ignore_errors=True)
    abi.mkdir()
    body=c.production(c.prepare(work,{},False))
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
            assert any(name.startswith('ks_fx_') for name in calls),package
            c.stage.setdefault('suite_bindings',{})[package]=calls
            print(package,result[package],calls,flush=True)
    return result

def skipped():
    import subprocess
    trace=work/'called'
    exe=c.target/'integrated/release/examples/effects'
    def invoke(skip):
        trace.write_text('')
        p=subprocess.run([exe],env=dict(os.environ,KS_TRACE_PATH=str(trace),KS_SKIP_K=skip),
                         cwd=work/'integrated',capture_output=True,timeout=60)
        return p,set(trace.read_text().splitlines())
    positive,seen=invoke('')
    assert positive.returncode==0 and positive.stdout==(here/'vectors.txt').read_bytes()
    source=''.join((work/'integrated/kernel/style/src/style'/f).read_text() for f in ('fx.rs','backdrop.rs','effects.rs','border.rs','space.rs','stroke.rs','shadow.rs','symbols.rs'))
    required=set(re.findall(r'(?:k|laser_style)::(ks_\w+)\(',source))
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
    c.stage=report['rung3']
    c.stage['stock']=suites('stock',None)
    c.stage['overlay']=suites('integrated',env)
    assert c.stage['stock']==c.stage['overlay']
    c.stage['skipped_calls']=skipped()
    c.stage=report['rung2']
    from faults import mutation_pass
    c.stage.update(mutation_pass(c, group, body, fixture))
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
        bench(env,'fallback','ordered position-try fallback parse, CSS and drop')
        return bench(env,'bench','ordered backdrop parse, refusal, CSS and drop')
    manifest=ex.parent/'Cargo.toml'
    original=manifest.read_text()
    try:
        manifest.write_text(original.replace('[dependencies]','[dependencies]\nlibm = "=0.2.16"'))
        with maths.reference(work/'stock'):
            c.stage=report['rung2']
            example('stock',None)
            maths.generated(c.cargo,ex,c.stage,env)
    finally:
        manifest.write_text(original)
    import sweep_state
    report['rung2']['sampled_mutations']=sweep_state.verify()
    validate(ex,env)
    report['group_rung3']=True

if __name__=='__main__':
    try: check()
    except Exception as e:
        report['failures'].append(repr(e))
        raise
    finally:
        if not c.standalone:
            out=here.parent/('baseline.json' if c.bench else 'evidence.json')
            out.write_text(json.dumps(report,indent=2)+'\n')
