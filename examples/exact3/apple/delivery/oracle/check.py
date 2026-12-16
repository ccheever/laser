import hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path
env = os.environ
root = Path.cwd()
name = (root/'coverage.csv').read_text().splitlines()[1].split('/')[1]
mode = sys.argv[1] if len(sys.argv)>1 else 'all'
target = Path(env['CARGO_TARGET_DIR']).resolve()
sample = mode=='sample'
tmp = tempfile.TemporaryDirectory(dir=target) if sample else None
work = Path(tmp.name) if sample else target/('audit-apple-'+name)
work.mkdir(exist_ok=True)
laser = env['LASER']
report = dict(compiler=env['K_PIN'], rust_pin=env['EXACT3_PIN'], host=platform.platform(), commands=[])
def run(*args, cwd=work, reject=False):
    args = list(map(str,args))
    line = ' '.join(args).replace(str(work),'$WORK').replace(str(target),'$TARGET').replace(str(root),'$PORT').replace(laser,'$LASER')
    if 'RUST_TREE' in env: line=line.replace(env['RUST_TREE'],'$RUST_TREE')
    if args[0]=='cargo' and 'RUSTFLAGS' in env: line='RUSTFLAGS="'+env['RUSTFLAGS']+'" '+line
    print(line[:180],flush=True)
    if '--test-threads=1' in args:
        # Wait for this binary alone. Child compilers and earlier Cargo runs
        # must not set the test process's peak RSS.
        with tempfile.TemporaryFile(dir=work) as log:
            with subprocess.Popen(args,cwd=cwd,stdout=log,stderr=subprocess.STDOUT) as child:
                _,status,usage=os.wait4(child.pid,0)
                child.returncode=os.waitstatus_to_exitcode(status)
                log.seek(0)
                p=subprocess.CompletedProcess(args,child.returncode,log.read().decode())
            scale=1 if sys.platform=='darwin' else 1024
            report.setdefault('test_processes',[]).append(dict(binary=Path(args[0]).name,peak_rss_bytes=usage.ru_maxrss*scale))
    else:
        p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=8 if sample and args[0]=='node' else None)
    report['commands'].append(dict(command=line,status=p.returncode))
    if (p.returncode==0)==reject:
        print(p.stdout[-3000:])
        raise SystemExit('unexpected result')
    return p.stdout
def source():
    files = sorted(root.glob('vendor/**/*.lsrk'))+sorted(root.glob('*.lsrk'))
    report['sources']={}
    for f in files:
        report['sources'][str(f.relative_to(root))]=hashlib.sha256(f.read_bytes()).hexdigest()
        if f.parent.name=='base' and not sample:
            snap=max((root.parent.parent/'base/snapshot').glob('[0-9]*'))
            assert (snap/f.name).read_bytes()==f.read_bytes(),f
            report['base']=snap.name
            print(f.name,snap.name)
    joined='\n'.join(f.read_text() for f in files)
    tests=(root/'oracle/tests.lsrk').read_text()
    for extra in sorted(root.glob('oracle/*_tests.lsrk')):
        tests+='\n'+extra.read_text()
    vectors=(root/'oracle/vectors').read_text().splitlines()
    report['vectors']=len(vectors)
    for i,v in enumerate(vectors):
        tests+=f'\npub fn test_case_{i}() -> bool:\n  facets no_gc, fuel\n  return {v}\n'
    def normalize(s):
        return '\n'.join(l.expandtabs(2) for l in s.splitlines() if not l.startswith('from '))+'\n'
    return normalize(joined),normalize(tests)
def wasm(s):
    (work/'replay.lsrk').write_text(s)
    msg=run(laser,'build','replay.lsrk','--target=wasm32','--lean','--dev' if sample and len(sys.argv)>2 else '--release','-o','replay.wasm')
    count=int(run('node',root/'oracle/wasm.js').strip())
    assert count==s.count('pub fn test_') and count>0
    return dict(tests=count,lean=re.search(r'LEAN (\d+/\d+)',msg)[1])
