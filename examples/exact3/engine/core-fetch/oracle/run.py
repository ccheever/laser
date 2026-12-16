import csv, os, json, platform, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
env = os.environ
work = Path(env['TMPDIR'])
tree = Path(env.get('RUST_TREE','.'))
laser = env['LASER']
target = Path(env['CARGO_TARGET_DIR'])
def run(*args, cwd=None):
    return subprocess.check_output(args,cwd=cwd,text=True)
def build(release=False):
    mode = ['--release'] if release else []
    output = run('cargo','build','--offline','--locked','-p','exact-core-fetch','--message-format=json',*mode,cwd=tree)
    return {((row['target']['name']) if row['target']['name']=='exact_core_fetch' else row['filenames'][0]):row['filenames'][0] for row in map(json.loads,output.splitlines()) if row['reason']=='compiler-artifact'}
def rust(file,libs,*extra):
    exe=work/Path(file).stem
    run('rustc','--edition=2021',str(Path(file).resolve()),'-o',exe,*['-Ldependency='+str(Path(p).parent) for p in libs.values()], '--extern','exact_core_fetch='+libs['exact_core_fetch'],*extra,cwd=tree)
    return run(exe)
def lit(s):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in [34,92] else f'\\x{x:02x}' for x in s.encode())+'"'
def urls():
    actual=rust('oracle/urls.rs',build())
    verify('oracle/urls.tsv',actual)
    lines=actual.splitlines()
    tests=''
    for i,line in enumerate(lines):
        s,t=(re.sub(r'\\x([0-9a-f]{2})',lambda m:chr(int(m[1],16)),x) for x in line.split('\t'))
        if t=="-": t=""
        tests+=f'\n@export_abi\npub fn test_fetch_url_{i}() -> bool:\n\tvar clean: FixedArray[u8,512]=fixed_new()\n\tvar normalized: FixedArray[u8,8192]=fixed_new()\n\tvar buf: FixedArray[u8, 8192]=fixed_new()\n\tlet n=fetch_normalize(s: {lit(s)}, edit clean: clean.as_mut_slice(), edit normalized: normalized.as_mut_slice(), edit dst: buf.as_mut_slice())\n\treturn n=={len(t.encode())} and buf.as_slice().eq_at(0, {lit(t)})\n'
    return tests,len(lines)
import re, hashlib
from fixtures import verify
from join import joined, diagnostic

def invoke(label, args, cwd=None, **changes):
    p=subprocess.run(args, cwd=cwd, env=dict(env,**changes), text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work/(label+'.log')).write_text(p.stdout)
    if p.returncode:
        print(p.stdout[-3000:])
        p.check_returncode()
    return p.stdout

def cargo(label, pkg, cwd, **changes):
    args=['cargo','test','--offline','--locked','-p',pkg,'--','--test-threads=1']
    log=invoke(label,args,cwd,**changes)
    counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',log)
    passed=sum(int(x) for x,y in counts)
    ignored=sum(int(y) for x,y in counts)
    assert passed>0 and 'FAILED' not in log
    print(label,passed,'passed,',ignored,'ignored')
    return {'command':' '.join(args),'passed':passed,'ignored':ignored,'passed_by_binary':[int(x) for x,y in counts]}

def library(name,src,abi,flags=()):
    path=work/(name+'.lsrk')
    path.write_text(src)
    args=['build',path.name,*flags,'--release','--lean','--emit-abi',abi,'--static-lib','lib'+name+'.a']
    out=invoke(name,[laser,*args],work)
    ok,sites,left=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',out).groups())
    assert ok+left==sites
    print(name,ok,'of',sites,'approved,',left,'residual',file=sys.stderr)
    return dict(command='laser '+' '.join(args),approved=ok,sites=sites,residual=left,sha256=hashlib.sha256(src.encode()).hexdigest())

def parity(name,src,flags=()):
    path=work/(name+'.lsrk')
    path.write_text(src)
    args=['test',path.name,*flags]
    log=invoke(name,[laser,*args],work)
    ok,total=map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
    assert ok==total and total>0
    print(name,total,'three-arm cases')
    return dict(command='laser '+' '.join(args),passed=ok)

def audit(source):
    names=re.findall(r'(?m)^(?:pub )?(?:fn|record|sum|const) (\w+)',source)
    assert len(set(names))==len(names)
    for line in source.splitlines():
        if '.eq_at(' in line:
            for needle in line.split('.eq_at(')[1:]:
                assert re.match(r'[^,]+,\s*b"',needle),line[:100]
    assert 'Slice[i64]' not in source
    return len(names)

