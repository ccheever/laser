"""Focused build using the exact same group inputs, lockfile and overlay as style."""
import sys, os, re, json, shutil, hashlib, subprocess
from pathlib import Path
import run as group
import check as c, bypass, snapshot
import maths
from overlay import apply

here = group.here
report = c.report
work, abi, laser, run = c.work, c.abi, c.laser, c.run
def workspace(name):
    dest = c.workspace(name)
    root = dest/'kernel/style'
    ex = root/'examples'
    ex.mkdir(exist_ok=True)
    with (root/'Cargo.toml').open('a') as f:
        f.write('\n[dev-dependencies]\nlibm = "=0.2.16"\nserde = { version = "1.0", features = ["derive"] }\nserde_json = "1.0"\n')
    return dest

def example(dest):
    root = dest/'kernel/style'
    ex = root/'examples'
    for name,target in [('examples.rs','gradients.rs'),('reference.inc','gradients_reference.inc'),('cases.txt','gradients_cases.inc')]:
        shutil.copy(here/name,ex/target)
    with (root/'src/style.rs').open('a') as f:
        f.write('\n'+(here/'access.rs').read_text())
    return ex

def answers(folder,env=None):
    text = c.cargo(folder,'run','-p','exact-kernel-style','--example','gradients',env=env)
    if folder=='stock':
        text,stats=text.split('platform ')
        c.stage['platform']=maths.metrics(stats)
    (work/(folder+'.txt')).write_text(text)
    expected=(here/'vectors.txt').read_text()
    if text!=expected:
        for i,(a,b) in enumerate(zip(text.splitlines(),expected.splitlines())):
            assert a==b,(i,a[:300],b[:300])
        raise AssertionError((len(text),len(expected)))
    c.stage[folder+'_vectors']=dict(count=len(text.splitlines()),sha256=hashlib.sha256(text.encode()).hexdigest())
    print(folder,len(text.splitlines()),'matched',flush=True)

def suites(name,env=None):
    for pkg in ['exact-kernel-style','exact-svg-file']:
        options=env
        if env:
            trace=work/('trace_'+pkg)
            trace.write_text('')
            options=dict(env,KS_TRACE_PATH=str(trace))
        log=c.cargo(name,'test','-p',pkg,env=options)
        if env:
            called=sorted(set(trace.read_text().splitlines()))
            c.stage.setdefault('suite_bindings',{})[pkg]=called
            if pkg=='exact-kernel-style': assert 'ks_grad_pixels' in called
        rows=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; .*? (\d+) filtered out',log)
        assert rows and all(a==b==d=='0' for _,a,b,d in rows),log
        n=sum(int(x) for x,*_ in rows)
        assert n
        c.stage.setdefault(name,{})[pkg]=n
        print(name,pkg,n,flush=True)

def controls(env):
    exe=c.target/'integrated/release/examples/gradients'
    trace=work/'called'
    trace.write_text('')
    control=run(exe,env=dict(env,KS_TRACE_PATH=str(trace)))
    calls=set(trace.read_text().splitlines())
    needed=set(re.findall(r'k::(ks_\w+)\(', '\n'.join(x.read_text() for x in here.rglob('*.rs') if x.stem not in ['examples','grammar','access','math','bench'])))
    assert calls and needed<=calls,needed-calls
    assert control==(here/'vectors.txt').read_text()
    c.stage.update(bindings=sorted(calls),adapter_entries=sorted(needed))
    for mode,field in [('KS_SKIP_K','refused'),('KS_REPLACE_K','replaced')]:
        refused=[]
        for key in sorted(calls):
            outcome=subprocess.run([exe],env=dict(os.environ,**env,**{mode:key}),capture_output=True,timeout=60)
            if outcome.returncode or outcome.stdout!=control.encode(): refused.append(key)
        c.stage[field]=refused
        c.stage[field+'_command']=mode+'=<binding> $CARGO_TARGET_DIR/integrated/release/examples/gradients'
        print(mode,len(refused),'of',len(calls),flush=True)
        assert set(refused)==calls,calls-set(refused)

def instrument(path):
    bypass.instrument(path)
    # Execute K normally, preserving edits, then substitute its return.
    def replace(m):
        return m[1]+"""
    static REPLACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *REPLACE.get_or_init(|| std::env::var("KS_REPLACE_K").as_deref()==Ok("%s")) {
        return Ok(Default::default());
    }
    Ok(out_ret)""" % m[2]
    text,n=re.subn(r'(?ms)(^pub fn (ks_\w+)\([^\n]*?\{\n(?:(?!^}).)*?LaserError::from_status\(st\)\?;)\s*Ok\(out_ret\)',replace,path.read_text())
    assert n
    path.write_text(text)

