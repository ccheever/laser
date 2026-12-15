"""Build an isolated Cargo workspace and replay the same K sources on every arm."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
oracle = root/'oracle'
rust = Path(os.environ['RUST_TREE']).resolve()
d = Path(os.environ['TMPDIR']).resolve()
tree = d/'reference'
crate = tree/'modules/packages/webview'
pkg = 'exact-pkg-webview'
laser = os.environ['LASER']
src = d/'wv.lsrk'
bench = sys.argv[1:] == ['bench']
if bench:
    d = d/'timing'
    d.mkdir(exist_ok=True)
    tree = d/'reference'
    crate = tree/'modules/packages/webview'
    src = d/'wv.lsrk'
commands = []
report = dict(rust_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
              compiler_pin='dc92ac9bdf9c69cb80b57c2959c232341494323a',
              host=platform.platform(),setup=commands)
if not shutil.which('wasm-ld'):
    sysroot = subprocess.check_output(['rustc','--print','sysroot'],text=True).strip()
    lld = next(Path(sysroot).glob('lib/rustlib/*/bin/rust-lld'))
    major = re.search(r'version (\d+)',subprocess.check_output(['clang','--version'],text=True))[1]
    for name in ('wasm-ld','wasm-ld-'+major):
        (d/name).unlink(missing_ok=True)
        (d/name).symlink_to(lld)
    os.environ['PATH'] = str(d)+':'+os.environ['PATH']

def run(*args,cwd=d,mutant=False):
    cmd = shlex.join(map(str,args)).replace(laser,'$LASER').replace(str(d),'$TMPDIR').replace(str(root),'.')
    commands.append(cmd)
    p = subprocess.run(args,cwd=cwd,capture_output=True,text=True)
    if mutant:
        if p.returncode and json.loads(p.stdout)['failed']:
            return p.stdout
    elif not p.returncode:
        return p.stdout
    raise RuntimeError(cmd+'\n'+p.stderr[-3000:]+p.stdout[-3000:])

def cargo(action,*args):
    return run('cargo',action,'--offline','--locked',*args,cwd=tree)

def sha(data):
    return hashlib.sha256(data).hexdigest()

def proof(target):
    r = json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
    assert r['ok'] and r['lean_certify_ok']
    a = r['lean_approved_sites']
    return dict(approved=a,residual=r['lean_total_sites']-a)

def build():
    run(laser,'build',src,'--target=native64','--lean','--release','--emit-abi',d,'--static-lib',d/'libwv.a')

body = '\n'.join(Path(p).read_text().expandtabs(2) for p in (oracle/'order').read_text().splitlines())
src.write_text(body)
report['source_sha256'] = sha(body.encode())
if tree.exists():
    shutil.rmtree(tree)
shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
examples = crate/'examples'
examples.mkdir(exist_ok=True)
if not bench:
    shutil.copyfile(oracle/'vectors.rs',examples/'vectors.rs')
    vectors = cargo('run','--quiet','-p',pkg,'--example','vectors').expandtabs(2)
    (oracle/'vectors.txt').write_text(vectors)
    count = vectors.count('pub fn test_')
    two = report['rung2'] = dict(vectors=count,sha256=sha(vectors.encode()),commands=[],refused=[])
    commands = two['commands']
    private=(oracle/'private.lsrk').read_text().expandtabs(2)
    two['private']=private.count('pub fn test_')
    count+=two['private']
    vectors+='\n'+private
    test = d/'replay.lsrk'
    test.write_text(body+'\n'+vectors)
    verdict = json.loads(run(laser,'test',test,'--json'))
    assert verdict['ok'] and verdict['passed']==count>0
    assert set(verdict['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    two.update(arms=verdict['arms'],passed=count)
    print(pkg,'three arms',count,flush=True)
    from mutate import copies
    seeds=(oracle/'mutations').read_text().splitlines()
    mutant=d/'mutant.lsrk'
    mutant.write_text(copies(body,vectors,seeds))
    fail=json.loads(run(laser,'test',mutant,'--json',mutant=True))
    if fail['failed']!=len(seeds) or fail['passed']:
        p=subprocess.run([laser,'test',mutant],cwd=d,capture_output=True,text=True)
        found=set(map(int,re.findall(r'FAIL test_seed_(\\d+)',p.stdout+p.stderr)))
        raise RuntimeError('Survived: '+repr([s for i,s in enumerate(seeds) if i not in found]))
    two['refused']=seeds
    one = report['rung1'] = dict(commands=[])
    commands = one['commands']
    one['native64']=proof('native64')
    build()
    one['wasm32']=proof('wasm32')
    run(laser,'build',test,'--target=wasm32','--lean','--release','-o','replay.wasm')
    one['wasm_tests']=int(run('node',oracle/'wasm.js','replay.wasm').split()[-1])
    assert one['wasm_tests']==count
    print('Lean',one['native64'],'Wasm',count,'mutations',len(two['refused']),flush=True)
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')

if bench:
    import statistics
    build()
    shutil.copyfile(oracle/'bench.rs',examples/'baseline.rs')
    shutil.copyfile(d/'wv.rs',examples/'k.rs')
    cargo('rustc','--release','-p',pkg,'--example','baseline','--','-Lnative='+str(d),'-lstatic=wv')
    exe=Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/baseline'
    def sample(arm):
        p=subprocess.run(['/usr/bin/time','-f','%M',exe,arm],text=True,capture_output=True,check=True)
        return [int(p.stdout),int(p.stderr)*1024]
    sample('rust')
    sample('k')
    pairs=[{a:sample(a) for a in (['rust','k'] if i%2 else ['k','rust'])} for i in range(7)]
    stats=dict(workload='ios-subresource',batches=100000,units=['elapsed_ns','peak_process_rss_bytes'],
               pairs=pairs,medians={a:[statistics.median(p[a][i] for p in pairs) for i in range(2)] for a in ('rust','k')})
    print(json.dumps(stats,indent=2))
    (oracle/'baseline.json').write_text(json.dumps(stats,indent=2)+'\n')
