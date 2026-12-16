from pathlib import Path
import csv, fcntl, hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile

root = Path.cwd()
name = (root/'README.md').read_text().split('@exact/')[1].split()[0]
env = os.environ
tree = Path(env.get('RUST_TREE', '.')).resolve()
target = Path(env.get('CARGO_TARGET_DIR') or tempfile.mkdtemp(prefix='exact3-')).resolve()
env['CARGO_TARGET_DIR'] = str(target)
env.setdefault('LASER_CACHE_DIR', str(target/'laser-cache'))
env.setdefault('CARGO_BUILD_JOBS', '2')
env.setdefault('CARGO_PROFILE_RELEASE_LTO', 'false')
target.mkdir(parents=True, exist_ok=True)
mutation = sys.argv[1:]==['replay']
standalone = sys.argv[1:]==['k-only']
if sys.argv[1:] not in ([],['bench'],['replay'],['k-only']):
    sys.exit('usage: ./check.sh [bench|replay|k-only]')
if mutation or standalone:
    replay_dir=tempfile.TemporaryDirectory(dir=target)
    work=Path(replay_dir.name)
else:
    work=target / ('oracle-' + name)
work.mkdir(parents=True, exist_ok=True)
def save_result(file, record):
    # The checkout can be read-only. Only publish a successful run.
    output = work/file
    with tempfile.NamedTemporaryFile(mode='w', dir=work, delete=False) as out:
        json.dump(record, out, indent=2)
        out.write('\n')
    os.replace(out.name, output)
    print(f'{name} results in {output}', flush=True)

env.pop('SKIP_ENTRY', None)
env.pop('WRONG_ENTRY', None)
env['TMPDIR'] = str(work)
if not mutation and not standalone:
    print('Build directory',work,flush=True)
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
    return log + res.stderr if reject or (args[0]==laser and args[1]!='test') else log

if not shutil.which('wasm-ld') and not shutil.which('wasm-ld-'+run('clang','-dumpversion').split('.')[0]):
    ld = next(Path(run("rustc","--print","sysroot").strip()).glob("lib/rustlib/*/bin/gcc-ld/wasm-ld"))
    link = work / ('wasm-ld-' + run('clang','-dumpversion').split('.')[0])
    link.unlink(missing_ok=True)
    link.symlink_to(ld)
    plain=work/'wasm-ld'
    plain.unlink(missing_ok=True)
    plain.symlink_to(ld)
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
if name=='keyboard':
    door=root/'vendor/door'
    source+='\n'+(door/'types.lsrk').read_text().split('fn door_find(')[0]
    source+='\n'+(door/'streams.lsrk').read_text().split('// 30 stream')[0]