def check():
    if work.exists(): shutil.rmtree(work)
    abi.mkdir(parents=True)
    c.stage['base']=snapshot.validate()
    report['compiler_sha256']=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    report['compiler_pin']=os.environ['K_PIN']
    if c.standalone:
        report['rustc']='unused'
    else:
        report['rustc']=run('rustc','--version').strip()
        assert report['rustc'].split()[1]==os.environ['RUSTUP_TOOLCHAIN'] and report['rust_pin']
    import linked
    body=linked.link(group.tests(),work/'api.lsrk')
    c.stage['modules']=linked.modules
    c.stage['api_sha256']=hashlib.sha256((work/'api.lsrk').read_bytes()).hexdigest()
    if not c.bench:
        probe=work/'imports.lsrk'
        shutil.copy(here/'imports.lsrk',probe)
        if c.standalone:
            assert json.loads(run(laser,'check',probe,'--json'))['ok']
        else:
            imports=json.loads(run(laser,'test',probe,'--json'))
            assert imports['arms']==c.arms and imports['passed']
            c.stage['import_tests']=imports['passed']
    src=work/'style.lsrk'
    src.write_text(body)
    c.stage=report['rung1']
    c.stage['sha256']=hashlib.sha256(body.encode()).hexdigest()
    for arch in ['native64','wasm32']: c.verify(src,arch)
    run(laser,'build',src,'--release','--lean','--emit-abi',abi,'--static-lib',abi/'libstyle.a','--json')
    run(laser,'build',src,'--release','--lean','--target=wasm32','-o',work/'style.wasm','--json')
    if c.standalone: return
    if not c.bench: instrument(abi/'style.rs')
    run('rustc','-O','--edition=2021','--crate-name','laser_style','--crate-type','rlib',abi/'style.rs',
        '-Lnative='+str(abi),'-lstatic=style','--out-dir',abi)
    flags=f'-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib'
    env=dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)
    stock=workspace('stock')
    integrated=workspace('integrated')
    apply(integrated)
    tests=Path('kernel/style/src/gradient/tests.rs')
    assert (integrated/tests).read_bytes()==(c.rust/tests).read_bytes()
    c.stage['tests_sha256']=hashlib.sha256((c.rust/tests).read_bytes()).hexdigest()
    example(integrated)
    if c.bench:
        from timing import measure
        return measure(c,env)
    c.stage=report['rung3']
    suites('stock')
    c.stage=report['rung2']
    ex=example(stock)
    manifest=stock/'kernel/style/Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[dependencies]','[dependencies]\nlibm = "=0.2.16"'))
    with maths.reference(stock):
        answers('stock')
        maths.generated(c.cargo,ex,c.stage,env)
    fixture=group.tests()
    replay=work/'replay.lsrk'
    replay.write_text(body+fixture)
    result=json.loads(run(laser,'test',replay,'--json'))
    assert result['arms']==c.arms and result['passed']
    c.stage.update(arms=c.arms,passed=result['passed'])
    c.stage=report['wasm32']
    wasm=work/'replay.wasm'
    proof=json.loads(run(laser,'build',replay,'--release','--lean','--target=wasm32','-o',wasm,'--json'))
    c.stage.update(approved=proof['lean_approved'],residual=proof['lean_total']-proof['lean_approved'])
    c.stage['tests']=json.loads(run('node','oracle/wasm.mjs',wasm))
    assert len(c.stage['tests'])==result['passed']
    c.stage=report['rung3']
    suites('integrated',env)
    assert c.stage['stock']==c.stage['integrated']
    answers('integrated',env)
    controls(env)
    c.stage=report['rung2']
    import sweep, audit
    c.stage['faults']=sweep.manual(c)
    import guards
    c.stage['guard_faults']=guards.check(c,body)
    c.stage['sweeps']=audit.collect(report['compiler_pin'],guards=c.stage['guard_faults'])
    c.stage['fault_command']='$LASER test <focused-control-or-fault>.lsrk --json'
    report['gradient_rung3']=True

try:
    check()
except Exception as error:
    report['failures'].append(str(error).replace(str(c.target),'$CARGO_TARGET_DIR'))
    raise
finally:
    if not c.standalone:
        (c.target/('baseline.json' if c.bench else 'evidence.json')).write_text(json.dumps(report,indent=2)+'\n')
