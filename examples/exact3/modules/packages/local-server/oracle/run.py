from pathlib import Path
import hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile

root=Path.cwd()
env=os.environ
target=Path(env['CARGO_TARGET_DIR']).resolve()
target.mkdir(exist_ok=True,parents=True)
tree=Path(env['RUST_TREE']).resolve()
work=target/'local-server'
work.mkdir(exist_ok=True)
laser=env['LASER']
commands=[]
def run(*args,cwd=None,fail=False):
    if cwd is None: cwd=work
    cmd=list(map(str,args))
    label=' '.join(cmd).replace(laser,'laser').replace(str(root),'.').replace(str(work),'$WORK').replace(str(tree),'$RUST_TREE')
    commands.append(label)
    print(label,flush=True)
    r=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if bool(r.returncode)!=fail:
        print(r.stdout[-4000:])
        sys.exit('unexpected command status')
    return r.stdout

def mirror():
    dst=work/'tree'
    if not dst.exists():
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            stage=Path(tmp)/'tree'
            shutil.copytree(tree,stage,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
            stage.rename(dst)
    return dst
pkg='exact-pkg-local-server'
def harvest():
    dest=mirror()
    base=dest/'modules/packages/local-server'
    (base/'examples').mkdir(exist_ok=True)
    shutil.copyfile(root/'oracle/main.rs',base/'examples/harvest.rs')
    run('cargo','build','--locked','--offline','-p',pkg,'--example','harvest',cwd=dest)
    return run(target/'debug/examples/harvest')
exec((root/'oracle/integration.py').read_text())
if sys.argv[1:]==['integrate']:
    print(integrate())
    sys.exit()
if sys.argv[1:]==['harvest']:
    (work/'answers').write_text(harvest())
    sys.exit()

def source():
    files=[root/'vendor/base'/f'{s}.lsrk' for s in ('radix','ascii','text','codec')]
    admit=(root/'vendor/doubles/session.lsrk').read_text().split('@export_abi')[1].replace('  ','\t')
    files+=sorted(root.glob('*.lsrk'))
    return admit+'\n'+'\n'.join(re.sub(r'^from .* import .*$', '', f.read_text(), flags=re.M) for f in files)
def build():
    src=source()
    (work/'local.lsrk').write_text(src)
    log=run(laser,'build','local.lsrk','--release','--lean','--emit-abi','abi','--static-lib','liblocal.a')
    a,b=map(int,re.search(r'(\d+)/(\d+) CheckIr',log).groups())
    return dict(approved=a,residual=b-a,sha256=hashlib.sha256(src.encode()).hexdigest())
def replay(vectors,mutant=False):
    src=source()
    tests=''
    for i,expr in enumerate(vectors.splitlines()):
        tests+=f'\npub fn test_ls_{i}() -> bool:\n\tfacets fuel\n\treturn {expr}\n'
    if mutant:
        src=src.replace('return n==port','return n!=port')
    f='mutant.lsrk' if mutant else 'replay.lsrk'
    (work/f).write_text(src+tests)
    log=run(laser,'test',f,fail=mutant)
    a,b=map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
    assert b==len(vectors.splitlines()) and (a<b if mutant else a==b),log[-1500:]
    return b-a if mutant else b

if sys.argv[1:]==['build']:
    print(build())
    sys.exit()
if sys.argv[1:]==['replay']:
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        work=Path(tmp)
        replay((root/'oracle/vectors.txt').read_text())
    sys.exit()

evidence=dict(rust=env['EXACT3_PIN'],laser=env['K_PIN'],rustc=run('rustc','--version').strip(),
              host=platform.platform(),commands=commands)
evidence['rung1']=build()
if sys.argv[1:]==['bench']:
    exec((root/'oracle/bench.py').read_text())
    bench()
    sys.exit()
if sys.argv[1:]==['isolated']:
    ref=tree/'modules/packages/local-server/src'
    (work/'src').mkdir(exist_ok=True)
    (work/'examples').mkdir(exist_ok=True)
    shutil.copyfile(ref/'callback_tests.rs',work/'src/callback_tests.rs')
    fn=re.search(r'^pub fn host_is_loopback.*?^}',(ref/'callback.rs').read_text(),re.M|re.S).group()
    (work/'examples/isolated.rs').write_text(fn+'\n'+(root/'oracle/main.rs').read_text().split('\n',1)[1])
    run('rustc','--edition=2021','examples/isolated.rs','-o','isolated')
    answers=run('./isolated')
    evidence['oracle']='isolated original function only, full crate pending'
else:
    answers=harvest()
assert answers==(root/'oracle/vectors.txt').read_text(),'Rust answers changed'
evidence['rung2']=dict(vectors=replay(answers),arms=['O3','ASan/UBSan','Pilot'],mutated_port_failures=replay(answers,True))
(root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
