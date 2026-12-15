"""Build in a private tree, leaving the reference and the compiler untouched."""
import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
name = root.name
pkg, dep = {'style': ('exact-style', 'exact-engine-origin-development'),
            'carrier': ('exact-engine-carrier', 'caltrain')}[name]
env = os.environ
work = Path(env['CARGO_TARGET_DIR']).resolve().parent / ('port_' + name)
work.mkdir(exist_ok=True)
env.update(TMPDIR=str(work), K_ABI=str(work), CARGO_NET_OFFLINE='true')
laser = env['LASER']
tree = work / 'exact'
ref = Path(env.get('RUST_TREE') or Path(env['LANE_ROOT'])/'rust').resolve()
crate = tree / 'engine' / name
oracle = root / 'oracle'
bench = sys.argv[1:] == ['bench']
def compiler_pin():
    return subprocess.check_output(['git', '-C', Path(laser).resolve().parent,
                                    'rev-parse', 'HEAD'], text=True).strip()

rustc = subprocess.check_output(['rustc', '--version'], text=True).strip()
if sys.argv[1:] != ['build']:
    toolchain = (ref/'rust-toolchain.toml').read_text()
    assert rustc.split()[1] == re.search(r'channel\s*=\s*"([^"]+)"', toolchain)[1]
e = dict(rust_pin=env.get('EXACT3_PIN','fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'),
         compiler_pin=compiler_pin(), rustc=rustc,
         host=platform.platform(), rungs={})
def save():
    assert e["compiler_pin"]==compiler_pin(), "compiler changed, repeat check"
    if not bench:
        (root/'evidence.json').write_text(json.dumps(e, indent=2)+'\n')

def run(*cmd, cwd=work, reject=False):
    cmd = list(map(str, cmd))
    label = ' '.join(cmd).replace(laser, '$LASER').replace(str(work),'$WORK').replace(str(root),'.')
    print(label, flush=True)
    p = subprocess.run(cmd, env=dict(env,CCC_OVERRIDE_OPTIONS='x-fuse-ld=lld') if cmd[0]==laser else env, cwd=cwd, capture_output=True, text=True)
    log = p.stdout + p.stderr
    (work/(cmd[2]+'.log' if reject else 'latest.log')).write_text(log)
    if reject and p.returncode and '"failed"' in p.stdout and json.loads(p.stdout)['failed']:
        return
    if reject:
        sys.exit('mutation survived or failed to execute')
    if p.returncode:
        e['failure'] = dict(command=label, output=log[-1600:].replace(str(work),'$WORK'))
        save()
        sys.exit(log[-2400:] or 'mutation survived')
    return p.stdout

def example(kind):
    tests = (crate/'src/omitted_tests.rs').read_text()
    (work/'fixture.rs').write_text(tests[tests.index('fn encoded('):tests.index('fn table(')])
    target = 'k_' +name+'_'+kind
    path = crate/'examples'/(target+'.rs')
    path.parent.mkdir(exist_ok=True)
    shutil.copy(oracle/(kind+'.rs'), path)
    if kind=='bench':
        run('cargo','rustc','--offline','--locked','--release','-p',pkg,'--example',target,'--','-L',work,'-lstatic=k'+name,cwd=tree)
        exe=Path(env["CARGO_TARGET_DIR"])/'release/examples'/target
        data=run('/usr/bin/time','-l' if sys.platform=='darwin' else '-v',exe)
        print(next(line for line in (work/'latest.log').read_text().splitlines() if 'maximum resident' in line.lower()))
        return data
    args=[]
    return run('cargo','run','--offline','--locked',*args,'-p',pkg,'--example',target,cwd=tree)

def join():
    return '\n'.join(line for p in (root/'order').read_text().split() for line in (root/p).read_text().splitlines() if not line.startswith('from '))

def build():
    src = name+'.lsrk'
    joined = join()
    names = re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)', joined, re.M)
    assert len(set(names)) == len(names), "duplicate declarations in joined K"
    (work/src).write_text(joined)
    report = dict(commands=['laser verify --lean --json','laser build --release --lean --emit-abi .','laser build --release --lean --target=wasm32'])
    for target in ['native64','wasm32']:
        flags = ['--target='+target,'--lean']
        v = json.loads(run(laser,'verify',src,*flags,'--json'))
        assert v['lean_certify_ok'] and v['ok']
        n = v['lean_approved_sites']
        report[target] = dict(approved=n, residual=v['lean_total_sites']-n)
        if target=='native64':
            run(laser,'build',src,*flags,'--release','--emit-abi','.')
            run('clang','-O3','-ffp-contract=off','-std=c11','-c',name+'.c','-o',name+'.o')
            run('llvm-ar','rcsD','libk'+name+'.a',name+'.o')
        else:
            run(laser,'build',src,*flags,'--release','-o',name+'.wasm')
    e['rungs'][1] = report
    save()