def build(s,tests):
    (work/'port.lsrk').write_text(s)
    msg=run(laser,'build','port.lsrk','--release','--lean','--emit-abi','.', '--static-lib','libport.a')
    report['lean']=re.search(r'\d+/\d+ CheckIr sites approved by Lean, \d+ residual',msg)[0]
    report['wasm']=wasm(s+tests)
    result=json.loads(run(laser,'test','replay.lsrk','--json','--pilot-fuel','200000000'))
    assert result['ok'] and result['passed']==report['wasm']['tests'] and not result['fuel_exhausted']
    assert result['test_report_version']==2 and not result['entry_errors']
    entry,=result['entries']
    assert entry['path']=='replay.lsrk' and entry['status']=='complete'
    assert len(entry['tests'])==result['passed'] and all(t['status']=='passed' for t in entry['tests'])
    report['laser_test']=result
    for line in (root/'oracle/faults').read_text().splitlines():
        orig,mut=line.split(' => ')
        assert s.count(orig)==1,orig
        (work/'fault.lsrk').write_text(s.replace(orig,mut)+tests)
        run(laser,'build','fault.lsrk','--target=wasm32','--lean','--release','-o','fault.wasm')
        assert 'mismatch' in run('node',root/'oracle/wasm.js','fault.wasm',reject=True)
    print(report['lean'],result)
s,tests=source()
if sample:
    if len(sys.argv)>2:
        from sweep import focus
        tests=focus(sys.argv[2],tests)
    wasm(s+tests)
    sys.exit()
report['rustc']=run('rustc','--version').strip()
build(s,tests)
if mode=='k': sys.exit()
import statistics
tree = Path(env['RUST_TREE']).resolve()
crate = tree/'apple'/name
env.update(PORT=str(root),BINDINGS=str(work/'port.rs'),CARGO_MANIFEST_DIR=str(crate),RUST_TREE=str(tree),TMPDIR=str(work))
libs={}
dirs=set()
def artifacts(pkg,features=()):
    binaries=[]
    data=run('cargo','test','--release','--offline','--locked','--no-run','--message-format=json','-p',pkg,*features,cwd=tree)
    for row in data.splitlines():
        if not row.startswith('{'): continue
        r=json.loads(row)
        if r['reason']!='compiler-artifact': continue
        if r.get('executable') and r['profile']['test']: binaries.append(r['executable'])
        for filename in r['filenames']:
            dirs.add(Path(filename).parent)
            if filename.endswith('.rlib'):
                key=r['target']['name'].replace('-','_')
                if key not in libs or r['profile']['opt_level']=='3': libs[key]=filename
                dirs.add(Path(filename).parent)
    assert binaries
    report["stock"]=[case for b in binaries for case in tests(b)]
    assert report["stock"],pkg
def compile_rs(src,dst,deps,*flags):
    args=['rustc','--edition=2021','-O',src,'-o',dst,'-L',work,'-lstatic=port',*flags]
    for d in sorted(dirs): args+=['-L','dependency='+str(d)]
    for dep in deps.split(): args+=['--extern',dep+'='+libs[dep]]
    run(*args)
    report['commands'][-1]['command']='rustc --edition=2021 -O '+Path(src).name+' '+' '.join(flags)+' --extern ['+deps+'] -lstatic=port'
def tests(binary,*args):
    data=run(binary,*args,'--test-threads=1')
    report['test_processes'][-1]['ignored']=int(re.search(r'(\d+) ignored;',data)[1])
    names=re.findall(r'^test (\S+)(?: - should panic)? \.\.\.(?! ignored)',data,re.M)
    assert len(names)==int(re.search(r'test result: ok\. (\d+) passed',data)[1]), data[-1800:]
    return names
def probe(deps):
    compile_rs(root/'oracle/probe.rs','probe',deps)
    vectors=run('./probe','vectors')
    assert vectors==(root/'oracle/vectors').read_text(),'Rust vectors changed'
    report['generated']=run('./probe','compare').strip()
    print(report['generated'])
    samples=[list(map(int,l.split())) for l in run('./probe','bench').splitlines()]
    ratios=sorted(k/r for r,k,_ in samples)
    report['timing']=dict(columns=['rust_ns','k_ns','control_rust_ns'],pairs=samples,median_ratio=statistics.median(ratios),range=[min(ratios),max(ratios)])
    print(report['timing'])
