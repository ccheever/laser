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
    res = subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    log = res.stdout
    pretty = ' '.join(args).replace(laser,'laser').replace(str(root),'.').replace(str(work),'$WORK').replace(str(tree),'$RUST_TREE')
    if args[0]=='rustc': pretty = 'rustc oracle/main.rs with Cargo artifacts'
    commands.append(pretty)
    if (res.returncode != 0) != reject:
        print(pretty,log[-4000:])
        sys.exit('unexpected command status')
    return log

if not shutil.which("wasm-ld"):
    ld = next(Path(run("rustc","--print","sysroot").strip()).glob("lib/rustlib/*/bin/gcc-ld/wasm-ld"))
    link = work / ('wasm-ld-' + run('clang','-dumpversion').split('.')[0])
    link.unlink(missing_ok=True)
    link.symlink_to(ld)
    env['PATH']=str(work)+os.pathsep+env['PATH']

evidence=dict(host=platform.platform(),rust='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
              laser='dc92ac9bdf9c69cb80b57c2959c232341494323a',commands=commands)
lib = (work/'package.lsrk')
source = '\n'.join(p.read_text() for p in sorted(root.glob('*.lsrk')))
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
vectors=run('cargo','run','--quiet','--offline','--locked','-p',package,'--example','harvest',cwd=mirror)
path=root/'oracle/vectors.txt'
if path.exists() and path.read_text()!=vectors: sys.exit('reference vectors changed')
path.write_text(vectors)
schema,*checks=vectors.splitlines()
tests=''.join(f'\npub fn test_case{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n' for i,expr in enumerate(checks))
replay=work/'replay.lsrk'
replay.write_text(source+tests)
log=run(laser,'test',replay,'--lean')
print(log[-250:],flush=True)
evidence['rung2']=dict(vectors=len(checks),parity=log.split(': ')[-1].split(' in ')[0])
run(laser,'build',replay,'--target=wasm32','--release','--lean','-o','replay.wasm')
count=run('node',root/'oracle/wasm.cjs')
assert int(count)==len(checks)
evidence['rung2']['wasm']=int(count)
killed=[]
for row in (root/'oracle/mutations.txt').read_text().splitlines():
    old,new=row.split(' => ')
    assert old in source,old
    (work/'seed.lsrk').write_text(source.replace(old,new,1)+tests)
    verdict=run(laser,'test','seed.lsrk','--lean',reject=True)
    if 'FAIL' not in verdict and 'failed' not in verdict: sys.exit(verdict[-500:])
    killed.append(row)
evidence['rung2']['refused']=killed
(root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