def vendored():
    """Each vendored base file equals the newest published snapshot; every other vendored file equals its source."""
    exact3=Path('../..')
    snapshots=sorted(d for d in (exact3/'base/snapshot').iterdir() if d.is_dir())
    newest=snapshots[-1].name
    base={}
    for f in sorted(Path('vendor/base').rglob('*.lsrk')):
        equal=[d.name for d in snapshots if (d/f.name).is_file() and (d/f.name).read_bytes()==f.read_bytes()]
        assert equal,f'{f} equals no published snapshot'
        assert newest in equal,f'{f} equals snapshot {equal[-1]}, not the newest {newest}'
        base[f.name]=newest
    others=0
    for f in sorted(Path('vendor').rglob('*.lsrk')):
        rel=f.relative_to('vendor')
        if rel.parts[0]=='base': continue
        assert (exact3/rel).read_bytes()==f.read_bytes(),f'{f} differs from {exact3/rel}'
        others+=1
    print(f'Vendored base: {len(base)} files equal snapshot {newest}; {others} other vendored files equal their sources',flush=True)
    return dict(base_snapshot=newest,base_files=len(base),other_files=others)

def coverage():
    root=tree/'engine/core-fetch'
    with Path('coverage.csv').open() as f:
        rows=list(csv.DictReader(f))
    files={str(f.relative_to(tree)):f for f in root.rglob('*.rs') if 'target' not in f.relative_to(root).parts}
    assert sorted(files)==sorted(r['rust_path'] for r in rows)
    sums={}
    for row in rows:
        path=files[row['rust_path']]
        lines=path.read_bytes().count(b'\n')
        assert int(row['rust_lines'])==lines,path
        is_test=path.name=='tests.rs' or path.name.endswith('_tests.rs') or 'tests' in path.relative_to(root).parts
        assert (row['status']=='replayed')==is_test,path
        assert all(Path(file).is_file() for file in row['k_paths'].split())
        sums[row['status']]=sums.get(row['status'],0)+lines
    return dict(command='wc -l (newline count)',lines=sums,files=len(files))

