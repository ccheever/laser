from pathlib import Path
import os, json, platform, re, subprocess, sys, shutil

root = Path.cwd()
name = root.name
env = os.environ
tree = Path(env['RUST_TREE']).resolve()
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target / ('oracle-' + name)
work.mkdir(parents=True, exist_ok=True)
env['TMPDIR'] = str(work)
laser = env['LASER']
package = 'exact-pkg-' + name
commands = []
def run(*args, cwd=work, reject=False):
    args = list(map(str,args))
    res = subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    log = res.stdout
    pretty = ' '.join(args).replace(laser,'laser').replace(str(root),'.').replace(str(work),'$WORK').replace(str(tree),'$RUST_TREE')
    if args[0]=='rustc': pretty = 'rustc oracle/main.rs with Cargo artifacts'
    commands.append(pretty)
    if (res.returncode != 0) != reject:
        print(pretty,log[-1800:],res.stderr[-3500:])
        sys.exit('unexpected command status')
    return log + res.stderr if reject or args[0]==laser else log

if not shutil.which("wasm-ld"):
    ld = next(Path(run("rustc","--print","sysroot").strip()).glob("lib/rustlib/*/bin/gcc-ld/wasm-ld"))
    link = work / ('wasm-ld-' + run('clang','-dumpversion').split('.')[0])
    link.unlink(missing_ok=True)
    link.symlink_to(ld)
    env['PATH']=str(work)+os.pathsep+env['PATH']

evidence=dict(host=platform.platform(),rust='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
              laser='dc92ac9bdf9c69cb80b57c2959c232341494323a',commands=commands)
lib = (work/'package.lsrk')
pre={'keyboard':'kb','auth-session':'au','local-auth':'la'}[name]
base=list(root.glob('vendor/base/*/text.lsrk'))
source = '\n'.join(p.read_text() for p in base + sorted(root.glob('*.lsrk')))
lib.write_text(source)
native = run(laser,'build',lib,'--release','--lean','--emit-abi','abi','--static-lib','libpkg.a')
a,n=(0,0) if "no sites" in native else map(int,re.search(r'(\d+)/(\d+) CheckIr',native).groups())
evidence['rung1']=dict(approved=a,residual=n-a)
print(name,evidence['rung1'],flush=True)