def replay():
    vectors = example('vectors')
    expected = oracle/'vectors.lsrk'
    if sys.argv[1:] == ['record']:
        expected.write_text(vectors)
    assert expected.read_text()==vectors, 'Rust vectors changed'
    src = join()+'\n'+(oracle/'replay.lsrk').read_text()+'\n'+vectors
    (work/'replay.lsrk').write_text(src)
    test = ['--target=native64','--json']
    v = json.loads(run(laser,'test','replay.lsrk',*test))
    assert v['ok'] and v['passed'] and len(v['arms'])==3
    run(laser,'build','replay.lsrk','--target=wasm32','--release','--lean','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o','replay.wasm')
    wasm = run('node',oracle/'wasm.js','replay.wasm')
    assert int(wasm.split()[0]) == v['passed']
    mutations = (oracle/'mutations.txt').read_text().splitlines()
    from concurrent.futures import ThreadPoolExecutor
    original=join()
    def refuse(item):
        i,pair=item
        a,b = (part.replace(r'\n\t','\n\t').replace(r'\t','\t') for part in pair.split(' => '))
        assert original.count(a)==1,a
        path=work/('mutant_'+str(i)+'.lsrk')
        path.write_text(src.replace(a,b,1))
        try:
            run(laser,'test',path.name,*test,reject=True)
        except SystemExit:
            print('SURVIVED or failed to execute:',pair,flush=True)
            return False
        return True
    with ThreadPoolExecutor(max_workers=int(env.get('MUTATION_JOBS','1'))) as pool:
        results=list(pool.map(refuse,enumerate(mutations)))
    assert all(results), [p for p,ok in zip(mutations,results) if not ok]
    e['rungs'][2] = dict(commands=['cargo run --offline --locked -p '+pkg+' --example k_'+name+'_vectors','laser test replay.lsrk --target=native64 --json','node oracle/wasm.js replay.wasm','laser test mutant_<index>.lsrk --target=native64 --json'],
                        tests=v['passed'],arms=v['arms'],wasm=v['passed'],mutations=len(mutations))
    save()

def integrate():
    adapter = oracle/'adapter'
    suites = {}
    reference=example('mounted')
    (work/'mounted.jsonl').write_text(reference)
    shutil.copy(adapter/'link.rs' ,crate/'build.rs')
    try:
        for path in adapter.glob('*.rs'):
            if path.name!='link.rs':
                shutil.copy(path,crate/'src'/path.name)
        if (adapter/'install.py').exists():
            run(sys.executable,adapter/'install.py',cwd=crate)
        def test(label,packages,extra=()):
            args = ['cargo','test','--offline','--locked','--no-fail-fast']
            for p in packages: args.extend(['-p',p])
            args.extend(extra)
            log = run(*args,cwd=tree)
            results = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
            assert results and all(int(row[1])==0 for row in results)
            suites[label] = dict(command=' '.join(args),passed=sum(int(row[0]) for row in results),ignored=sum(int(row[2]) for row in results))
            (work/(label+'.log')).write_text(log)
        tests=crate/'tests'
        tests.mkdir(exist_ok=True)
        shutil.copytree(ref/'session/tests/style_origins',tests/'style_origins',dirs_exist_ok=True)
        shutil.copy(ref/'session/tests/style_origins.rs',tests/'style_origins.rs')
        test('suite',[pkg,dep])
        actual=example('mounted')
        (work/'linked.jsonl').write_text(actual)
        assert reference==actual and len(reference.splitlines())==6, 'mounted selections differ'
        suites["selection"]=dict(command="cargo run --offline --locked -p exact-style --example k_style_mounted", matched_traces=6)
        e['rungs'][3]=dict(suites=suites,scope='Only paths exercised through K. See coverage.csv.')
        save()
        print(suites)
    finally:
        (crate/'build.rs').unlink()
        shutil.copytree(ref/'engine'/name/'src',crate/'src',dirs_exist_ok=True)

if sys.argv[1:] == ["integrate"]:
    integrate()
    sys.exit()
build()
if sys.argv[1:] == ['build']: sys.exit()
if not tree.exists():
    shutil.copytree(ref, tree, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
if bench:
    print(example('bench'))
else:
    replay()
    if (oracle/"adapter/lib.rs").exists() and sys.argv[1:]!=["record"]: integrate()
    print(e)
