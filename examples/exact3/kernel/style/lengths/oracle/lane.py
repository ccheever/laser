"""Use the lead's join and workspace, replacing only the six lengths modules."""
from pathlib import Path
import hashlib, json, os, re, shutil, statistics, sys

here = Path('lengths/oracle')
sys.path.insert(0, str(Path('oracle').resolve()))
slice_only=sys.argv[1:]==['slice']
if slice_only: sys.argv.pop()
import check as c
import snapshot, run as group, overlay, generated

work = c.work = c.target / 'lengths-run'
abi = work / 'abi'
report = c.report
report['group'] = 'lengths'
work.mkdir(exist_ok=True, parents=True)

def workspace(key):
    shutil.rmtree(work/key, ignore_errors=True)
    w = c.workspace(key)
    src = w/'kernel/style'
    with (src/'Cargo.toml').open('a') as f:
        f.write('\n[dev-dependencies]\nlibm="=0.2.16"\nserde={version="1.0",features=["derive"]}\nserde_json="1.0"\n')
    ex = src/'examples'
    ex.mkdir(exist_ok=True)
    with (src/'src/style.rs').open('a') as f:
        f.write('\n'+(here/'access.rs').read_text())
    shutil.copy(here/'examples.rs', ex/'lengths.rs')
    shutil.copy(here/'reference.inc',ex/'lengths_reference.inc')
    if key=='integrated':
        import runpy
        runpy.run_path('calc/oracle/overlay.py')['apply'](w)
        overlay.apply(w)
        # The lead installs its own tuple adapter in writers.install.
        # This integrated workspace uses the shared typed table directly.
        path=src/'src/style/k_relative.rs'
        text=path.read_text()
        start=text.index("#[derive(Debug, Clone, Default, PartialEq)]\npub struct Relative(")
        end=text.index("/// Whether CSS admits a length", start)
        text=text[:start]+(here/'retained.inc').read_text()+"\n"+text[end:]
        bridge=src/'src/ln.rs'
        legacy=bridge.read_text()
        bridge.write_text(legacy[:legacy.index("// The same handle map")]+legacy[legacy.index("pub fn register("):])
        start=text.index("fn pixels(id:")
        end=text.index("#[cfg(test)]", start)
        adapter=Path("oracle/adapter/relative.rs").read_text().replace(
            "self.k_copy_values(&patch, selected);",
            "let keep=self.relative.get(id); self.copy_rows(&patch,selected); self.relative.put(id,keep);")
        adapter=adapter[adapter.index("fn pixels(id:"):]
        path.write_text(text[:start]+adapter+"\n"+text[end:])
    if c.bench:
        shutil.copy(here/'bench.rs',ex)
    return ex

def example(key,env):
    data=c.cargo(key,'run','-p','exact-kernel-style','--example','lengths',env=env)
    want=(here/'vectors.txt').read_text()
    if data!=want:
        for i,(a,b) in enumerate(zip(data.splitlines(),want.splitlines())):
            assert a==b,(key,i,a,b)
        raise AssertionError((key,len(data),len(want)))
    c.stage['vectors']=dict(count=len(data.splitlines()),sha256=hashlib.sha256(data.encode()).hexdigest())
    print(key,c.stage['vectors'],flush=True)

def bench(env):
    for key in ('stock','integrated'):
        c.cargo(key,'build','--example','bench','-p','exact-kernel-style',env=env if key=='integrated' else None)
    pairs=[]
    expected=None
    for i in range(9):
        pair={}
        order=['stock','integrated','control']
        order=order[i%3:]+order[:i%3]
        for name in order[::(-1 if i%2 else 1)]:
            key='stock' if name=='control' else name
            exe=c.target/key/'release/examples/bench'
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
    report.update(workload='typeface longhand projection',calls=140000,
        warmup=7000,samples=pairs,outputs=expected,paired_change_pct=statistics.median(
        100*(p['integrated']['ns']/p['stock']['ns']-1) for p in pairs))

def library():
    c.stage=report['rung1']
    shutil.rmtree(abi,ignore_errors=True)
    abi.mkdir()
    body=group.code(full=True)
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
            c.stage.setdefault('suite_bindings',{})[package]=calls
            assert {'ks_len_parse','ks_len_route','ks_len_plain'} <= set(calls), calls
            print(package,result[package],calls,flush=True)
    return result

def skipped():
    import subprocess
    trace=work/'called'
    exe=c.target/'integrated/release/examples/lengths'
    shared={'ks_style_props_pixels','ks_style_props_set_resolved'}
    def invoke(skip):
        trace.write_text('')
        p=subprocess.run([exe],env=dict(os.environ,KS_TRACE_PATH=str(trace),KS_SKIP_K=skip),
                         cwd=work/'integrated',capture_output=True,timeout=60)
        return p,{v for v in trace.read_text().splitlines() if v in shared or v.startswith(('ks_len_','ks_pt_'))}
    positive,seen=invoke('')
    assert positive.returncode==0 and positive.stdout==(here/'vectors.txt').read_bytes()
    src=work/'integrated/kernel/style/src'
    source=''.join((src/p).read_text() for p in ('ln.rs','style/k_relative.rs','style/relative/k_wire.rs','style/metrics.rs','style/scale.rs','style/theme.rs','style/theme/typeface.rs'))
    required=set(re.findall(r'(?:k|laser_style)::(ks_\w+)\(',source))
    required.update(shared)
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
    import sample
    fixture=group.tests()+sample.extra()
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
    if slice_only: return
    generated.generated(c.cargo,ex,c.stage,env)
    generated.patches(c,env)
    c.stage=report['rung3']
    c.stage['stock']=suites('stock',None)
    c.stage['overlay']=suites('integrated',env)
    assert c.stage['stock']==c.stage['overlay']
    c.stage['skipped_calls']=skipped()
    c.stage=report['rung2']
    import faults
    c.stage.update(faults.verify(c,body,fixture))
    print(c.stage['passed'],len(c.stage['refused']),'faults refused',flush=True)
    import sweep_state, boundaries
    c.stage['boundary_tests']=boundaries.verify(c)
    c.stage['sweeps']=sweep_state.verify()
    print('sampled',c.stage['sweeps']['cases'],'mutations',flush=True)

def check():
    report['compiler_pin']=c.run('git','rev-parse','--verify',os.environ['K_PIN']+'^{commit}').strip()
    version=c.run(c.laser,'--version').strip()
    assert 'git='+report['compiler_pin'] in version,version
    report['compiler']=version
    c.stage['base']=snapshot.validate()
    if c.standalone: return library()
    if not (c.bench or slice_only):
        import linked
        c.stage['linked']=linked.verify(c)
        print('checked the shared API and joined production declarations',flush=True)
    report['rustc']=c.run('rustc','--version').strip()
    assert report['rustc'].split()[1]==os.environ['RUSTUP_TOOLCHAIN'] and report['rust_pin']
    ex=workspace('stock')
    example('stock',None)
    env=library()
    workspace('integrated')
    c.stage=report['rung3']
    example('integrated',env)
    if c.bench: return bench(env)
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
