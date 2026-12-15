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
e = dict(rust_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
         compiler_pin='dc92ac9bdf9c69cb80b57c2959c232341494323a',
         host=platform.platform(), rungs={})
def save():
    if not bench:
        (root/'evidence.json').write_text(json.dumps(e, indent=2)+'\n')

def run(*cmd, cwd=work, reject=False):
    cmd = list(map(str, cmd))
    label = ' '.join(cmd).replace(laser, '$LASER').replace(str(work),'$WORK').replace(str(root),'.')
    print(label, flush=True)
    p = subprocess.run(cmd, env=dict(env,CCC_OVERRIDE_OPTIONS='x-fuse-ld=lld') if cmd[0]==laser else env, cwd=cwd, capture_output=True, text=True)
    log = p.stdout + p.stderr
    (work/'latest.log').write_text(log)
    if reject and p.returncode and '"failed"' in p.stdout and json.loads(p.stdout)['failed']:
        return
    if p.returncode or reject:
        e['failure'] = dict(command=label, output=log[-1600:].replace(str(work),'$WORK'))
        save()
        sys.exit(log[-2400:] or 'mutation survived')
    return p.stdout

def example(kind):
    target = 'k_'+name+'_'+kind
    path = crate/'examples'/(target+'.rs')
    path.parent.mkdir(exist_ok=True)
    shutil.copy(oracle/(kind+'.rs'), path)
    args = ['--release'] if kind=='bench' else []
    return run('cargo','run','--offline','--locked',*args,'-p',pkg,'--example',target,cwd=tree)

def join():
    return '\n'.join((root/p).read_text() for p in (root/'order').read_text().split())

def build():
    src = name+'.lsrk'
    (work/src).write_text(join())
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
    for pair in mutations:
        a,b = pair.split(' => ')
        assert a in join(),a
        (work/'mutant.lsrk').write_text(src.replace(a,b,1))
        run(laser,'test','mutant.lsrk',*test,reject=True)
    e['rungs'][2] = dict(commands=['cargo run --offline --locked -p '+pkg+' --example k_'+name+'_vectors','laser test replay.lsrk --target=native64 --json','node oracle/wasm.js replay.wasm','laser test mutant.lsrk --target=native64 --json'],
                        tests=v['passed'],arms=v['arms'],wasm=v['passed'],mutations=len(mutations))
    save()

build()
if sys.argv[1:] == ['build']: sys.exit()
if not tree.exists():
    shutil.copytree(ref, tree, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
if bench:
    print(example('bench'))
else:
    replay()
    print(e)
