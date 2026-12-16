"""Reproduce the group's evidence independently of the lead's aggregate ledger."""
from pathlib import Path
import os, sys, shutil, json, hashlib, re, subprocess

here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parents[1]/'oracle'))
import check as c
from focus import focus
from snapshot import validate
from run import code, tests
import overlay, observe, maths, faults

report=c.report
work=c.target/'properties'
c.work=work
abi=work/'abi'
work.mkdir(exist_ok=True,parents=True)

def build():
    report['compiler_pin']=c.run('git','rev-parse','--verify',os.environ['K_PIN']+'^{commit}').strip()
    c.stage['base']=validate()
    c.stage=report['rung1']
    c.stage['compiler_sha256']=hashlib.sha256(Path(c.laser).read_bytes()).hexdigest()
    # The group check is independent of other writers' in-progress ledgers.
    from groups import group_paths
    import csv
    with open('GROUPS.tsv') as stream:
        groups=list(csv.DictReader(stream,delimiter='\t'))
    assigned=next(g['paths'].split(',') for g in groups if g['group']=='properties_text')
    with (here.parent/'coverage.csv').open() as stream:
        assert sorted(assigned)==sorted(r['rust_path'] for r in csv.DictReader(stream))
    paths=[str(p.with_suffix('')) for g in groups for p in group_paths(Path(g['group']))]
    assembled=c.production(paths)
    c.declared(assembled)
    # Exercise exactly the declarations linked by the final style library.
    parts=c.source(['properties_text/'+p[:-5] for p in (here.parent/'SOURCES.txt').read_text().splitlines()])
    assert parts in assembled
    required=tests()+' ks_monospace_new '+Path('position_try.lsrk').read_text()
    body=focus(assembled,parts,required)
    c.declared(body)
    src=work/'style.lsrk'
    src.write_text(body)
    c.stage['sha256']=hashlib.sha256(body.encode()).hexdigest()
    if abi.exists():shutil.rmtree(abi)
    abi.mkdir()
    c.verify(src,'native64')
    c.stage=report['wasm32']
    c.verify(src,'wasm32')
    c.stage=report['rung1']
    c.run(c.laser,'build',src,'--release','--lean','--emit-abi',abi,'--static-lib',abi/'libstyle.a','--json')
    c.run(c.laser,'build',src,'--release','--lean','--target=wasm32','-o',work/'style.wasm','--json')
    print(c.stage['native64'],flush=True)
    return body

def bindings(trace):
    if trace:c.bypass.instrument(abi/'style.rs')
    c.run('rustc','-O','--edition=2021','--crate-name','laser_style','--crate-type','rlib',
          abi/'style.rs','-Lnative='+str(abi),'-lstatic=style','--out-dir',abi)
    flags=f'-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib'
    return dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)

def workspace(folder,integrated):
    path=work/folder
    if path.exists():shutil.rmtree(path)
    w=c.workspace(folder)
    crate=w/'kernel/style'
    ex=crate/'examples'
    ex.mkdir(exist_ok=True)
    with (crate/'Cargo.toml').open('a') as f:
        f.write('\n[dev-dependencies]\nlibm = "=0.2.16"\nserde = { version = "1.0", features = ["derive"] }\nserde_json = "1.0"\n')
    if integrated:
        overlay.apply(w)
        if c.bench:
            shutil.copy('oracle/adapter/position_try.rs',crate/'src/position_try.rs')
    observe.install(crate,integrated)
    shutil.copy(here/'examples.rs',ex/'properties_text.rs')
    shutil.copy(here/'reference.inc',ex/'properties_text_reference.inc')
    return w

def audit(env):
    # Check every binding used by the overlay, including those reached
    # by the examples but not by either unit suite.
    root=work/'integrated/kernel'
    text='\n'.join(p.read_text() for base in [root/'style/src',root/'schema/src']
                   for p in base.rglob('*.rs'))
    text+=(root/'schema/pt_build.rs').read_text()
    entries=set(re.findall(r'(?:k|laser_style)::(ks_\w+)\(',text))
    binary=c.target/'integrated/release/examples/properties_text'
    trace=work/'trace'
    def invoke(key):
        trace.unlink(missing_ok=True)
        p=subprocess.run([binary],cwd=work,capture_output=True,timeout=60,
                         env=dict(os.environ,KS_TRACE_PATH=str(trace),KS_SKIP_K=key))
        return set(trace.read_text().splitlines()),p
    seen,control=invoke('')
    assert entries and control.returncode==0 and entries==seen,(entries-seen,seen-entries)
    refused={}
    for key in sorted(entries):
        touched,p=invoke(key)
        assert key in touched and (p.returncode or p.stdout!=control.stdout),key
        refused[key]=dict(exit=p.returncode,output_changed=p.stdout!=control.stdout)
    return refused