def controls(entries,deps):
    binding=Path(env['BINDINGS'])
    source=binding.read_text()
    for entry in entries:
        pat=r'(pub fn '+entry+r'\([^\n]+?\{)'
        source,n=re.subn(pat,r'\1\n    if std::env::var("OMIT").as_deref()==Ok("'+entry+'") { return Ok(Default::default()); }',source)
        assert n==1,entry
    path=work/'skipped.rs'
    path.write_text(source)
    env['BINDINGS']=str(path)
    compile_rs(root/'oracle/probe.rs','skip',deps)
    env['BINDINGS']=str(binding)
    env['OMIT']=''
    run('./skip','control')
    report['skips_refused']=[]
    for entry in entries:
        env['OMIT']=entry
        output=run('./skip','control',reject=True)
        assert 'panicked' in output,entry
        report['skips_refused'].append(entry)
        report['commands'][-1]['command']='OMIT='+entry+' ./skip control'
    del env['OMIT']

import integration
from integration import observe, omit
def save():
    import csv
    pins=json.loads((root/'oracle/samples.json').read_text())
    assert set(pins)=={p.name for p in root.glob('*.lsrk')}
    import sweep
    shared=sweep.inputs()
    report['mutation_inputs']=shared
    report['mutation_samples']={}
    for f in sorted(root.glob('*.lsrk')):
        table=root/'oracle'/(f.stem+'.tsv')
        with table.open() as data: rows=list(csv.DictReader(data,delimiter='\t'))
        source=f.read_text().splitlines()
        assert rows and all(row['file']==f.name and row['source']==source[int(row['line'])-1].strip() for row in rows), f
        survivors=[r for r in rows if r['result']=='SURVIVED']
        assert all(r['result'] in {'refused','SURVIVED'} for r in rows)
        if survivors:
            explanations=(root/'mutation-survivors.tsv').read_text()
            for r in survivors: assert r['file']+'\t'+r['line']+'\t' in explanations
        pin=pins[f.name]
        assert pin['compiler']==env['K_PIN'], ('stale compiler', f)
        hashes={**shared,str(table.relative_to(root)):hashlib.sha256(table.read_bytes()).hexdigest()}
        assert pin['sha256']==hashes, ('stale mutation inputs', f)
        assert pin['fingerprint']==sweep.fingerprint(env['K_PIN'], hashes),f
        report['mutation_samples'][f.name]=dict(compiler=pin['compiler'],fingerprint=pin['fingerprint'],seeded=len(rows),refused=len(rows)-len(survivors),survived=len(survivors),sha256=hashlib.sha256(table.read_bytes()).hexdigest())
    report['seeded_faults']=len((root/'oracle/faults').read_text().splitlines())
    for r in report['commands']:
        r['command']=re.sub(r'\$TARGET/release/[^ ]+/(?:out/)?([\w-]+)$',r'$TARGET/release/.../\1',r['command'])
    report['lines']={str(f.relative_to(root)):len(f.read_bytes().splitlines()) for f in sorted(root.rglob('*')) if f.suffix in {'.rs','.py','.js','.sh','.lsrk'}}
    (root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
artifacts('exact-apple-delivery')

deps='exact_delivery exact_apple_delivery ring sha2 tempfile serde_json'
compile_rs(root/'oracle/bounded.rs','wide_stock',deps)
reference=run('./wide_stock')
assert '7 4294967297 true true ' in reference and '4 4294967297 true true ' in reference
integration.install(work)
compile_rs(root/'oracle/adapter/lib.rs','libmixed.rlib','exact_delivery','--crate-name','mixed','--crate-type','rlib')
env['BINDINGS']=str(work/'port.rs')
probe('exact_apple_delivery exact_delivery')
entries=sorted(name for f in root.glob('*.lsrk')
               for name in re.findall(r'^@export_abi\npub fn (\w+)\(',f.read_text(),re.M)) + ['del_prior']
assert entries and len(entries)==len(set(entries))
report['adapter_entries']=entries
controls(entries,'exact_apple_delivery exact_delivery')
# A direct call to ad_open in probe.rs cannot stand in for an adapter call.
# Keep each public route in a separate process and perturb its result.
compile_rs(root/'oracle/open.rs','open_stock','exact_apple_delivery')
libs['exact_apple_delivery']=str(work/'libmixed.rlib')
compile_rs(root/'oracle/bounded.rs','wide_mixed',deps)
def compare_documents(exe,label):
    actual=observe(work,report,label,'ad_window ad_document ad_publish',lambda:run(exe))
    if actual!=reference:
        from difflib import unified_diff
        raise AssertionError(''.join(unified_diff(reference.splitlines(True),actual.splitlines(True)))[:1500])
    return len(actual.splitlines())
report['document_comparisons']=compare_documents('./wide_mixed','documents')
for entry in ['ad_window','ad_document']:
    omit(report,run,entry,'./wide_mixed')
# Rebuild the public adapter with a deliberately small ABI. No changes to
# the K program, Rust fixture, pointer types or size of the input loans.
limited,guards=re.subn(r'u32::try_from\((\w+\.len\(\))\)',r'u32::try_from(if \1>65536 { usize::MAX } else { \1 })',(work/'observed.rs').read_text())
assert guards>0
(work/'limited.rs').write_text(limited)
env['BINDINGS']=str(work/'limited.rs')
compile_rs(root/'oracle/adapter/lib.rs','liblimited.rlib','exact_delivery','--crate-name','limited','--crate-type','rlib')
libs['exact_apple_delivery']=str(work/'liblimited.rlib')
compile_rs(root/'oracle/bounded.rs','wide_limited',deps)
report['bounded_abi']=dict(limit=65536,guards=guards,comparisons=compare_documents('./wide_limited','limited_documents'))
libs['exact_apple_delivery']=str(work/'libmixed.rlib')
env['BINDINGS']=str(work/'port.rs')
compile_rs(root/'oracle/open.rs','open_mixed','exact_apple_delivery')
report['open_comparisons']={}
for entry in ('open','prior','bootstrap'):
    expected=run('./open_stock',entry,'edge')
    actual=observe(work,report,entry,'ad_open',lambda:run('./open_mixed',entry,'edge'))
    assert actual==expected,entry
    omit(report,run,'ad_open','./open_mixed',entry,'edge',reference=expected)
    count=int(run('./open_stock',entry,'save'))
    assert count>=1_000_000 and int(run('./open_mixed',entry,'check'))==count
    report['open_comparisons'][entry]=count
    (work/('open-'+entry+'.bin')).unlink()
compile_rs(crate/'tests/delivery_host.rs','mixed_test','exact_delivery exact_apple_delivery ring sha2 tempfile serde_json','--test')
report['integrated']=observe(work,report,'delivery','ad_publish ad_open ad_step ad_finish ad_error ad_handle',lambda:tests('./mixed_test'))
omit(report,run,'ad_open','./mixed_test','--exact','apple_c_abi_handles_null_and_empty_inputs_without_ub')
omit(report,run,'ad_error','./mixed_test','--exact','apple_c_abi_handles_null_and_empty_inputs_without_ub')
omit(report,run,'ad_publish','./mixed_test','--exact','apple_c_abi_handles_null_and_empty_inputs_without_ub')
assert report['integrated'] and sorted(report['integrated'])==sorted(report['stock'])
# Discover host-gated cases from the actual Rust source. Never use the
# previous evidence's test count to decide which cases should have run.
source_text=(crate/'tests/delivery_host.rs').read_text()
gated=re.findall(r'#\[cfg\(target_os = "macos"\)\]\s*#\[test\]\s*fn (\w+)',source_text)
assert gated
target_os=next(line.split('"')[1] for line in run('rustc','--print','cfg').splitlines() if line.startswith('target_os='))
report['target_os']=target_os
report['platform_cases']={}
for case in gated:
    ran=case in report['stock']
    assert ran==(target_os=='macos') and ran==(case in report['integrated'])
    report['platform_cases'][case]={'requires':'target_os=macos','status':'passed in both' if ran else 'not run on '+target_os}
save()
