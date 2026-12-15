"""Rebuild from the pinned sources. Only scratch copies are linked to the adapter."""
import fcntl
import os, platform, subprocess, sys, json, shlex, hashlib
from workspace import Path, prepare, shutil, re

root = Path.cwd()
lane = Path(os.environ['LANE_ROOT'])
scratch = lane / 'scratch'
# The Cargo overlay and target directory are shared by the three checkouts.
lease = (scratch / 'modules.lock').open('a')
fcntl.flock(lease, fcntl.LOCK_EX)
d = scratch / root.name
d.mkdir(exist_ok=True)
tools = scratch / 'bin'
tools.mkdir(exist_ok=True)
if not (tools / 'ar').exists():
    (tools / 'ar').symlink_to(shutil.which('llvm-ar'))
os.environ['PATH'] = f'{tools}:/opt/homebrew/opt/llvm@22/bin:' + os.environ['PATH']
laser = os.environ['LASER']
work = scratch / 'reference'
name = 'exact-' + root.name
crate = work / 'modules' / root.name
oracle = root / 'oracle'
pin = Path(os.environ['KPORT'])
report = dict(rust_pin=(pin/'exact3-pin').read_text().strip(),
              compiler_pin=(pin/'compiler-pin').read_text().strip(),host=platform.platform())
commands = report['setup'] = []
bench = sys.argv[1:] == ['bench']
evidence = Path('evidence.json')


def run(*args,cwd=d,mutant=False):
    commands.append(shlex.join([str(a) for a in args]).replace(str(scratch),'$LANE_ROOT/scratch').replace(laser,'$LASER'))
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True)
    if mutant:
        if p.returncode and json.loads(p.stdout)['failed']:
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


prepare(lane/'rust',work,run)
sources = Path('oracle/order').read_text().splitlines()
body = '\n'.join(canonical(Path(p).read_text()) for p in sources)
src = d/'port.lsrk'
src.write_text(body)
examples = crate/'examples'
examples.mkdir(exist_ok=True)
if not bench:
    evidence.unlink(missing_ok=True)
    for fixture in ["rsa.der","pkcs.sig","pss.sig"]:
        shutil.copyfile(oracle/fixture,examples/fixture)
    shutil.copyfile(oracle/'vectors.rs',examples/'vectors.rs')
    vectors = canonical(cargo('run','--quiet','-p',name,'--example','vectors'))
    (oracle/'vectors.txt').write_text(vectors)
    count = vectors.count('pub fn test_')
    assert count>0
    report['source_sha256'] = sha(body)
    two = report['rung2'] = dict(vectors=count,sha256=sha(vectors),commands=[],refused=[])
    commands = two['commands']
    test = d/'replay.lsrk'
    test.write_text(body+'\n'+vectors)
    verdict=json.loads(run(laser,'test',test,'--json'))
    assert verdict['ok'] and verdict['passed']==count
    assert set(verdict['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    two.update(arms=verdict['arms'],passed=count)
    print(name,'three arms',count,flush=True)
    for line in (oracle/'mutations').read_text().splitlines():
        old,new,selector = line.split('|')
        chosen=[v for v in vectors.split('@export_abi') if 'fn test_sc_'+selector+'(' in v]
        assert len(chosen)==1,selector
        assert old in body,old
        m=d/'mutant.lsrk'
        m.write_text(body.replace(old,new,1)+'\n@export_abi'+chosen[0])
        run(laser,'test',m,'--json',mutant=True)
        two['refused'].append(line)
    assert two['refused']
    one = report['rung1'] = dict(commands=[])
    commands = one['commands']
    one['native64']=proof('native64')
    build()
    one['wasm32']=proof('wasm32')
    run(laser,'build',test,'--target=wasm32','--lean','--release','-o','replay.wasm')
    wasm=run('node',oracle/'wasm.js','replay.wasm')
    assert int(wasm.split()[-1])==count
    one['wasm_tests']=count
    print('Lean',one['native64'],'Wasm',count,'mutations',len(two['refused']),flush=True)
    evidence.write_text(json.dumps(report,indent=2)+'\n')


def integrate():
    global commands
    info=report['rung3']=dict(commands=[])
    commands=info['commands']
    # No reference implementation or enabled fallback in the overlaid crate.
    source=crate/'src'
    original=source/'lib.rs'
    k=source/'k.rs'
    link=crate/'build.rs'
    tests=(lane/'rust/modules'/root.name/'src/tests.rs').read_bytes()
    assert tests==(source/'tests.rs').read_bytes()
    info['adapter_sha256']=sha((oracle/'adapter/lib.rs').read_text())
    info['dependent_tests_sha256']=hashlib.sha256((work/'modules/registry/src/tests.rs').read_bytes()).hexdigest()
    info['tests_sha256']=hashlib.sha256(tests).hexdigest()
    try:
        shutil.copyfile(oracle/'adapter/lib.rs',original)
        shutil.copyfile(d/'port.rs',k)
        assert (source/'tests.rs').read_bytes()==tests
        link.write_text('fn main(){println!("cargo:rustc-link-search=native='+str(d)+'");println!("cargo:rustc-link-lib=static=port");}\n')
        for key,pkg in [('crate',name),('dependent','exact-module-registry')]:
            result=cargo('test','--lib','-p',pkg)
            print(result,flush=True)
            info[key]=re.findall(r'test (\S+) \.\.\. ok',result)
            info[key+'_passed']=len(info[key])
            assert len(info[key])==int(re.search(r'test result: ok. (\d+) passed',result)[1])>0
    finally:
        shutil.copyfile(lane/'rust/modules'/root.name/'src/lib.rs',original)
        k.unlink(missing_ok=True)
        link.unlink(missing_ok=True)
    evidence.write_text(json.dumps(report,indent=2)+'\n')


if not bench and (oracle/'adapter/lib.rs').exists():
    integrate()


def measure():
    import statistics
    build()
    example=examples/'baseline.rs'
    example.write_text('#[path="'+str(d/'port.rs')+'"] mod k;\n'+(oracle/'bench.rs').read_text()+'''
fn main(){
    use std::{hint::black_box,time::Instant};
    assert_eq!(once(true),once(false));
    let k=std::env::args().nth(1).unwrap()=="k";
    let t=Instant::now();
    for _ in 0..ROUNDS { black_box(once(black_box(k))); }
    println!("{}",t.elapsed().as_nanos());
}''')
    cargo('rustc','--release','-p',name,'--example','baseline','--','-Lnative='+str(d),'-lstatic=port')
    exe=Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/baseline'
    def sample(arm):
        out=subprocess.run(['/usr/bin/time','-l',exe,arm],text=True,capture_output=True,check=True)
        return [int(out.stdout),int(re.search(r'(\d+)\s+maximum resident set size',out.stderr)[1])]
    sample('k')
    sample('rust')
    pairs=[{arm:sample(arm) for arm in (['k','rust'] if i%2 else ['rust','k'])} for i in range(7)]
    result=dict(workload=root.name,units=['elapsed_ns','peak_process_rss_bytes'],pairs=pairs,
                medians={a:[statistics.median(p[a][i] for p in pairs) for i in range(2)] for a in ('rust','k')})
    print(json.dumps(result,indent=2))
    (oracle/'baseline.json').write_text(json.dumps(result,indent=2)+'\n')
if bench: measure()