def zero_probe(positive,env):
    binary=work/'zeros'
    c.run('rustc','-O',here/'zeros.rs','-o',binary)
    rows=[list(map(int,line.split())) for line in c.run(binary).splitlines()]
    assert len(rows)==4
    maxima=[row[3] for row in rows]
    def baseline(folder,flags):
        out=c.cargo(folder,'run','-p','exact-kernel-style','--example','properties_text','--','--zeros',env=flags)
        return list(map(int,out.splitlines()))
    assert maxima==baseline('stock',None)==baseline('integrated',env)
    c.stage['zero_pairs_min_max']=rows
    probe='\n@export_abi\nfn test_ks_pt_host_ties() -> bool:\n'
    for a,b,_,v in rows:
        probe+=f'\tif f32_to_bits(ks_pt_max(a: f32_from_bits({a}),b: f32_from_bits({b}),positiveTie: {str(positive).lower()}))!={v}: return false\n'
    return probe+'\treturn true\n'

def compare(body,stock,env):
    from run import reference
    from platform import machine
    c.stage=report['rung2']
    positive=machine() in ('aarch64','arm64')
    expected=reference(positive)
    def check_answers(data):
        if data!=expected:
            for i,(a,b) in enumerate(zip(data.splitlines(),expected.splitlines())):
                assert a==b,(i,a,b)
            raise AssertionError((len(data),len(expected)))
        return dict(count=len(data.splitlines()),sha256=hashlib.sha256(data.encode()).hexdigest())
    def example(folder,flags=None):
        return c.cargo(folder,'run','-p','exact-kernel-style','--example','properties_text',env=flags)
    c.stage['stock']=check_answers(example('stock'))
    src=work/'replay.lsrk'
    src.write_text(body+'\n'+tests()+zero_probe(positive,env))
    result=json.loads(c.run(c.laser,'test',src,'--json'))
    assert result['arms']==c.arms and result['passed'] and result['ok']
    c.stage.update(arms=c.arms,passed=result['passed'])
    print('replay',c.stage['passed'],flush=True)
    c.stage=report['wasm32']
    wasm=work/'replay.wasm'
    c.run(c.laser,'build',src,'--release','--lean','--target=wasm32','-o',wasm,'--json')
    c.stage['tests']=json.loads(c.run('node','oracle/wasm.mjs',wasm))
    assert len(c.stage['tests'])==result['passed']
    c.stage=report['rung3']
    c.stage['integrated']=check_answers(example('integrated',env))
    c.stage['skipped_calls']=audit(env)
    c.stage['files']=[line.split(',')[0] for line in (here.parent/'coverage.csv').read_text().splitlines()[1:] if line.split(',')[4]=='3']
    print('bindings',len(c.stage['skipped_calls']),flush=True)
    for folder,flags in [('stock',None),('integrated',env)]:
        trace=work/'suite_trace'
        trace.write_text('')
        if flags:flags=dict(flags,KS_TRACE_PATH=str(trace))
        samples={}
        for package in ('exact-kernel-style','exact-svg-file'):
            log=c.cargo(folder,'test','-p',package,env=flags)
            if flags:
                calls=set(trace.read_text().splitlines())
                c.stage.setdefault('package_bindings',{})[package]=sorted(calls)
                trace.write_text('')
            rows=re.findall(r'test result: ok\. (\d+) passed; 0 failed; 0 ignored; .*? 0 filtered out',log)
            assert len(rows)==log.count('test result:') and rows and sum(map(int,rows))
            samples[package]=sum(map(int,rows))
        c.stage[folder+'_suites']=samples
        print(folder,samples,flush=True)
    assert c.stage['stock_suites']==c.stage['integrated_suites']
    c.stage['suite_bindings']=sorted(set().union(*c.stage['package_bindings'].values()))
    assert c.stage['suite_bindings']
    c.stage=report['rung2']
    manifest=stock/'kernel/style/Cargo.toml'
    original=manifest.read_text()
    try:
        manifest.write_text(original.replace('[dependencies]','[dependencies]\nlibm = "=0.2.16"'))
        with maths.reference(stock):
            data,stats=example('stock').split('platform ')
            c.stage['libm']=check_answers(data)
            c.stage['platform']=maths.metrics(stats)
            maths.generated(c.cargo,stock/'kernel/style/examples',c.stage,env)
    finally:
        manifest.write_text(original)
    c.stage['refused']=faults.check(here,code(),tests(),c.run,c.laser,c.arms,work)
    from sweep import verify
    c.stage['sweeps']=verify(work)

def main():
    body=build()
    if c.standalone:return
    assert report['rust_pin'] and c.rust
    report['rustc']=c.run('rustc','--version').strip()
    assert report['rustc'].split()[1]==os.environ['RUSTUP_TOOLCHAIN']
    env=bindings(not c.bench)
    stock=workspace('stock',False)
    workspace('integrated',True)
    if c.bench:
        from bench import benchmark
        benchmark(work,c.cargo,env,report)
        return
    compare(body,stock,env)

if __name__=='__main__':
    try:main()
    except Exception as e:
        report['failures'].append(repr(e))
        raise
    finally:
        if not c.standalone:
            path=here.parent/('baseline.json' if c.bench else 'evidence.json')
            path.write_text(json.dumps(report,indent=2)+'\n')