# One private mirror preserves all relative fixture paths. Serialize swaps.
import fcntl
lock=(target/'mirror.lock').open('a')
fcntl.flock(lock,fcntl.LOCK_EX)
mirror=target/'reference'
if not mirror.exists():
    shutil.copytree(tree,mirror,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
pkg=mirror/'modules/packages'/name
original=tree/'modules/packages'/name
for f in ('lib.rs','native.rs'):
    if (pkg/'src'/f).read_bytes()!=(original/'src'/f).read_bytes():
        shutil.copyfile(original/'src'/f,pkg/'src'/f)
(pkg/'build.rs').unlink(missing_ok=True)
(pkg/'examples').mkdir(exist_ok=True)
shutil.copyfile(root/'oracle/main.rs',pkg/'examples/harvest.rs')
def install():
    for file in ('lib.rs','native.rs'):
        shutil.copyfile(root/'oracle/adapter'/file,pkg/'src'/file)
    (pkg/'build.rs').write_text(f'''fn main() {{
        println!("cargo:rustc-link-search=native={work}");
        println!("cargo:rustc-link-lib=static=pkg");
        println!("cargo:rustc-env=K_BINDINGS={work}/abi/package.rs");
        println!("cargo:rerun-if-changed={work}/libpkg.a");
    }}''')
def restore():
    for file in ('lib.rs','native.rs'):
        shutil.copyfile(original/'src'/file,pkg/'src'/file)
    (pkg/'build.rs').unlink(missing_ok=True)
if sys.argv[1:]==['bench']:
    import resource
    import time
    def build(side):
        shutil.copyfile(root/'oracle/bench.rs',pkg/'examples/paired.rs')
        log=run('cargo','build','--profile','host-dev','--offline','--locked','-p',package,'--example','paired','--message-format=json',cwd=mirror)
        artifacts=[json.loads(line) for line in log.splitlines() if line.startswith('{')]
        exe=next(o['executable'] for o in artifacts if o.get('executable') and o['target']['name']=='paired')
        shutil.copy2(exe,work/side)
    build('rust')
    try:
        install()
        build('native')
    finally:
        restore()
    def measure(side):
        pid=os.fork()
        if pid==0:
            with open(work/'sample','w') as output:
                os.dup2(output.fileno(),1)
                os.execl(str(work/side),side)
        _,status,usage=os.wait4(pid,0)
        assert status==0
        elapsed,checksum=map(int,(work/'sample').read_text().split())
        return dict(ns=elapsed,checksum=checksum,maxrss=usage.ru_maxrss)
    samples=[]
    for i in range(8):
        row={s:measure(s) for s in (['rust','native'] if i%2 else ['native','rust'])}
        assert row['native']['checksum']==row['rust']['checksum']
        if i:
            samples.append(row)
            print(name,row,flush=True)
    (root/'baseline.json').write_text(json.dumps(dict(host=platform.platform(),samples=samples),indent=2)+'\n')
    sys.exit()
vectors=run('cargo','run','--quiet','--offline','--locked','-p',package,'--example','harvest',cwd=mirror)
path=root/'oracle/vectors.txt'
if path.exists() and path.read_text()!=vectors: sys.exit('reference vectors changed')
if not path.exists(): path.write_text(vectors)
schema,*checks=vectors.splitlines()
checks.append(f'{pre}_descriptor.len=={len(schema.encode())} and {pre}_descriptor.eq_at(0,b{json.dumps(schema)})')
tests=''
for i,expr in enumerate(checks):
    body = expr if expr.startswith('var ') else 'return '+expr
    tests+=f'\npub fn test_case{i}() -> bool:\n\tfacets no_gc, fuel\n\t'+body.replace(' | ','\n\t')+'\n'
extra=root/'oracle/private.lsrk'
if extra.exists(): tests+='\n'+extra.read_text()
total=tests.count('pub fn test_')
replay=work/'replay.lsrk'
replay.write_text(source+tests)
log=run(laser,'test',replay,'--lean')
print(log[-250:],flush=True)
evidence['rung2']=dict(vectors=len(checks),parity=log.split(': ')[-1].split(' in ')[0])
run(laser,'build',replay,'--target=wasm32','--release','--lean','-o','replay.wasm')
count=run('node',root/'oracle/wasm.cjs')
assert int(count)==total
evidence['rung2']['wasm']=int(count)
killed=[]
for row in (root/'oracle/mutations.txt').read_text().splitlines():
    old,new=row.split(' => ')
    assert old in source,old
    (work/'seed.lsrk').write_text(source.replace(old,new,1)+tests)
    run(laser,'build','seed.lsrk','--target=wasm32','--release','--lean','-o','seed.wasm')
    verdict=run('node',root/'oracle/wasm.cjs','seed.wasm',reject=True)
    if 'Error: laser_test_' not in verdict: sys.exit('invalid refusal '+verdict[-500:])
    killed.append(row)
evidence['rung2']['refused']=killed
print("mutations refused",len(killed),flush=True)
if (root/'oracle/adapter/native.rs').exists():
    try:
        install()
        assert (pkg/'src/tests.rs').read_bytes()==(original/'src/tests.rs').read_bytes()
        assert run('cargo','run','--quiet','--offline','--locked','-p',package,'--example','harvest',cwd=mirror)==vectors
        evidence['rung3']={}
        for crate in [package,'exact-module-registry']:
            log=run('cargo','test','--offline','--locked','-p',crate,cwd=mirror)
            counts=re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',log)
            assert counts
            evidence['rung3'][crate]=dict(zip(['passed','ignored'],map(sum,zip(*[(int(a),int(b)) for a,b in counts]))))
            print(crate,evidence['rung3'][crate],flush=True)
    finally:
        restore()
(root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
