from pathlib import Path
import csv, fcntl, hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile

root = Path.cwd()
name = (root/'README.md').read_text().split('@exact/')[1].split()[0]
env = os.environ
tree = Path(env['RUST_TREE']).resolve()
target = Path(env['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True, exist_ok=True)
mutation = sys.argv[1:]==['replay']
if sys.argv[1:] not in ([],['bench'],['replay']):
    sys.exit('usage: ./check.sh [bench|replay]')
if mutation:
    replay_dir=tempfile.TemporaryDirectory(dir=target)
    work=Path(replay_dir.name)
else:
    work=target / ('oracle-' + name)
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
    commands.append(pretty)
    if (res.returncode != 0) != reject:
        print(pretty,log[-1800:],res.stderr[-3500:])
        sys.exit('unexpected command status')
    return log + res.stderr if reject or args[0]==laser else log

if not shutil.which('wasm-ld') and not shutil.which('wasm-ld-'+run('clang','-dumpversion').split('.')[0]):
    ld = next(Path(run("rustc","--print","sysroot").strip()).glob("lib/rustlib/*/bin/gcc-ld/wasm-ld"))
    link = work / ('wasm-ld-' + run('clang','-dumpversion').split('.')[0])
    link.unlink(missing_ok=True)
    link.symlink_to(ld)
    env['PATH']=str(work)+os.pathsep+env['PATH']

lib = (work/'package.lsrk')
pre={'keyboard':'kb','auth-session':'au','local-auth':'la'}[name]
base=list(root.glob('vendor/base/*/text.lsrk'))
source = '\n'.join(p.read_text() for p in base + sorted(root.glob('*.lsrk')))
if base:
    # Only the string writer is needed. Keep the upstream file byte-identical.
    source+='\n'+base[0].with_name('radix.lsrk').read_text()
    codec=base[0].with_name('json.lsrk').read_text()
    source+='\n'+re.search(r'^const BASE_JSON_HEX:.*$',codec,re.M).group()+'\n'
    source+=codec[codec.index('fn base_escape('):codec.index('fn base_bad(')]
vectors=(root/'oracle/vectors.txt').read_text()
schema,*checks=vectors.splitlines()
checks.append(f'{pre}_descriptor.len=={len(schema.encode())} and {pre}_descriptor.eq_at(0,b{json.dumps(schema)})')
tests=''
for i,expr in enumerate(checks):
    body = 'return '+expr
    tests+=f'\npub fn test_case{i}() -> bool:\n\tfacets no_gc, fuel\n\t'+body+'\n'
extra=root/'oracle/private.lsrk'
if extra.exists(): tests+='\n'+extra.read_text()
total=tests.count('pub fn test_')
replay=work/'replay.lsrk'
replay.write_text(source+tests)
if mutation:
    run(laser,'build',replay,'--target=wasm32','--release','--lean','-o','replay.wasm')
    count=int(run('node',root/'oracle/wasm.cjs'))
    assert count==total
    sys.exit()
def scan():
    """Run the coordinator's deterministic 40-fault sample on each file."""
    exceptions = set()
    survivors = root/'mutation-survivors.tsv'
    if survivors.exists():
        with survivors.open() as stream:
            for row in csv.DictReader(stream, delimiter='\t'):
                assert row['reason'].strip()
                exceptions.add(tuple(row[k] for k in ('file','line','was','became','source')))
    result = {}
    for file in sorted(root.glob('*.lsrk')):
        report = work/(file.stem+'.tsv')
        report.unlink(missing_ok=True)
        cmd = 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; ./check.sh replay'
        args = ['kmutate', file.name, '--root', '.', '--run', cmd,
                '--seed', '1', '--max', '40', '--timeout', '45', '--out', str(report)]
        commands.append(' '.join(args).replace(str(work),'$WORK'))
        status = subprocess.run(args, cwd=root).returncode
        with report.open() as stream:
            rows = list(csv.DictReader(stream, delimiter='\t'))
        assert len(rows)==40, (file, len(rows))
        counts = {'seeded':len(rows),'refused':0,'equivalent':0}
        for row in rows:
            if row['result']=='refused':
                counts['refused']+=1
            else:
                key=tuple(row[k] for k in ('file','line','was','became','source'))
                if row['result']!='SURVIVED' or key not in exceptions:
                    sys.exit(f"unexplained mutation result {row}")
                exceptions.remove(key)
                counts['equivalent']+=1
        if status and not counts['equivalent']:
            sys.exit(f'kmutate failed on {file}')
        result[file.name]=counts
    assert not exceptions, exceptions
    return result

# A rollout can reach the compiler before the shell's K_PIN changes.
# Resolve the coordinator's announced revision in this checkout, recording
# both the environment and the binary digest for independent reproduction.
pin=env.get('K_PIN')
notice=Path(env.get('KPORT', work))/'COMPILER.md'
if notice.exists():
    announced=re.findall(r'^Pin: ([0-9a-f]{8,40})',notice.read_text(),re.M)
    if announced and (not pin or not pin.startswith(announced[-1])):
        pin=run('git','rev-parse','--verify',announced[-1]+'^{commit}',cwd=root).strip()
if not pin:
    pin=run('git','rev-parse','HEAD',cwd=Path(laser).parent).strip()
evidence=dict(host=platform.platform(),rust=env.get('EXACT3_PIN') or run('git','rev-parse','HEAD',cwd=tree).strip(),
              laser=pin, environment_pin=env.get('K_PIN'),
              rustc=run('rustc','--version').strip(),commands=commands)
evidence['binary_sha256'] = hashlib.sha256(Path(laser).read_bytes()).hexdigest()
evidence['kernel_sha256'] = hashlib.sha256(source.encode()).hexdigest()
assert evidence['rustc'].split()[1] == (tree/'rust-toolchain.toml').read_text().split('channel')[1].split('"')[1]
lib.write_text(source)
native = run(laser,'build',lib,'--release','--lean','--emit-abi','abi','--static-lib','libpkg.a')
a,n=(0,0) if "no sites" in native else map(int,re.search(r'(\d+)/(\d+) CheckIr',native).groups())
evidence['rung1']=dict(approved=a,residual=n-a)
print(name,evidence['rung1'],flush=True)

# One private mirror preserves all relative fixture paths. Serialize swaps.
lock=(target/'mirror.lock').open('a')
fcntl.flock(lock,fcntl.LOCK_EX)
mirror=target/('reference-'+evidence['rust'])
if not mirror.exists():
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        staged = Path(tmp)/'tree'
        shutil.copytree(tree, staged, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
        staged.rename(mirror)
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
        elapsed,checksum,peak=map(int,run(work/side).split())
        return dict(ns=elapsed,checksum=checksum,peak_kib=peak or None)
    samples=[]
    for i in range(8):
        row={s:measure(s) for s in (['rust','native'] if i%2 else ['native','rust'])}
        assert row['native']['checksum']==row['rust']['checksum']
        if i:
            samples.append(row)
            print(name,row,flush=True)
    (root/'baseline.json').write_text(json.dumps(dict(host=platform.platform(),rustc=evidence['rustc'],laser=evidence['laser'],samples=samples),indent=2)+'\n')
    sys.exit()
vectors=run('cargo','run','--quiet','--offline','--locked','-p',package,'--example','harvest',cwd=mirror)
path=root/'oracle/vectors.txt'
if path.read_text()!=vectors: sys.exit('reference vectors changed')
fcntl.flock(lock,fcntl.LOCK_UN)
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
evidence['rung2']['kmutate']=scan()
with lock:
    fcntl.flock(lock,fcntl.LOCK_EX)
    try:
        install()
        assert (pkg/'src/tests.rs').read_bytes()==(original/'src/tests.rs').read_bytes()
        adapted=run('cargo','run','--quiet','--offline','--locked','-p',package,'--example','harvest',cwd=mirror)
        if adapted!=vectors: sys.exit('adapted answers differ from Rust')
        evidence['rung2']['adapted_vectors']=len(checks)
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
