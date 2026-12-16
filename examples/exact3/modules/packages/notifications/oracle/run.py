"""Rebuild from the pinned sources. Only scratch copies are linked to the adapter."""
import fcntl
import os, platform, subprocess, sys, json, shlex, hashlib, tempfile
from workspace import Path, prepare, shutil, re

root = Path.cwd()
k_only=sys.argv[1:]==['k']
if not k_only:
    rust=Path(os.environ["RUST_TREE"]).resolve()
target=Path(os.environ.get("CARGO_TARGET_DIR") or tempfile.mkdtemp(prefix="exact3-modules-")).resolve()
os.environ.setdefault("LASER_CACHE_DIR",str(target/'laser-cache'))
Path(os.environ['LASER_CACHE_DIR']).mkdir(exist_ok=True,parents=True)
os.environ["CARGO_TARGET_DIR"]=str(target)
scratch=target/'exact3-modules'
scratch.mkdir(exist_ok=True, parents=True)
lease = (scratch / 'modules.lock').open('a')
fcntl.flock(lease, fcntl.LOCK_EX)
d = scratch / root.name
d.mkdir(exist_ok=True)
tools = d / 'bin'
tools.mkdir(exist_ok=True)
# Xcode SDK arm64e.x1 stubs require Apple's linker on this machine.
if sys.platform=='darwin':
    clang=tools/'clang'
    search=os.pathsep.join(x for x in os.environ["PATH"].split(os.pathsep) if Path(x).resolve()!=tools)
    compiler=shutil.which("clang",path=search)
    assert compiler, "clang is required"
    clang.write_text(f"""#!{sys.executable}
import os,sys
os.execv({compiler!r},[{compiler!r}]+[a for a in sys.argv[1:] if a!='-fuse-ld=lld'])
""")
    clang.chmod(0o755)
os.environ['TMPDIR']=str(d)
os.environ['PATH'] = f'{tools}:' + os.environ['PATH']
laser = shutil.which(os.environ['LASER'])
if not laser:
    raise RuntimeError("LASER must name an executable")
laser = str(Path(laser).absolute())
work = scratch / 'reference'
rel=Path(Path('coverage.csv').read_text().splitlines()[1].split(',')[0]).parents[1]
crate=work/rel
name=('exact-pkg-' if rel.parent.name=='packages' else 'exact-module-')+root.name
oracle=root/'oracle'
def pin(filename, key):
    if key in os.environ:
        return os.environ[key]
    if 'KPORT' in os.environ:
        file=Path(os.environ['KPORT'])/filename
        if file.is_file():
            return file.read_text().strip()
    return os.environ[key]

def identity():
    version=subprocess.check_output([laser,'--version'],text=True).strip()
    revision=re.search(r'\bgit=([0-9a-f]{40})\b',version)
    expected=pin('compiler-pin','K_PIN')
    if not revision or revision[1]!=expected:
        raise RuntimeError(f'compiler pin mismatch: expected {expected}, got {version}')
    return dict(compiler_pin=revision[1],compiler_version=version,
                compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest())


compiler=identity()
from inputs import verify_inputs
report=dict(compiler,host=platform.platform(),replay_inputs_sha256=verify_inputs(compiler['compiler_pin']))


def verify_identity():
    if verify_inputs(compiler['compiler_pin']) != report['replay_inputs_sha256']:
        raise RuntimeError('inputs changed during this run')
    if compiler!=identity():
        raise RuntimeError('compiler changed during this run')


commands = report['setup'] = []
bench = sys.argv[1:] == ['bench']
evidence = d/'evidence.json'


def run(*args,cwd=d,mutant=False):
    commands.append(shlex.join([str(a) for a in args]).replace(str(scratch),'$SCRATCH').replace(laser,'$LASER').replace(str(root),'$CRATE'))
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True)
    if args[:2] == (laser, 'test'):
        result = json.loads(p.stdout)
        assert result['test_report_version']==2 and result['entry_errors']==0, p.stdout[-900:]
        entry, = result['entries']
        assert Path(entry['path'])==args[2] and entry['status']=='complete'
        assert len(entry['tests'])==count
        assert all(t['status'] in ('passed','failed') for t in entry['tests'])
        assert result['failed']==sum(t['status']=='failed' for t in entry['tests'])
    if mutant and args[0]=='node':
        failure=re.search(r'Error: laser_(test_\w+) status=\d+ result=\d+', p.stderr)
        if p.returncode and failure and failure[1] in test_names:
            return failure[1]
        return None
    if mutant:
        if p.returncode==1 and not result['ok'] and result['failed']:
            return p.stdout
    elif p.returncode == 0:
        return p.stdout
    raise RuntimeError(commands[-1]+'\n'+p.stderr[-3500:]+p.stdout[-2000:])


