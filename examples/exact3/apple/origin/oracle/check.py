"""Build K independently, query the pinned Rust bodies and compare their answers."""
import audit, providers, fifo, integration, seeds, start
import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
work = Path(os.environ['TMPDIR']).resolve()
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
report = dict(host=platform.platform(), compiler=os.environ['K_PIN'],
              rust_pin=os.environ['EXACT3_PIN'], commands=[])

def run(args, cwd=work, rung=0, negative=False, env=None):
    args = list(map(str,args))
    cmd = ' '.join(args).replace(laser,'$LASER').replace(str(root),'$PORT').replace(str(work),'$TMPDIR')
    cmd = cmd.replace(os.environ.get('RUST_TREE','/unused/'),'$RUST_TREE')
    if args[0] in ('rustc','rustdoc') and '--extern' in args:
        cmd = cmd.split('--extern')[0]+'[Cargo artifacts]'
    row = dict(command=cmd,rung=rung)
    print(cmd, flush=True)
    report['commands'].append(row)
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True, env=env)
    row['exit'] = p.returncode
    if (p.returncode==0)==negative:
        print(p.stdout[-2000:],p.stderr[-4000:])
        raise RuntimeError(cmd)
    return p.stdout

def section(path, start, stop):
    s=Path('vendor',path+'.lsrk').read_text()
    i=s.index(start)
    return s[i:s.index(stop,i)]

def source():
    return '\n'.join([
        section('engine/origin-state/time','const OS_MAX_CLOCK','const OS_SEED'),
        section('engine/origin-state/time','pub fn os_clock','@export_abi'),
        Path('vendor/engine/origin/types.lsrk').read_text(),
        section('engine/origin/links','fn eo_from_bits','// Plan facts'),
        section('engine/origin/links','pub fn eo_unbits','// Digests'),
        section('apple/links','pub fn apple_links_create','// BorderGrid'),
        Path('vendor/apple/links.lsrk').read_text().split('// Probe the plan')[1].split('\n',1)[1],
        section('store/file-host/native/native','pub fn fh_partition_segment','@export_abi'),
        Path('lib.lsrk').read_text(),
        Path('collection.lsrk').read_text(),
        section('base/text','pub fn base_scalar','// Case data'),
        providers.presentation(),
        Path('location.lsrk').read_text(),
        Path('queue.lsrk').read_text(),
        Path('presentation.lsrk').read_text(),
        Path('begin.lsrk').read_text(),
        Path('attempt.lsrk').read_text(),
        Path('directory.lsrk').read_text(),
        providers.take('store/collection-api/messages','CA_UNICODE ca_escape_debug'),
        Path('diagnostic.lsrk').read_text(),
        Path('clock.lsrk').read_text()
    ])

def graph(src):
    imports=re.findall(r'^from .*\n',src,re.M)
    return ''.join(imports)+re.sub(r'^from .*\n','',src,flags=re.M)

def build(src):
    file=work/'queue.lsrk'
    # Owner code must be in the entry. Keep the shared record as an import.
    queue=Path('queue.lsrk').read_text()
    owner=Path('owner.lsrk').read_text()
    assert queue.splitlines()[0]==owner.splitlines()[0]
    file.write_text(queue+'\n'+owner.split('\n',1)[1])
    report['joined']={'owner':audit.joined(file.read_text()),'lib':audit.joined(src)}
    if (work/'qabi').exists(): shutil.rmtree(work/'qabi')
    q=json.loads(run([laser,'build',file,'--owner','AoQueue','--release','--lean','--emit-abi',work/'qabi',
                      '--static-lib',work/'libqueue.a','--json'],rung=1))
    assert q['verification_mode']=='lean4'
    a=q['lean_ir']['approved']
    report['queue_lean']=dict(approved=a,residual=q['lean_ir']['total']-a)
    if mode=='owner': return
    file=work/'ao.lsrk'
    file.write_text(graph(src))
    abi=work/'abi'
    if abi.exists(): shutil.rmtree(abi)
    b=json.loads(run([laser,'build',file,'--release','--lean','--emit-abi',abi,
                      '--static-lib',work/'libao.a','--json'],rung=1))
    assert b['verification_mode']=='lean4'
    report['lean']=dict(approved=b['lean_approved'],residual=b['lean_total']-b['lean_approved'])

