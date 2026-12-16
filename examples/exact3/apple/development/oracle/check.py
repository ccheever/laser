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
    msg=run(laser,'build','replay.lsrk','--target=wasm32','--lean','--dev' if sample else '--release','-o','replay.wasm')
    count=int(run('node',root/'oracle/wasm.js').strip())
    assert count==s.count('pub fn test_') and count>0
    return dict(tests=count,lean=re.search(r'LEAN (\d+/\d+)',msg)[1])
def build(s,tests):
    (work/'port.lsrk').write_text(s)
    # The owner driver emits no Lean totals. Count sites on exactly the
    # same portable source and record the native owner build separately.
    msg=run(laser,'build','port.lsrk','--release','--lean','--static-lib','libportable.a')
    report['owner_build']=run(laser,'build','port.lsrk','--owner','TicketHistory','--release','--lean','--emit-abi','.', '--static-lib','libport.a')
    shutil.copyfile(root/'index.lsrk',work/'index.lsrk')
    report['index_build']=run(laser,'build','index.lsrk','--owner','CallIndex','--release','--lean','--emit-abi','.', '--static-lib','libindex.a')
    with (work/'port.rs').open('a') as binding:
        print('pub mod call_index {',(work/'index.rs').read_text(),'}',sep='\n',file=binding)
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
        orig,mut=line.replace(r'\n','\n').split(' => ')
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
    args=['rustc','--edition=2021','-O',src,'-o',dst,'-L',work,'-lstatic=port','-lstatic=index',*flags]
    for d in sorted(dirs): args+=['-L','dependency='+str(d)]
    for dep in deps.split(): args+=['--extern',dep+'='+libs[dep]]
    run(*args)
    report['commands'][-1]['command']='rustc --edition=2021 -O '+Path(src).name+' '+' '.join(flags)+' --extern ['+deps+'] -lstatic=port -lstatic=index'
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
    # Reproduce ABI overflow at small sizes in this control binary only.
    source,guards=re.subn(r'u32::try_from\((\w+\.len\(\))\)',r'u32::try_from(if \1>65536 { usize::MAX } else { \1 })',source)
    assert guards>0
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
    report['bounded_abi']={'limit':65536,'guards':guards,'comparisons':int(run('./skip','wide'))}
    assert report['bounded_abi']['comparisons']>0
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
artifacts('exact-apple-development',('--features','app-calls'))
compile_rs(root/'oracle/history.rs','history','')
report['history_comparisons']=int(run('./history'))
assert report['history_comparisons']>0
compile_rs(root/'oracle/index.rs','index_test','')
report['index_comparisons']=int(run('./index_test'))
assert report['index_comparisons']>=1_000_000
probe('sha2')
entries=sorted(name for f in root.glob('*.lsrk')
               for name in re.findall(r'^@export_abi\npub fn (\w+)\(',f.read_text(),re.M))
assert entries and len(entries)==len(set(entries))
report['adapter_entries']=entries
controls(entries,'sha2')
integration.install(work)
src=work/'mixed'
if src.exists(): shutil.rmtree(src)
shutil.copytree(crate/'src',src)
import adapter.overlay
adapter.overlay.install(src,root/'oracle/adapter')
original=(src/'selections.rs').read_text()
(src/'selections.rs').write_text((root/'oracle/adapter/selections.rs').read_text()+'\n#[cfg(test)]\nuse sha2::{Digest,Sha256};\n'+original[original.index('#[cfg(test)]'):])
with (src/'lib.rs').open('a') as f: print('\ninclude!(env!("BINDINGS"));',file=f)
deps='exact_apple_session exact_apple_images exact_engine_api exact_loader exact_schema exact_session_host exact_style exact_plan exact_core_engine exact_scene serde_json sha2'
compile_rs(src/'lib.rs','mixed_test',deps,'--test')
report['integrated']=observe(work,report,'listener','history_cancellations history_search history_retire history_retired history_issue history_locate dev_bind dev_missing dev_disposition dev_design dev_submit dev_plan_status',lambda:tests('./mixed_test'))
omit(report,run,'dev_submit','./mixed_test','--exact','reply_tests::plan_flags_derive_runtime_bits_without_info_plist')
omit(report,run,'history_cancellations','./mixed_test','--exact','reply_tests::legacy_owner_can_retry_with_the_outstanding_record')
omit(report,run,'history_issue','./mixed_test','--exact','reply_tests::legacy_owner_can_retry_with_the_outstanding_record')
omit(report,run,'history_locate','./mixed_test','--exact','reply_tests::legacy_owner_can_retry_with_the_outstanding_record')
assert any('checked_metadata' in case for case in report['integrated'])
assert sorted(report['integrated'])==sorted(report['stock'])
import adapter.calls
adapter.calls.install(src,root/"oracle/adapter")
default=report.pop('stock')
libs.clear()
dirs.clear()
env['RUSTFLAGS']='--cfg exact_app_calls'
artifacts('exact-apple-development',('--features','app-calls'))
report['calls_flags']=env['RUSTFLAGS']
report['calls_stock']=report.pop('stock')
report['stock']=default
compile_rs(src/'lib.rs','calls_test',deps+' serde','--test','--cfg','exact_app_calls')
report['calls_integrated']=observe(work,report,'app_calls','index_slot index_ordered dev_held dev_sequence dev_settle',lambda:tests('./calls_test'))
for entry in ['index_slot','index_ordered']:
    omit(report,run,entry,'./calls_test','a_mistyped_call_reply_keeps_its_cause_in_inspection')
omit(report,run,'dev_settle','./calls_test','a_mistyped_call_reply_keeps_its_cause_in_inspection')
assert sorted(report['calls_integrated'])==sorted(report['calls_stock'])
assert any('mistyped' in t for t in report['calls_stock'])
wire=(root/'oracle/wire_probe.rs').read_text().replace('// INSERT WRITER',(root/'oracle/adapter/writer.rs').read_text())
(work/'wire.rs').write_text('#[path="mixed/calls_wire.rs"] mod calls_wire;\n'+wire)
compile_rs('wire.rs','wire_test','serde serde_json exact_engine_api exact_scene')
report['wire_comparisons']=int(observe(work,report,'wire','dev_tickets dev_batch',lambda:run('./wire_test')))
assert report['wire_comparisons']>=1_000_000
for entry in ['dev_tickets','dev_batch']:
    omit(report,run,entry,'./wire_test')
env['RUSTFLAGS']='--cfg exact_native'
env['CARGO_TARGET_DIR']=str(target/'native')
libs.clear()
dirs.clear()
default=report.pop('stock')
artifacts('exact-apple-development',('--features','app-calls'))
report['native_stock']=report.pop('stock')
report['stock']=default
report['native_flags']=env['RUSTFLAGS']
compile_rs(src/'lib.rs','native_test',deps,'--test','--cfg','exact_native')
report['native_integrated']=observe(work,report,'native','dev_disposition dev_design dev_plan_status',lambda:tests('./native_test'))
assert sorted(report['native_integrated'])==sorted(report['native_stock'])
alert=next(t for t in report['native_stock'] if 'resident_alert' in t)
assert observe(work,report,'native_alert','dev_disposition',lambda:tests('./native_test','--exact',alert))==[alert]
save()
