"""Rebuild and audit a port. Everything generated stays below the scratch target."""
import fcntl, hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path
from replay import joined, unique

root = Path.cwd()
oracle = root/'oracle'
env = os.environ
mode = sys.argv[1] if len(sys.argv)==2 else 'check' if len(sys.argv)==1 else None
if mode not in ('check','k-only','bench','harvest','web','sites'):
    raise SystemExit('usage: ./check.sh [k-only|bench|harvest|web|sites]')
laser = shutil.which(env['LASER'])
if not laser:
    raise SystemExit('Set LASER to the compiler executable')
cc = env.get('CC','clang')
ar = env.get('LLVM_AR') or shutil.which('llvm-ar') or 'ar'
rel = Path('foliage')
package = 'exact-game-'+str(rel).replace('/','-')
if not env.get('CARGO_TARGET_DIR'):
    env['CARGO_TARGET_DIR']=tempfile.mkdtemp(prefix='exact3-')
target_dir = Path(env['CARGO_TARGET_DIR']).resolve()
env['CARGO_TARGET_DIR']=str(target_dir)
env['LASER_CACHE_DIR']=str(Path(env.get('LASER_CACHE_DIR') or target_dir/'laser-cache').resolve())
work = target_dir/'audit-ports'/package
work.mkdir(parents=True,exist_ok=True)
env['TMPDIR']=str(work)
game = work.parent/'game'
crate = game/rel
if mode!='k-only':
    reference=env.get('RUST_TREE') or env.get('EXACT3_BASE')
    if not reference or not (Path(reference)/'game/Cargo.lock').is_file():
        raise SystemExit('Set RUST_TREE to the pinned Exact3 checkout')
    tree=Path(reference).resolve()
    if tree==game.parent or tree in target_dir.parents and (tree/'game') in target_dir.parents:
        raise SystemExit('Use a separate scratch target outside the game workspace')

evidence = dict(host=platform.platform(),commands=[])
print('Scratch output',work,flush=True)


def run(*args, cwd=work, reject=False):
    args=list(map(str,args))
    print(' '.join(args),flush=True)
    proc=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    s=proc.stdout+'\n'+proc.stderr
    display=[Path(args[0]).name if args[0]!=laser else '$LASER',*args[1:]]
    entry=dict(command=' '.join(display).replace(str(work),'$WORK').replace(str(root),'$ROOT'),exit=proc.returncode)
    evidence['commands'].append(entry)
    if args[0]=='cargo' and args[1]=='test':
        entry['cases']=re.findall(r'^test (.+?) \.\.\. ok$',s,re.M)
        entry['passed']=sum(map(int,re.findall(r'test result: .*? (\d+) passed',s)))
        entry['failed']=sum(map(int,re.findall(r'test result: .*? (\d+) failed',s)))
        print(s[-1200:])
    if reject=='skip':
        failures=re.findall(r'^test (.+?) \.\.\. FAILED$',s,re.M)
        if not proc.returncode or not failures or not entry['failed']:
            raise RuntimeError('skipping K must fail a running test, not just compilation\n'+s[-1600:])
        entry['failed_without_k']=failures
    elif reject:
        entry['detected_by']=re.findall(r'FAIL (test_\w+):',s)
        if not proc.returncode or 'pilot=' not in s:
            raise RuntimeError('mutation did not fail in replay\n'+s[-1500:])
    elif proc.returncode:
        raise RuntimeError(s[-4000:])
    return s.strip() if args[0]=='bun' else proc.stdout