def replay(rows,private=True):
    tests=[]
    for i,line in enumerate(rows):
        kind,*a=line.split()
        if kind=='boot':
            expr=f'ao_boot(offset: f64_from_bits({a[0]}), elapsed: f64_from_bits({a[1]}))=={a[2]}'
        else:
            import replay as generator
            tests.append(f'pub fn test_ao_{kind}_{i}() -> bool:\n\t'+generator.case(kind,a)+'\n')
            continue
        tests.append(f'pub fn test_ao_{kind}_{i}() -> bool:\n\treturn {expr}\n')
    if not private: return '\n'.join(tests)
    return '\n'.join(tests)+Path('oracle/attempt.lsrk').read_text()+Path('oracle/diagnostic.lsrk').read_text()+Path('oracle/begin.lsrk').read_text()+Path('oracle/presentation.lsrk').read_text()+'\n'+Path('oracle/private.lsrk').read_text()+Path("oracle/queue.lsrk").read_text()

def test(src,negative=False):
    file=work/'ao_tests.lsrk'
    file.write_text(graph(src))
    env=os.environ.copy()
    if sys.platform=='darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    res=json.loads(run([laser,'test',file,'--json'],rung=2,negative=negative,env=env))
    assert res['test_report_version']==2 and res['entry_errors']==0
    entry,=res['entries']
    assert entry['status']=='complete' and Path(entry['path'])==file
    expected=re.findall(r'^(?:pub )?fn (test_\w+)\(',src,re.M)
    assert sorted(t['name'] for t in entry['tests'])==sorted(expected)
    assert all(t['status'] in ('passed','failed') for t in entry['tests'])
    assert sum(t['status']=='failed' for t in entry['tests'])==res['failed']
    assert res['passed']+res['failed']==len(expected)>0
    if negative:
        assert not res['ok'] and res['failed']>0
        return res['failures']
    assert res['ok'] and res['passed']==src.count('pub fn test_ao_')
    assert set(res['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    report['test_report_version']=res['test_report_version']
    report['tests']=res['passed']
    report['arms']=res['arms']

def artifacts(tree,features):
    args=['cargo','test','--locked','--offline','--no-run','--lib','-p','exact-apple-origin','--message-format=json']
    if features: args+=['--features',','.join(features)]
    data=run(args,tree)
    libs={}
    active=None
    paths=set()
    for line in data.splitlines():
        item=json.loads(line)
        if item['reason']!='compiler-artifact': continue
        if item['target']['name']=='exact_apple_origin': active=item['features']
        for path in item['filenames']:
            if path.endswith(('.rlib','.dylib','.so')):
                libs[item['target']['name']]=Path(path)
                paths.add(Path(path).parent)
    assert active is not None
    return libs,paths,active

def overlay(tree,features,additions,adapt=False,optimized=False,native=False):
    # Resolve Cargo's actual dependency filenames for each feature selection.
    libs,paths,active=artifacts(tree,features)
    crate=tree/'apple/origin'
    out=work/'overlay'
    if out.exists(): shutil.rmtree(out)
    shutil.copytree(crate,out)
    args=['rustc','--test','--edition=2021','--crate-name','exact_apple_origin',out/'src/lib.rs','-o',work/'suite']
    if adapt:
        from adapter.install import install
        start.carrier(work,libs,paths,run)
        install(out,work)
        if not optimized: integration.trace(work,out)
        for rel in ['src/startup_tests.rs', 'tests/support/identifiers.rs', 'tests/support/timer.rs','tests/support/thread_probe.rs']:
            assert (crate/rel).read_bytes()==(out/rel).read_bytes()
        assert (out/'src/directory.rs').read_text().split('mod tests {')[1].startswith((crate/'src/directory.rs').read_text().split('mod tests {')[1])
        args+=['-Ldependency='+str(work),'-Lnative='+str(work),'-lstatic=ao','-lstatic=queue']
    for name,addition in additions.items():
        with (out/'src'/name).open('a') as f: f.write('\n'+addition)
    if 'startup-probe' in active and sys.platform.startswith('linux'):
        args+=['-C','link-arg='+str(work/'libmain_thread.a')]
    if native: args+=integration.FLAGS.split()
    if optimized: args.append("-O")
    for feature in active: args+=['--cfg',f'feature="{feature}"']
    for name in re.findall(r'^([\w-]+) = [\{"\d]',(crate/'Cargo.toml').read_text(),re.M):
        name=name.replace('-','_')
        if name in libs: args+=['--extern',name+'='+str(libs[name])]
    for d in sorted(paths): args+=['-L','dependency='+str(d)]
    env=dict(os.environ,CARGO_MANIFEST_DIR=str(crate))
    run(args,cwd=crate,env=env)
    if adapt and not features and not optimized and not native: report['adapter_docs']=integration.docs(work,args,run,env)
    return work/'suite'

def harvest(tree):
    exe=overlay(tree,[],{'collection.rs':Path('oracle/collection.rs').read_text(),
                    'directory.rs':Path('oracle/directory.rs').read_text(),'presentation.rs':'use exact_engine_api::scroll_observation as scroll;\n'+Path('oracle/view.rs').read_text(),'attempt.rs':'''fn remaining(time: Option<std::time::Duration>) -> u64 {
    time.unwrap_or_default().as_nanos() as u64
}
unsafe fn host_path(p: *const std::ffi::c_char) -> std::path::PathBuf {
    std::path::PathBuf::from(std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned())
}
'''+Path('oracle/attempt.rs').read_text()+Path('oracle/host.rs').read_text(),'lib.rs':Path('oracle/product.rs').read_text(),'clock.rs':Path('oracle/clock.rs').read_text()})
    log=run([exe,'ao_samples','--nocapture','--test-threads=1'],tree,2,env=dict(os.environ,TZ='UTC-2'))
    rows=re.findall(r'AO (.+)',log)
    assert rows
    path=Path('oracle/vectors.txt')
    assert rows==path.read_text().splitlines()
    return rows

def generated(tree):
    libs,paths,_=artifacts(tree,[])
    args=['rustc','-O','--edition=2021','generated.rs','-Lnative=.','-lstatic=ao',
          '--extern','exact_store_file_host='+str(libs['exact_store_file_host']),
          '--extern','exact_apple_session='+str(libs['exact_apple_session'])]
    for d in sorted(paths): args+=['-L','dependency='+str(d)]
    for name in ('exact_engine_api','exact_scene','exact_location'):
        args+=['--extern',name+'='+str(libs[name])]
    shutil.copyfile('oracle/adapter/window.rs',work/'window.rs')
    clock=(tree/'apple/origin/src/clock.rs').read_text()
    limit=(tree/'engine/origin-state/src/time.rs').read_text()
    originals=[re.search('pub const MAX_CLOCK_MS:.*',limit).group()]
    originals+=[re.search('fn '+n+r'\(.*?\n}',clock,re.S).group()
                for n in ('boot_clock','bracket_wall')]
    (work/'generated.rs').write_text('\n'.join(originals+[Path('oracle/floats.rs').read_text(),
                                                       Path('oracle/generated.rs').read_text()]))
    run(args)
    n,converted,invalid,floats,scalars,registry=map(int,run([work/'generated'],rung=2).split())
    assert n>=1000000
    report['generated']=dict(per_entry=n,rewritten=converted,invalid_utf8=invalid,float_triples=floats,debug_scalars=scalars,registry_updates=registry)

def wasm(suite):
    (work/'wt.lsrk').write_text(graph(suite).replace('pub fn test_ao_', '@export_abi\npub fn test_ao_'))
    run([laser,'build','wt.lsrk','--release','--lean','--target=wasm32','-o','test.wasm'],rung=2)
    report['wasm']=int(run(['node',root/'oracle/wasm.js','test.wasm'],rung=2))
    assert report['wasm']==report['tests']

def vendor():
    latest=max(Path('../../base/snapshot').glob('[0-9][0-9][0-9]'))
    for path in sorted(p for p in Path('vendor').rglob('*') if p.is_file()):
        rel=path.relative_to('vendor')
        ref=latest/path.name if rel.parts[0]=='base' else Path('../..')/rel
        if path.read_bytes()!=ref.read_bytes(): raise ValueError(str(path)+' differs from '+str(ref))
        if rel.parts[0]=='base': print(path,'snapshot',latest.name)
    report['snapshot']=latest.name
    report['vendor_files']=sum(p.is_file() for p in Path('vendor').rglob('*'))

def sample(src):
    # Compile each isolated mutant with the focused input generator.
    file=work/'sample.lsrk'
    file.write_text(graph(src).replace('pub fn test_ao_', '@export_abi\npub fn test_ao_'))
    run([laser,'build',file,'--lean','--target=wasm32','-o','sample.wasm'],rung=2)
    count=int(run(['node',root/'oracle/wasm.js','sample.wasm'],rung=2))
    assert count==src.count('pub fn test_ao_') and count>0

def mutate():
    import mutations
    report['kmutate']=mutations.refresh(source,replay,work,root,run)
    print(report['kmutate'],flush=True)

def main():
    if mode=='mutate': return mutate()
    shutil.copyfile('types.lsrk',work/'types.lsrk')
    shutil.copyfile('vendor/apple/types.lsrk',work/'apple_types.lsrk')
    src=source()
    if mode=='sample':
        import focus
        if sys.argv[2]=='fifo': return sample(fifo.source())
        return focus.focused(sys.argv[2],src,replay,sample)
    if mode in ('view','url','clock','begin','directory','collection','diagnostic','attempt','lib'):
        import focus
        return focus.focused(mode,src,replay,test)
    if mode=="fifo": return test(fifo.source())
    if mode=='seeds':
        return seeds.check(src,replay(Path('oracle/vectors.txt').read_text().splitlines()),test,report)
    if mode=='replay':
        test(src+replay(Path('oracle/vectors.txt').read_text().splitlines()))
        return
    build(src)
    if mode!='owner': start.build(work,laser,run,report)
    if mode=='build': return
    if mode!='owner': vendor()
    report["native_owner_rows"]=fifo.owner(work,run)
    if mode=='owner': return
    tree=Path(os.environ.get('RUST_TREE') or os.environ['EXACT3_BASE']).resolve()
    os.environ['RUST_TREE']=str(tree)
    report['rustc']=run(['rustc','--version']).strip()
    if sys.platform.startswith('linux'):
        run(['cc','-c',root/'oracle/linux.c','-o','main_thread.o'])
        run(['ar','rcs','libmain_thread.a','main_thread.o'])
        host_flag='-Clink-arg='+str(work/'libmain_thread.a')
        os.environ['RUSTFLAGS']=(os.environ.get('RUSTFLAGS','')+' '+host_flag).strip()
        report['probe_host']='Linux gettid == getpid'
    if mode=="bench":
        import bench
        bench.measure(tree,work,run)
        return bench.integrated(tree,work,overlay)
    if mode=='generated': return generated(tree)
    if mode=='native':
        return integration.native(tree,work,run,overlay,report,[])
    if mode in ('integrated','matrix'):
        integration.run_matrix(tree,work,run,overlay,report,compact=True)
        (work/'integrated-tests.json').write_text(json.dumps(report,indent=2)+'\n')
        print(report['integration'])
        return
    rows=harvest(tree)
    from collections import Counter
    report['vectors']=len(rows)
    report['vector_groups']=Counter(row.split()[0] for row in rows)
    suite=src+replay(rows)
    report['joined']['startup']=audit.joined((work/'ost.lsrk').read_text())
    report['joined']['suite']=audit.joined(suite)
    test(suite)
    wasm(suite)
    generated(tree)
    audit.bypass(work,run,report)
    seeds.check(src,replay(rows),test,report)
    integration.run_matrix(tree,work,run,overlay,report)
    import csv
    with Path('coverage.csv').open() as f:
        ledger=list(csv.DictReader(f))
    files={str(p.relative_to(tree)) for p in (tree/'apple/origin').rglob('*.rs')}
    assert len(files)==len(ledger) and files=={row['rust_path'] for row in ledger}
    for row in ledger:
        assert sum(1 for _ in (tree/row['rust_path']).open())==int(row['rust_lines'])
        assert all(Path(k).exists() for k in row['k_paths'].split())
        assert int(row['rung'])<=2
    report['coverage']={str(i):sum(int(r['rung'])==i for r in ledger) for i in range(5)}
    mutate()
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__': main()