def full(src):
    import stage, harvest, replay, extra, mutations, compact
    ledger=coverage()
    copies=vendored()
    # The committed kmutate reports must match these sources and this compiler.
    import record
    record.record(Path('oracle/km'))
    sweep=json.loads(Path('oracle/km/summary.json').read_text())
    native=['--target=native64']
    diag=diagnostic()
    compiler=env['K_PIN']
    assert compiler==env.get('LASER_PIN',compiler)
    version=run('rustc','--version',cwd=tree).strip()
    assert version.split()[1]==env['RUSTUP_TOOLCHAIN']
    binary=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    builds={'main':library('fetch',src,'abi'),'diagnostic':library('diagnose',diag,'diag',native)}
    control=cargo('control','exact-core-fetch',tree)
    origin_control=cargo('origin-control','exact-engine-origin',tree)
    tests,nu=urls()
    observed=harvest.harvest()
    vectors,n,k=replay.make()
    other,msg=extra.generate()
    combined=src+'\n'+Path('oracle/replay.lsrk').read_text()
    cases=vectors+tests+other+Path('oracle/refusal.lsrk').read_text()
    probes=sorted(Path('oracle/probes').glob('*.lsrk'))
    portable_tests=''.join('\n'+f.read_text() for f in probes if f.stem!='failure')
    native_tests='\n'+Path('oracle/probes/failure.lsrk').read_text()
    counts=[audit(combined+cases+portable_tests),audit(diag+msg+native_tests)]
    # All three jobs read immutable snapshots. Each writes distinct outputs.
    from generated import compare, audited
    libs=build(True)
    with ThreadPoolExecutor(max_workers=1) as pool:
        comparison=pool.submit(compare,libs,work,tree)
        diagnostics=pool.submit(parity,'messages',diag+msg+native_tests,native)
        three=parity('three',combined+cases+portable_tests)
        messages=diagnostics.result()
        generated=comparison.result()
    generated['audited']=audited(libs,work,tree)
    probes_src=Path('oracle/refusal.lsrk').read_text()
    retries=probes_src.count('fn test_fetch_capacity(')
    numeric=probes_src.count('fn test_fetch_float_oracle(')
    vendors=len(re.findall(r'(?m)^(?:pub )?fn test_\w+\(',diag))
    assert three['passed']==k+nu+other.count('@export_abi')+retries+numeric+portable_tests.count('@export_abi')
    assert messages['passed']==msg.count('@export_abi')+vendors+native_tests.count('@export_abi')
    compact.verify_frames()
    builds['replay']=library('replay',combined,'testabi')
    invoke('driver',['rustc','--edition=2021','-O','oracle/native.rs','-L',work,'-lstatic=replay','-o',work/'native'],BINDINGS=str(work/'testabi/replay.rs'))
    assert int(invoke('native',[work/'native',work/'packed.bin']))==n
    portable='build fetch.lsrk --target=wasm32 --release --lean --wasm-ld-arg -zstack-size=1048576 -o fetch.wasm'
    main_wasm=invoke('portable',[laser,*portable.split()],work)
    approved,all_sites=map(int,re.search(r'LEAN (\d+)/(\d+)',main_wasm).groups())
    builds['portable']=dict(command='laser '+portable,approved=approved,sites=all_sites,residual=all_sites-approved)
    # Compiler update 4 builds Arena on freestanding wasm32.
    diag_wasm='build diagnose.lsrk --target=wasm32 --release --lean --wasm-ld-arg -zstack-size=1048576 -o diagnose.wasm'
    approved,all_sites=map(int,re.search(r'LEAN (\d+)/(\d+)',invoke('diagnose-wasm',[laser,*diag_wasm.split()],work)).groups())
    builds['diagnostic_wasm']=dict(command='laser '+diag_wasm,approved=approved,sites=all_sites,residual=all_sites-approved)
    cmd='build replay.lsrk --target=wasm32 --release --lean --wasm-ld-arg -zstack-size=1048576 -o replay.wasm'
    wasm=invoke('wasm',[laser,*cmd.split()],work)
    ok,sites=map(int,re.search(r'LEAN (\d+)/(\d+)',wasm).groups())
    log=invoke('node',['node','oracle/wasm.js',work])
    assert f'index: {n}, errors: 0' in log
    print(n,'vectors matched native and Wasm')
    with ThreadPoolExecutor(max_workers=1) as pool:
        extra_faults=pool.submit(mutations.batch,diag,msg,mutations.diagnostic_seeds,True)
        refused=mutations.batch(combined,cases,mutations.seeds+mutations.more)
        refused.update(extra_faults.result())
    mirror=stage.adapter()
    tests_env={'CARGO_TARGET_DIR':str(work/'integrated')}
    integrated={p:cargo(p,p,mirror,**tests_env) for p in ('exact-core-fetch','exact-engine-origin')}
    assert integrated['exact-core-fetch']==control
    assert integrated['exact-engine-origin']==origin_control
    assert hashlib.sha256(Path(laser).read_bytes()).hexdigest()==binary
    assert os.environ.get('FETCH_REFRESH','0')=='0','fixtures were refreshed in this run'
    evidence=dict(coverage=ledger,vendored=copies,rust=env['EXACT3_PIN'],compiler=compiler,compiler_sha256=binary,
        audited_declarations=counts,host=platform.platform(),rustc=version,entry='./check.sh',rung1=builds,
        rung2=dict(control=control,origin_control=origin_control,generated=generated,harvest='cargo test --offline --locked -p exact-core-fetch --lib -- --test-threads=1 (observer copy)',
            harvest_tests=observed,urls=nu,three=three,messages=messages,compact_selection=k,
            continuation=other.count('@export_abi')-other.count('fn test_fetch_request_'),requests=other.count('fn test_fetch_request_'),page_messages=msg.count('fn test_fetch_diagnostic_'),failure_records=msg.count('fn test_fetch_failure_'),capacity_retry=retries,float_probes=numeric,vendor_tests=vendors,
            portable_probes=portable_tests.count('@export_abi'),native_probes=native_tests.count('@export_abi'),
            native=dict(command='rustc --edition=2021 -O oracle/native.rs -L . -lstatic=replay && ./native packed.bin',passed=n),
            wasm=dict(command='laser '+cmd+' && node oracle/wasm.js .',approved=ok,sites=sites,residual=sites-ok,passed=n),
            mutations=dict(command='laser test mutants.lsrk && laser test diag_mutants.lsrk --target=native64 (both expect failures)',refused=len(refused),tests=refused),
            kmutate=dict({k:sweep[k] for k in ('command','seed','sampled','refused','equivalent')},compilers={f:v['compiler'] for f,v in sweep['files'].items()})),
        rung3=integrated,
        limits=['Pilot covers compact distinct projections. Native and Wasm include oversized and duplicate projections.',
                'The diagnostic library builds for wasm32; its message suite runs on the three native arms only.',
                'Rust transports plan rows, invokes external callbacks, binds const function pointers and materializes indexed Values.'])
    path=work/'evidence.json'
    path.write_text(json.dumps(evidence,indent=2)+'\n')

    print('Evidence written to',path)

source=joined()
if sys.argv[1:]==['k-only']:
    vendored()
    diag=diagnostic()
    print('Declarations',audit(source),audit(diag))
    library('fetch',source,'abi')
    library('diagnose',diag,'diag',['--target=native64'])
    invoke('portable',[laser,'build','fetch.lsrk','--target=wasm32','--release','--lean','--wasm-ld-arg','-zstack-size=1048576','-o','fetch.wasm'],work)
    invoke('diagnose-wasm',[laser,'build','diagnose.lsrk','--target=wasm32','--release','--lean','--wasm-ld-arg','-zstack-size=1048576','-o','diagnose.wasm'],work)
    print('K libraries built for native and both built for Wasm')
elif sys.argv[1:]==['bench']:
    library('fetch',source,'abi')
    env['BINDINGS']=str(work/'abi/fetch.rs')
    print(rust('oracle/bench.rs',build(True),'-Cpanic=abort','-O','-L',str(work),'-lstatic=fetch'),end='')
else:
    full(source)