if name=='auth-session':
    source+='\n'+(root/'vendor/local-server/address.lsrk').read_text()
    source+='\n'+(root/'data/escape.lsrk').read_text()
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
                # Keep historical equivalences distinct from this seed.
                if row.get('suite','sample')!='sample':
                    continue
                exceptions.add(tuple(row[k] for k in ('file','line','was','became','source')))
    result = {}
    previous = json.loads((root/'evidence.json').read_text())['rung2']['kmutate']
    replay_hash = hashlib.sha256(replay.read_bytes()).hexdigest()
    # Copy only build inputs into the portable K test root. Unused
    # dependency snapshots and Rust sources stay out of mutation copies.
    sample=work/'mutation-inputs'
    if sample.exists(): shutil.rmtree(sample)
    sample.mkdir()
    inputs=list(root.glob('*.lsrk'))+[root/'README.md',root/'check.sh']
    inputs.extend(root/'oracle'/f for f in ['run.py','private.lsrk','wasm.cjs','vectors.txt'])
    for text in base:
        inputs.extend(text.with_name(f) for f in ['text.lsrk','radix.lsrk','json.lsrk'])
    if name=='keyboard':
        inputs.extend(door/f for f in ['types.lsrk','streams.lsrk'])
    if name=='auth-session':
        inputs.extend([root/'vendor/local-server/address.lsrk',root/'data/escape.lsrk'])
    for f in inputs:
        dest=sample/f.relative_to(root)
        dest.parent.mkdir(parents=True,exist_ok=True)
        shutil.copy2(f,dest)
    for file in sorted(root.glob('*.lsrk')):
        # The coordinator retains the original sweep (including its pin)
        # across compiler-only updates. Invalidate it on replay changes.
        key = file.name
        digest = hashlib.sha256(file.read_bytes()).hexdigest()
        old = previous.get(key,{})
        approved = sorted(list(row) for row in exceptions if row[0]==key)
        if (old.get('source_sha256')==digest and old.get('replay_sha256')==replay_hash
                and old.get('survivors')==approved and not env.get('RESWEEP')):
            assert old['refused']+len(approved)==old['seeded'] and old['equivalent']==len(approved)
            print('retained kmutate',key,old['laser'],flush=True)
            exceptions.difference_update(tuple(row) for row in approved)
            result[key]=old
            continue
        report = work/(file.stem+'.tsv')
        report.unlink(missing_ok=True)
        cmd = './check.sh replay'
        args = ['kmutate', file.name, '--root', '.', '--run', cmd,
                '--seed', '1', '--max', '40', '--timeout', '600', '--out', str(report)]
        commands.append('cd $WORK/mutation-inputs && '+' '.join(args).replace(str(work),'$WORK'))
        status = subprocess.run(args, cwd=sample).returncode
        with report.open() as stream:
            rows = list(csv.DictReader(stream, delimiter='\t'))
        assert rows, file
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
        counts.update(laser=pin, source_sha256=digest, replay_sha256=replay_hash,
                      survivors=approved, command=commands[-1])
        result[file.name]=counts
    assert not exceptions, exceptions
    return result

snapshots = root.parents[2]/'base/snapshot'
newest=max(d for d in snapshots.iterdir() if d.name.isdigit())
base_count=0
for p in sorted((root/'vendor').rglob('*.lsrk')):
    path=p.relative_to(root/'vendor')
    if 'base' not in path.parts: continue
    rel=path.parts[path.parts.index('base')+1:]
    if rel[0].isdigit(): rel=rel[1:]
    current=newest.joinpath(*rel)
    if not current.exists() or current.read_bytes()!=p.read_bytes():
        sys.exit(f'base differs from {newest.name}: {path}')
    base_count+=1
    print(f'{path} = base {newest.name}')
assert base_count
lib.write_text(source)
native = run(laser,'build',lib,'--release','--lean','--emit-abi','abi','--static-lib','libpkg.a')
a,n=(0,0) if "no sites" in native else map(int,re.search(r'(\d+)/(\d+) CheckIr',native).groups())
def parity_check():
    report=json.loads(run(laser,'test',replay,'--json','--native-timeout-ms','3600000'))
    assert report['ok'] and report['test_report_version']==2
    assert report['entry_errors']==report['failed']==report['fuel_exhausted']==0
    assert report['passed']==total and report['arms']==['native-o3','native-asan-ubsan','pilot']
    entry,=report['entries']
    assert entry['path']==str(replay) and entry['status']=='complete'
    expected=re.findall(r'^pub fn (test_\w+)\(\)',tests,re.M)
    assert sorted(t['name'] for t in entry['tests'])==sorted(expected)
    assert all(t['status']=='passed' for t in entry['tests'])
    return f"{total}/{total} passed ({', '.join(report['arms'])})"
if standalone:
    assert 'RUST_TREE' not in env and 'EXACT3_BASE' not in env
    print(parity_check(),flush=True)
    run(laser,'build',replay,'--target=wasm32','--release','--lean','-o','replay.wasm')
    assert int(run('node',root/'oracle/wasm.cjs'))==total
    print(name, 'standalone native, sanitizers, Pilot and Wasm passed', total, flush=True)
    sys.exit()

pin = env.get('K_PIN') or env['LASER_PIN']
evidence=dict(host=platform.platform(),rust=env.get('EXACT3_PIN') or run('git','rev-parse','HEAD',cwd=tree).strip(),
              laser=pin, base={'snapshot':newest.name,'verified':base_count},
              rustc=run('rustc','--version').strip(),commands=commands)
