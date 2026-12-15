"""Independent scratch overlay. No file in the source game is opened for writing."""
import fcntl, hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
oracle = root/'oracle'
env = os.environ
laser = env['LASER']
tree = Path(env['RUST_TREE']).resolve()
rel = root.relative_to(next(p for p in root.parents if p.name=='game'))
package = 'exact-game-'+str(rel).replace('/','-')
work = Path(env['CARGO_TARGET_DIR']).resolve()/'ports'/package
game = work.parent/'game'
crate = game/rel
bench = 'bench' in sys.argv
work.mkdir(parents=True, exist_ok=True)
env['TMPDIR'] = str(work)
from replay import joined, unique
evidence = dict(host=platform.platform(), commands=[])
def run(*args, cwd=work, reject=False):
    args=list(map(str,args))
    print(' '.join(args),flush=True)
    proc=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    s=proc.stdout
    entry=dict(command=' '.join(args).replace(str(work),'$WORK').replace(str(root),'$ROOT').replace(laser,'$LASER').replace(str(Path(shutil.which('llvm-ar')).parent)+'/', ''),exit=proc.returncode)
    evidence['commands'].append(entry)
    if args[0]=='cargo' and args[1]=='test':
        entry['cases']=re.findall(r'^test (.+?) \.\.\. ok$',s,re.M)
        entry['passed']=sum(map(int,re.findall(r'test result: .*? (\d+) passed',s)))
        entry['failed']=sum(map(int,re.findall(r'test result: .*? (\d+) failed',s)))
        print(s[-1200:])
    if reject:
        entry['detected_by']=re.findall(r'FAIL (test_\w+):',s)
        if not proc.returncode or 'pilot=' not in s:
            raise RuntimeError('mutation did not fail in replay\n'+s[-1500:])
    elif proc.returncode:
        raise RuntimeError(s[-4000:])
    return s