def canonical(s):
    return s.expandtabs(2).strip()+'\n'


def sha(s):
    return hashlib.sha256(s.encode()).hexdigest()


def proof(target):
    raw = json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
    assert raw['ok'] and raw['lean_certify_ok']
    a=raw['lean_approved_sites']
    return dict(approved=a,residual=raw['lean_total_sites']-a)


def cargo(*args,tree=work):
    return run('cargo',args[0],'--offline','--locked',*args[1:],cwd=tree)


def build():
    run(laser,'build',src,'--target=native64','--lean','--release','--emit-abi',d,'--static-lib',d/'libport.a')


report['base']=(root/'vendor/base/SNAPSHOT').read_text().strip()
from replay import joined
body = joined()
src = d/'port.lsrk'
src.write_text(body)
if k_only:
    build()
    run(laser,'build',src,'--target=wasm32','--lean','--release','-o','port.wasm',
        '--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576')
    verify_identity()
    print(name, report['compiler_pin'], sha(body), 'native64 and wasm32 built', flush=True)
    sys.exit(0)

report['rust_pin']=pin('exact3-pin','EXACT3_PIN')
report['rustc']=run('rustc','--version').strip()
assert report['rustc'].startswith('rustc 1.100.1 '),report['rustc']
prepare(rust,work,run)
examples = crate/'examples'
examples.mkdir(exist_ok=True)
if not bench:

    for item in oracle.glob('*.rs'):
        if item.name not in ('bench.rs','boundary.rs','compare.rs'): shutil.copyfile(item,examples/item.name)
    if (oracle/'harvest.py').exists():
        from harvest import harvest
        harvest(crate,examples)
    vectors = canonical(cargo('run','--quiet','-p',name,'--example','vectors'))
    (d/'vectors.txt').write_text(vectors)
    assert (oracle/'vectors.txt').read_text()==vectors, f'Rust vectors changed. Compare {d}/vectors.txt with oracle/vectors.txt'
    differential=vectors.count('pub fn test_')
    vectors+=canonical((oracle/'private.lsrk').read_text())
    count = vectors.count('pub fn test_')
    assert count>0
    symbols=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',body)
    assert len(symbols)==len(set(symbols))
    report['source_sha256'] = sha(body)
    two = report['rung2'] = dict(vectors=differential,private=count-differential,sha256=sha(vectors),commands=[],refused=[])
    commands = two['commands']
    test = d/'replay.lsrk'
    test.write_text(body+'\n'+vectors)
    verdict=json.loads(run(laser,'test',test,'--json'))
    assert verdict['ok'] and verdict['passed']==count
    assert set(verdict['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    two.update(arms=verdict['arms'],passed=count)
    print(name,'three arms',count,flush=True)
    test_names={t['name'] for t in verdict['entries'][0]['tests']}
    two['witnesses']=[]
    def wasm_trial(path, fault):
        run(laser,'build',path,'--target=wasm32','--release','-o','trial.wasm',
            '--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576')
        return run('node',oracle/'wasm.js','trial.wasm',mutant=fault)
    assert int(wasm_trial(test,False).split()[-1])==count
    for line in (oracle/'mutations').read_text().splitlines():
        old,new = line.split('|')
        assert old in body,old
        m=d/'mutant.lsrk'
        m.write_text(body.replace(old,new,1)+'\n'+vectors)
        witness=wasm_trial(m,True)
        if witness:
            two['witnesses'].append(['wasm32',witness])
        else:
            result=json.loads(run(laser,'test',m,'--json',mutant=True))
            two['witnesses'].append(['laser test',next(t['name'] for t in result['entries'][0]['tests'] if t['status']=='failed')])
        two['refused'].append(line)
    assert two['refused']
    one = report['rung1'] = dict(commands=[])
    commands = one['commands']
    one['native64']=proof('native64')
    build()
    one['wasm32']=proof('wasm32')
    run(laser,'build',test,'--target=wasm32','--lean','--release','-o','replay.wasm','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576')
    wasm=run('node',oracle/'wasm.js','replay.wasm')
    assert int(wasm.split()[-1])==count
    one['wasm_tests']=count
    print('Lean',one['native64'],'Wasm',count,'mutations',len(two['refused']),flush=True)
    verify_identity()


def integrate():
    global commands
    info=report['rung3']=dict(commands=[])
    commands=info['commands']
    source=crate/'src'
    link=crate/'build.rs'
    assert not link.exists() and not source.is_symlink()
    info['platform_skips']=[]
    if sys.platform!='darwin' and root.name=='notifications':
        info['platform_skips']=['swift_tests.rs','swift_adapter_typechecks_against_generated_stub']
    info['tests']={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in source.glob('*tests.rs')}
    assert all((rust/rel/'src'/p).read_bytes()==(source/p).read_bytes() for p in info['tests'])
    files=list((oracle/'adapter').glob('*.rs'))
    info['adapter']={p.name:sha(p.read_text()) for p in sorted(files)}
    try:
        for p in files:
            assert 'tests' not in p.name
            shutil.copyfile(p,source/p.name)
        shutil.copyfile(d/'port.rs',source/'k.rs')
        link.write_text('fn main(){println!("cargo:rustc-link-search=native='+str(d)+'");println!("cargo:rustc-link-lib=static=port");}\n')
        dependent={'receipts':'exact-pkg-notifications','doubles':'exact-pkg-oauth'}.get(root.name,'exact-module-registry')
        from probe import generated, bypass
        if (oracle/'compare.rs').exists():
            generated(crate,work,rust,rel,name,oracle,cargo,run,info)
        for key,pkg in [('crate',name),('dependent',dependent)]:
            result=cargo('test','--lib','-p',pkg)
            info[key]=re.findall(r'test (\S+) \.\.\. ok',result)
            info[key+'_passed']=len(info[key])
            info[key+'_ignored']=re.findall(r'test (\S+) \.\.\. ignored',result)
            assert len(info[key])==int(re.search(r'test result: ok. (\d+) passed',result)[1])>0
            print(pkg,len(info[key]),'passed',len(info[key+'_ignored']),'ignored')
        if sys.argv[1:]==['swift']:
            result=cargo('test','--lib','-p',name,'--','--ignored','--test-threads=1')
            info['swift']=re.findall(r'test (\S+) \.\.\. ok',result)
            print('Swift probes',len(info['swift']))
            assert len(info['swift'])==len(info['crate_ignored'])
        bypass(crate,work,name,files,cargo,info)
    finally:
        for p in files:
            original=rust/rel/'src'/p.name
            if original.exists(): shutil.copyfile(original,source/p.name)
            else: (source/p.name).unlink(missing_ok=True)
        (source/'k.rs').unlink(missing_ok=True)
        link.unlink(missing_ok=True)
    verify_identity()
    evidence.write_text(json.dumps(report,indent=2)+'\n')
    print('Evidence', evidence, flush=True)


if not bench and (oracle/'adapter/lib.rs').exists():
    integrate()


def measure():
    import statistics
    build()
    example=examples/'baseline.rs'
    shutil.copyfile(d/'port.rs',examples/'bindings.rs')
    example.write_text('#[path="bindings.rs"] mod k;\n'+(oracle/'bench.rs').read_text()+'''
fn main(){
    use std::{hint::black_box,time::Instant};
    assert_eq!(once(true),once(false));
    let k=std::env::args().nth(1).unwrap()=="k";
    let t=Instant::now();
    for _ in 0..ROUNDS { black_box(once(black_box(k))); }
    println!("{}",t.elapsed().as_nanos());
}''')
    cargo('rustc','--release','-p',name,'--example','baseline','--','-Lnative='+str(d),'-lstatic=port')
    exe=target/'release/examples/baseline'
    def sample(arm):
        # wait4 reports this invocation only. Darwin reports bytes and Linux KiB.
        with subprocess.Popen([exe,arm],stdout=subprocess.PIPE,text=True) as process:
            elapsed=process.stdout.read()
            _,status,usage=os.wait4(process.pid,0)
            process.returncode=os.waitstatus_to_exitcode(status)
            if process.returncode:
                raise subprocess.CalledProcessError(process.returncode,process.args)
        return [int(elapsed), usage.ru_maxrss * (1 if sys.platform=='darwin' else 1024)]
    sample('k')
    sample('rust')
    pairs=[{arm:sample(arm) for arm in (['k','rust'] if i%2 else ['rust','k'])} for i in range(7)]
    verify_identity()
    result=dict(compiler,rustc=report["rustc"],workload=Path('oracle/workload').read_text().strip(),units=['elapsed_ns','peak_process_rss_bytes'],pairs=pairs,
                medians={a:[statistics.median(p[a][i] for p in pairs) for i in range(2)] for a in ('rust','k')})
    print('Baseline',d/'baseline.json',flush=True)
    print(json.dumps(result,indent=2))
    (d/'baseline.json').write_text(json.dumps(result,indent=2)+'\n')
if bench: measure()