def overlay():
    if game.exists(): shutil.rmtree(game)
    # Cargo resolves path dependencies of all workspace members, even with -p.
    for name in ('gpu','android','apple','rust-toolchain','rust-toolchain.toml','package.json'):
        source=tree/name
        dest=game.parent/name
        if dest.is_symlink(): dest.unlink()
        if source.exists(): dest.symlink_to(source)
    shutil.copytree(tree/'game',game,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    # Restoring an older timestamp could reuse a previous oracle binary.
    (crate/'src/lib.rs').touch()
    env['VECTORS']=str(work/'vectors.lsrk')

def cargo(*args):
    return run('cargo',args[0],'--offline','--locked','-p',package,*args[1:],cwd=game)

def base():
    # A vendored base file must equal the newest published snapshot.
    # refresh.py prints the snapshots each file equals and exits nonzero
    # when a file equals none or is older than the newest snapshot.
    home=root.parents[1]/'base'
    out=run(sys.executable,os.path.relpath(home/'refresh.py',root),'vendor/base',cwd=root)
    print(out,flush=True)
    files,snapshot=re.search(r': (\d+) files match (\d{3}), copied 0',out).groups()
    evidence['base']={'snapshot':snapshot,'files':int(files)}

def build():
    base()
    src=joined()
    unique(src)
    evidence['compiler']=env.get('K_PIN') or env.get('LASER_PIN')
    if not re.fullmatch('[a-f0-9]{40}',evidence['compiler'] or ''):
        raise ValueError('Set K_PIN or LASER_PIN to the compiler commit')
    if mode!='k-only':
        evidence['rustc']=run('rustc','--version').strip()
        evidence['rust']=env.get('EXACT3_PIN') or run('git','rev-parse','HEAD',cwd=tree).strip()
        if not re.fullmatch('[a-f0-9]{40}',evidence['rust']):
            raise ValueError('Missing revision for Exact3')
    evidence['compiler_sha256']=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    evidence['k_sha256']=hashlib.sha256(src.encode()).hexdigest()
    (work/'port.lsrk').write_text(src)
    report=json.loads(run(laser,'verify','port.lsrk','--lean','--json'))
    assert report['lean_certify_ok'] and report['ok']
    evidence['lean']=dict(approved=report['lean_approved_sites'],residual=report['lean_total_sites']-report['lean_approved_sites'])
    run(laser,'build','port.lsrk','--release','--lean','--emit-abi','native')
    # Rust toolchains also ship a wasm-ld frontend. Retain the Wasm gate
    # on hosts without a separate LLVM linker installation.
    if not shutil.which('wasm-ld') and shutil.which('rustc'):
        bundled=Path(run('rustc','--print','target-libdir').strip()).parent/'bin'/'gcc-ld'
        if (bundled/'wasm-ld').is_file():
            env['PATH']=str(bundled)+os.pathsep+env['PATH']
            evidence['wasm_linker']='rustc bundled wasm-ld'
    run(laser,'build','port.lsrk','--release','--lean','--target=wasm32','-o','port.wasm')
    run(cc,'-O3','-std=c11','-ffp-contract=off','-c','native/port.c','-o','port.o')
    run(ar,'rcs','libport.a','port.o')
    return src

def harvest():
    vectors=Path(env['VECTORS'])
    if vectors.exists(): vectors.unlink()
    for path in [oracle/'harvest.rs', *oracle.glob('*.lsrk')]:
        if path.name!='vectors.lsrk':
            shutil.copyfile(path,crate/'src'/path.name)
    with (crate/'src/lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] #[path="harvest.rs"] mod port_oracle;\n')
    cargo('test','--lib','port_oracle::harvest')
    assert evidence['commands'][-1]['cases']==['port_oracle::harvest']
    return vectors.read_bytes()


def replay(src):
    saved=(oracle/'vectors.lsrk').read_bytes()
    if mode!='k-only':
        overlay()
        if harvest()!=saved:
            raise RuntimeError('Oracle changed. Inspect scratch vectors.lsrk before updating the committed vectors.')
    vectors=saved.decode()
    unique(src+'\n'+vectors)
    evidence['vectors_sha256']=hashlib.sha256(saved).hexdigest()
    (work/'suite.lsrk').write_text(src+'\n'+vectors)
    result=run(laser,'test','suite.lsrk')
    print(result[-300:])
    passed,total=map(int,re.search(r'(\d+)/(\d+) passed',result).groups())
    assert passed==total==vectors.count('pub fn test_') and passed>0
    evidence['three_arm_tests']=passed
    if mode=='k-only': return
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

def skip_k():
    # Alter only the disposable adapter after its positive control has passed.
    path=crate/'src'/'lib.rs'
    original=path.read_text()
    call='k::fl_validate(&self.words()).unwrap()'
    assert original.count(call)==1
    try:
        path.write_text(original.replace(call,'0u32'))
        run('cargo','test','--offline','--locked','-p',package,'--test','foliage','seeded_invalid_foliage_bounds_and_counts_are_refused',cwd=game,reject='skip')
        evidence['skip_k']={'replaced':call,'failed':evidence['commands'][-1]['failed_without_k']}
    finally:
        path.write_text(original)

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
            # wait4 reports this child's high-water mark, independent of earlier builds.
            with tempfile.TemporaryFile(dir=work) as capture:
                with subprocess.Popen([str(work/arm)],cwd=work,stdout=capture) as child:
                    _,status,usage=os.wait4(child.pid,0)
                    child.returncode=os.waitstatus_to_exitcode(status)
                    if child.returncode:
                        raise subprocess.CalledProcessError(child.returncode,child.args)
                capture.seek(0)
                ns,digest=capture.read().decode().strip().split()
            rss=usage.ru_maxrss*(1024 if sys.platform=='linux' else 1)
            pair[arm]={'ns':int(ns),'digest':digest,'peak_rss_bytes':rss}
        assert pair['k']['digest']==pair['rust']['digest']
        pairs.append(pair)
        print(pair)
    save('bench.json',pairs)

def save(name,data):
    path=work/name
    path.write_text(json.dumps(data,indent=2)+'\n')
    print('Wrote',path)


def main():
    if mode=='harvest':
        overlay()
        harvest()
        print('Wrote',env['VECTORS'])
        return
    src=build()
    browser=oracle/'browser.py'
    if browser.exists(): exec(browser.read_text(),globals())
    if mode=='bench':
        measure()
        return
    if mode=='web':
        if not browser.exists(): raise SystemExit('No web shell for this crate')
        run_web()
    elif mode=='sites':
        # The per-site poison stage of the full check, without replay.
        integrated()
        exec((oracle/'sites.py').read_text(),globals())
    else:
        run('node',oracle/'wasm.mjs')
        replay(src)
        if mode!='k-only':
            integrated()
            skip_k()
            exec((oracle/'sites.py').read_text(),globals())
            if browser.exists(): run_web()
    save('evidence.json' if mode=='check' else mode+'.json',evidence)


with (work.parent/'overlay.lock').open('a') as lock:
    if mode!='k-only': fcntl.flock(lock,fcntl.LOCK_EX)
    main()