def overlay():
    if game.exists(): shutil.rmtree(game)
    for item in tree.iterdir():
        dest=game.parent/item.name
        if item.name in ['gpu','android','apple','rust-toolchain','rust-toolchain.toml','package.json'] and not dest.exists():
            dest.symlink_to(item)
    shutil.copytree(tree/'game', game,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    # A copy preserves the old time. Force Cargo to discard a prior harness
    # built at the same path even when this restores an older source file.
    (crate/'src/lib.rs').touch()
    env['VECTORS']=str(work/'vectors.lsrk')

def cargo(*args):
    return run('cargo',args[0],'--offline','--locked','-p',package,*args[1:],cwd=game)

def build():
    src=joined()
    unique(src)
    evidence['rustc']=run('rustc','--version').strip()
    pin=Path(env.get('KPORT',work))/'compiler-pin'
    if pin.is_file():
        evidence['compiler']=pin.read_text().strip()
    elif env.get('LASER_PIN'):
        evidence['compiler']=env['LASER_PIN']
    else:
        evidence['compiler']=run('git','rev-parse','HEAD',cwd=Path(laser).resolve().parent).strip()
    evidence['rust']=env.get('EXACT3_PIN') or run('git','rev-parse','HEAD',cwd=tree).strip()
    for field in ('compiler','rust'):
        if not re.fullmatch('[a-f0-9]{40}',evidence[field]):
            raise ValueError('Missing revision for '+field)
    evidence['compiler_sha256']=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    evidence['k_sha256']=hashlib.sha256(src.encode()).hexdigest()
    (work/'port.lsrk').write_text(src)
    report=json.loads(run(laser,'verify','port.lsrk','--lean','--json'))
    assert report['lean_certify_ok'] and report['ok']
    evidence['lean']=dict(approved=report['lean_approved_sites'],residual=report['lean_total_sites']-report['lean_approved_sites'])
    run(laser,'build','port.lsrk','--release','--lean','--emit-abi','native')
    run(laser,'build','port.lsrk','--release','--lean','--target=wasm32','-o','port.wasm')
    run('clang','-O3','-std=c11','-ffp-contract=off','-c','native/port.c','-o','port.o')
    run('llvm-ar','rcs','libport.a','port.o')
    return src

def replay(src):
    overlay()
    with (crate/'src/lib.rs').open('a') as f:
        f.write(f'\n#[cfg(test)] #[path="{oracle}/harvest.rs"] mod port_oracle;\n')
    cargo('test','--lib','port_oracle::harvest')
    vectors=Path(env['VECTORS']).read_text()
    assert vectors.count('pub fn test_')
    unique(src+'\n'+vectors)
    evidence['vectors_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
    (work/'suite.lsrk').write_text(src+'\n'+vectors)
    print(run(laser,'test','suite.lsrk')[-300:])
    evidence['three_arm_tests']=vectors.count('pub fn test_')
    (oracle/'vectors.lsrk').write_text(vectors)
    mutations=json.loads((oracle/'mutations.json').read_text())
    for i,(a,b) in enumerate(mutations):
        assert a in src and a!=b,a
        path=f'mutant{i}.lsrk'
        (work/path).write_text(src.replace(a,b,1)+'\n'+vectors)
        run(laser,'test',path,reject=True)
    evidence['refused_mutations']=len(mutations)

def install():
    adapter=oracle/'adapter'
    for path in adapter.glob('*.rs'):
        shutil.copy(path,crate/'src'/path.name)
    if (adapter/'examples').exists():
        shutil.copytree(adapter/'examples',crate/'examples',dirs_exist_ok=True)
    with (crate/'src/lib.rs').open('a') as f:
        f.write('\n#[doc(hidden)] pub mod k { include!(concat!(env!("OUT_DIR"),"/port.rs")); }\n')
    shutil.copy(work/'native/port.rs',crate/'port.rs')
    shutil.copy(work/'libport.a',crate/'libport.a')
    (crate/'build.rs').write_text('''fn main() {
        let dir = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
        std::fs::copy("port.rs",dir.join("port.rs")).unwrap();
        std::fs::copy("libport.a",dir.join("libport.a")).unwrap();
        println!("cargo:rustc-link-search=native={}",dir.display());
        println!("cargo:rustc-link-lib=static=port");
    }''')

def integrated():
    overlay()
    dep=(oracle/'dependent').read_text().strip()
    args=['test','--no-fail-fast']
    if dep: args+=['-p',dep]
    # Compare the same tests in two otherwise identical trees.
    cargo(*args)
    control=evidence['commands'][-1]
    if (oracle/'reference.py').exists(): exec((oracle/'reference.py').read_text(),globals())
    install()
    cargo(*args)
    candidate=evidence['commands'][-1]
    assert 'port_oracle::harvest' not in control['cases']
    assert control['passed']==candidate['passed'] and sorted(control['cases'])==sorted(candidate['cases'])
    assert candidate['passed']==len(candidate['cases'])>0
    evidence['integrated']={'dependent':dep or None,'reference':control['passed'],'passed':candidate['passed']}
    if (oracle/'extra.py').exists(): exec((oracle/'extra.py').read_text(),globals())

def measure():
    overlay()
    (crate/'examples').mkdir(exist_ok=True)
    shutil.copy(oracle/'bench.rs',crate/'examples/portbench.rs')
    for arm in ['rust','k']:
        if arm=='k': install()
        out=cargo('build','--release','--example','portbench','--message-format=json')
        exe=next(j['executable'] for j in map(json.loads,(line for line in out.splitlines() if line.startswith('{'))) if j.get('executable') and j['target']['name']=='portbench')
        shutil.copy(exe,work/arm)
    pairs=[]
    for i in range(7):
        pair={}
        for arm in (['k','rust'] if i%2 else ['rust','k']):
            output=run('/usr/bin/time','-l',work/arm)
            ns,digest=output.splitlines()[0].split()
            rss=int(re.search(r'(\d+)\s+maximum resident set size',output)[1])
            pair[arm]={'ns':int(ns),'digest':digest,'peak_rss_bytes':rss}
        assert pair['k']['digest']==pair['rust']['digest']
        pairs.append(pair)
        print(pair)
    (root/'bench.json').write_text(json.dumps(pairs,indent=2)+'\n')

lock=(work.parent/'overlay.lock').open('a')
fcntl.flock(lock,fcntl.LOCK_EX)
src=build()
exec((oracle/'browser.py').read_text(),globals())
if bench:
    measure()
elif 'web' in sys.argv:
    run_web()
    (root/'web.json').write_text(json.dumps(evidence,indent=2)+'\n')
else:
    run('node',oracle/'wasm.mjs')
    replay(src)
    integrated()
    run_web()
    (root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