evidence['binary_sha256'] = hashlib.sha256(Path(laser).read_bytes()).hexdigest()
evidence['kernel_sha256'] = hashlib.sha256(source.encode()).hexdigest()
assert evidence['rustc'].split()[1] == (tree/'rust-toolchain.toml').read_text().split('channel')[1].split('"')[1]
run('rustc','--edition=2021','-O',root/'oracle/debug.rs','-o',work/'debug-gen')
assert run(work/'debug-gen')==(root/'data/escape.lsrk').read_text()
evidence['rung1']=dict(approved=a,residual=n-a)
print(name,evidence['rung1'],flush=True)

# One private mirror preserves all relative fixture paths. Serialize swaps.
lock=(target/'mirror.lock').open('a')
fcntl.flock(lock,fcntl.LOCK_EX)
mirror=target/('reference-'+evidence['rust'])
if not mirror.exists():
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        staged = Path(tmp)/'tree'
        def skip_builds(folder, entries):
            return {n for n in entries if n in ('.git','target') or Path(folder)/n == target}
        shutil.copytree(tree, staged, symlinks=True, ignore=skip_builds)
        staged.rename(mirror)
pkg=mirror/'modules/packages'/name
original=tree/'modules/packages'/name
for f in ('lib.rs','native.rs'):
    if (pkg/'src'/f).read_bytes()!=(original/'src'/f).read_bytes():
        shutil.copyfile(original/'src'/f,pkg/'src'/f)
(pkg/'build.rs').unlink(missing_ok=True)
(pkg/'examples').mkdir(exist_ok=True)
shutil.copyfile(root/'oracle/main.rs',pkg/'examples/harvest.rs')
def install(stock=False):
    if not stock:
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
        # Use the executable on PATH. Darwin reports bytes, GNU time KiB.
        darwin = sys.platform=='darwin'
        args=['time'] + (['-l'] if darwin else ['-f','%M']) + [str(work/side)]
        proc=subprocess.run(args,cwd=work,env=dict(env,LC_ALL='C'),text=True,
                            capture_output=True,check=True)
        elapsed,checksum=map(int,proc.stdout.split())
        if darwin:
            peak=int(re.search(r'(\d+)\s+maximum resident set size',proc.stderr)[1])//1024
        else:
            peak=int(proc.stderr.strip().splitlines()[-1])
        return dict(ns=elapsed,checksum=checksum,peak_kib=peak)
    samples=[]
    for i in range(8):
        row={s:measure(s) for s in (['rust','native'] if i%2 else ['native','rust'])}
        assert row['native']['checksum']==row['rust']['checksum']
        if i:
            samples.append(row)
            print(name,row,flush=True)
    save_result('baseline.json', dict(host=platform.platform(),rustc=evidence['rustc'],
                                      laser=evidence['laser'],samples=samples,
                                      rss='time -l' if sys.platform=='darwin' else 'time -f %M'))
    sys.exit()
vectors=run('cargo','run','--quiet','--offline','--locked','-p',package,'--example','harvest',cwd=mirror)
path=root/'oracle/vectors.txt'
if path.read_text()!=vectors: sys.exit('reference vectors changed')
# Compile a side-by-side example. Cargo resolves the unmodified package
# by name while the example root holds a second copy of just the adapter.
comparison=pkg/'examples/compare'
comparison.mkdir(exist_ok=True)
comparison.joinpath('main.rs').write_text((root/'oracle/adapter/lib.rs').read_text()+
    '\nmod generate; fn main() { generate::run() }\n')
shutil.copyfile(root/'oracle/adapter/native.rs',comparison/'native.rs')
shutil.copyfile(root/'oracle/generate.rs',comparison/'generate.rs')
try:
    install(stock=True)
    log=run('cargo','build','--offline','--locked','--profile','host-dev','-p',package,
            '--example','compare','--message-format=json-render-diagnostics',cwd=mirror)
    exe=next(obj['executable'] for obj in map(json.loads,log.splitlines())
             if obj.get('executable') and obj['target']['name']=='compare')
    shutil.copy2(exe,work/'compare')
finally:
    restore()
    shutil.rmtree(comparison)
