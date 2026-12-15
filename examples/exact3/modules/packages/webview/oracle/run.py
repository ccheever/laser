"""Build an isolated Cargo workspace and replay the same K sources on every arm."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
oracle = root/'oracle'
d = Path(os.environ['TMPDIR']).resolve()
pkg = 'exact-pkg-webview'
laser = str(Path(shutil.which(os.environ['LASER'])).resolve())
bench = sys.argv[1:] == ['bench']
only_k = sys.argv[1:] == ['k']
if bench or only_k:
    d = d/('timing' if bench else 'standalone')
    d.mkdir(exist_ok=True)
tree = d/'reference'
crate = tree/'modules/packages/webview'
src = d/'wv.lsrk'
commands = []


def revision(directory, env, pinfile):
    if os.environ.get(env):
        return os.environ[env]
    # A packaged binary or source snapshot may omit the Git checkout.
    for parent in (directory, *directory.parents):
        if (parent/'.git').exists():
            return subprocess.check_output(
                ['git', '-C', directory, 'rev-parse', 'HEAD'], text=True).strip()
    return (Path(os.environ['KPORT'])/pinfile).read_text().strip()


report = dict(compiler_pin=os.environ.get('K_PIN') or revision(Path(laser).parent, 'LASER_PIN', 'compiler-pin'),
              compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
              host=platform.platform(), setup=commands)
if not only_k:
    rust = Path(os.environ['RUST_TREE']).resolve()
    report['rust_pin'] = revision(rust, 'EXACT3_PIN', 'exact3-pin')
    report['rustc'] = subprocess.check_output(['rustc', '--version'], text=True).strip()
    assert report['rustc'].startswith('rustc 1.100.1 ')
print('Laser', report['compiler_pin'], report.get('rustc', 'K standalone'), flush=True)
if not shutil.which('wasm-ld'):
    sysroot = subprocess.check_output(['rustc','--print','sysroot'],text=True).strip()
    lld = next(Path(sysroot).glob('lib/rustlib/*/bin/rust-lld'))
    major = re.search(r'version (\d+)',subprocess.check_output(['clang','--version'],text=True))[1]
    for name in ('wasm-ld','wasm-ld-'+major):
        (d/name).unlink(missing_ok=True)
        (d/name).symlink_to(lld)
    os.environ['PATH'] = str(d)+':'+os.environ['PATH']

# Record only calls which reached the generated native entry point. The
# Rust suites below link the original, uninstrumented generated bindings.
entered = set()


def traced_bindings(src):
    def log(match):
        return match[0] + '\n    eprintln!("WV_CALL ' + match[1] + '");'
    return re.sub(r'let st = unsafe \{ laser_(wv_\w+)\([^\n]+?\};',log,src)


def run(*args,cwd=d,mutant=False):
    cmd = shlex.join(map(str,args)).replace(laser,'$LASER').replace(str(d),'$TMPDIR').replace(str(root),'.')
    commands.append(cmd)
    p = subprocess.run(args,cwd=cwd,capture_output=True,text=True)
    entered.update(re.findall(r'^WV_CALL (wv_\w+)$',p.stderr,re.M))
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
if not only_k:
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    examples = crate/'examples'
    examples.mkdir(exist_ok=True)
if not bench:
    vectors = (oracle/'vectors.txt').read_text()
    if not only_k:
        run('rustc','--edition=2021','-O',oracle/'unicode.rs','-o',d/'unicode')
        table = run(d/'unicode')
        assert table == Path('vendor/schema/unicode.lsrk').read_text(), 'Debug ranges disagree with pinned Rust'
        report['unicode_table_sha256'] = sha(table.encode())
        shutil.copyfile(oracle/'vectors.rs',examples/'vectors.rs')
        (examples/'native_cases').mkdir(exist_ok=True)
        shutil.copyfile(oracle/'native_cases.rs',examples/'native_cases/mod.rs')
        fresh = cargo('run','--quiet','-p',pkg,'--example','vectors').expandtabs(2)
        (d/'vectors.txt').write_text(fresh)
        if fresh != vectors:
            raise RuntimeError(f'Rust answers differ from oracle/vectors.txt, see {d}/vectors.txt')
    count = vectors.count('pub fn test_')
    two = report['rung2'] = dict(vectors=count,sha256=sha(vectors.encode()),commands=[],refused=[])
    commands = two['commands']
    private=(oracle/'private.lsrk').read_text().expandtabs(2)
    two['private_sha256']=sha(private.encode())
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
        found=set(map(int,re.findall(r'FAIL test_seed_(\d+)',p.stdout+p.stderr)))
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
    if only_k:
        (d/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
        sys.exit(0)

if bench:
    import statistics
    build()
    shutil.copyfile(oracle/'bench.rs',examples/'baseline.rs')
    shutil.copyfile(d/'wv.rs',examples/'k.rs')
    cargo('rustc','--release','-p',pkg,'--example','baseline','--','-Lnative='+str(d),'-lstatic=wv')
    exe=Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/baseline'
    timer = os.environ.get('TIME_BIN') or shutil.which('time')
    darwin = sys.platform == 'darwin'
    options = ['-l'] if darwin else ['-f','%M']

    def sample(arm):
        p = subprocess.run([timer,*options,exe,arm], text=True, capture_output=True, check=True)
        # BSD time reports bytes on macOS, GNU time reports KiB on Linux.
        rss = (int(re.search(r'(\d+)\s+maximum resident set size',p.stderr)[1])
               if darwin else int(p.stderr)*1024)
        return [int(p.stdout), rss]
    sample('rust')
    sample('k')
    pairs=[{a:sample(a) for a in (['rust','k'] if i%2 else ['k','rust'])} for i in range(7)]
    stats=dict(workload='ios-subresource',batches=100000,units=['elapsed_ns','peak_process_rss_bytes'],
               pairs=pairs,medians={a:[statistics.median(p[a][i] for p in pairs) for i in range(2)] for a in ('rust','k')})
    print(json.dumps(stats,indent=2))
    (d/'baseline.json').write_text(json.dumps(stats,indent=2)+'\n')

if not bench:
    three=report['rung3']=dict(commands=[])
    commands=three['commands']
    for path in (oracle/'adapter').glob('*.rs'):
        shutil.copyfile(path,crate/'src'/path.name)
        three[path.name]=sha(path.read_bytes())
    generated = (d/'wv.rs').read_text()
    (crate/'src/k.rs').write_text(traced_bindings(generated))
    (crate/'build.rs').write_text('fn main() { println!("cargo:rustc-link-search=native={}",std::env::var("WV_LIB").unwrap()); println!("cargo:rustc-link-lib=static=wv"); println!("cargo:rerun-if-changed={}/libwv.a",std::env::var("WV_LIB").unwrap()); }\n')
    os.environ['WV_LIB']=str(d)
    for path in ['modules/packages/webview/src/tests.rs','modules/packages/webview/src/adapter_tests.rs','modules/registry/src/tests.rs']:
        assert (tree/path).read_bytes()==(rust/path).read_bytes()
        three[path]=sha((tree/path).read_bytes())
    entered.clear()
    replayed=cargo('run','--quiet','-p',pkg,'--example','vectors').expandtabs(2)
    assert replayed==(oracle/'vectors.txt').read_text()
    three['oracle_rechecked']=two['vectors']
    direct = set(re.findall(r'pub fn (wv_\w+)\(', generated))
    assert direct and entered == direct, (sorted(direct-entered),sorted(entered-direct))
    three['native_calls'] = sorted(entered)
    print(len(entered), 'direct WebView bindings exercised', flush=True)
    (crate/'src/k.rs').write_text(generated)
    for name in [pkg,'exact-module-registry']:
        result=cargo('test','-p',name)
        counts=re.findall(r'test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored',result)
        tests=re.findall(r'^test (\S+) \.\.\. ok$',result,re.M)
        assert len(tests)==sum(int(c[0]) for c in counts)>0
        three[name]=dict(passed=len(tests),ignored=sum(int(c[2]) for c in counts),tests=sorted(tests))
        print(name,len(tests),'passed',three[name]['ignored'],'ignored',flush=True)
    (d/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