fcntl.flock(lock,fcntl.LOCK_UN)
generated=run(work/'compare')
print(generated,flush=True)
counts={label:int(count) for label,count in (row.split() for row in generated.splitlines())}
assert counts and min(counts.values())>=1_000_000
parity=parity_check()
print(parity,flush=True)
evidence['rung2']=dict(generated=counts,vectors=len(checks),parity=parity)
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
        # In a separate test build, probe both missing calls and ignored results
        # into the generated safe bindings. Original tests stay untouched.
        binding=work/'abi/package.rs'
        clean=binding.read_text()
        pattern=rf'^pub fn ({pre}_[a-z0-9_]+)\(.*?\) -> Result<[^\n]+\{{'
        entries=re.findall(pattern,clean,re.M)
        exports=re.findall(r'@export_abi\s+pub fn ('+pre+r'_[a-z0-9_]+)\(',source)
        assert entries and sorted(entries)==sorted(exports), (entries,exports)
        def inject(m):
            key=m.group(1)
            return m[0] + ('\nif std::env::var("SKIP_ENTRY").as_deref()==Ok("'+key+'") {'
                'eprintln!("skipped '+key+'"); return Err(LaserError::ContractViolation); }')
        def corrupt(m):
            # Keep the real call, all buffer writes, and the success status.
            key=m.group(1)
            value='!out_ret' if '-> Result<bool,' in m[0] else 'out_ret ^ 1'
            guard=''
            if key=='la_service':
                # Do not turn a terminal answer into another effect request.
                value='if out_ret==1 { 2 } else { 1 }'
            if key=='kb_wake':
                guard=' && out_ret!=0'
                value='0'
            if key=='au_native':
                value='if out_ret==1 { 2 } else { 1 }'
            if key=='au_retry':
                # Change retry to finish. Forcing a retry on success can block.
                guard=' && out_ret==33'
                value='32'
            return m[0].replace('    Ok(out_ret)',(
                '    if std::env::var("WRONG_ENTRY").as_deref()==Ok("'+key+'")'+guard+
                ' { eprintln!("changed '+key+'"); return Ok('+value+'); }\n    Ok(out_ret)'))
        try:
            early=re.sub(pattern,inject,clean,flags=re.M)
            instrumented,n=re.subn(pattern+r'[\s\S]*?^    Ok\(out_ret\)$',corrupt,early,flags=re.M)
            assert n==len(entries)
            binding.write_text(instrumented)
            with (pkg/'src/lib.rs').open('a') as libsrc:
                libsrc.write('\n#[cfg(test)] mod audit;\n')
            shutil.copyfile(root/'oracle/audit.rs',pkg/'src/audit.rs')
            log=run('cargo','test','--offline','--locked','--lib','-p',package,
                    '--no-run','--message-format=json-render-diagnostics',cwd=mirror)
            exe=next(obj['executable'] for obj in map(json.loads,log.splitlines()) if obj.get('executable'))
            shutil.copy2(exe,work/'skip-test')
        finally:
            binding.write_text(clean)
            (pkg/'src/audit.rs').unlink(missing_ok=True)
    finally:
        restore()
def probe(mode,marker):
    app=work/'skip-test'
    # The ordinary TCP tests can block while a listener entry is skipped.
    args=[str(app),'--test-threads=1','--skip','loopback_']
    run(*args[:2])
    checked=[]
    for entry in entries:
        trial=args[:2] if entry in ('au_http','au_retry') else args
        print("probe",mode,entry,flush=True)
        p=subprocess.run(trial,cwd=work,env={**env,mode:entry},
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
        commands.append(mode+'='+entry+' $WORK/skip-test '+' '.join(trial[1:]))
        if p.returncode!=101 or 'test result: FAILED' not in p.stdout or (marker+entry+'\n') not in p.stdout:
            sys.exit('undetected '+mode+' '+entry+' '+p.stdout[-450:])
        checked.append(entry)
    print(mode,'refused',checked,flush=True)
    return checked
evidence['rung2']['skip_refused']=probe('SKIP_ENTRY','skipped ')
evidence['rung2']['wrong_result_refused']=probe('WRONG_ENTRY','changed ')
evidence['rung2']['kmutate']=scan()
save_result('evidence.json', evidence)
