import os, sys, json, shutil, platform, hashlib, subprocess, lzma, re
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
API=Path(os.environ.get('LISTS_API',ROOT.parent)).resolve()
sys.path.append(str(API/'oracle'))
import workspace as ws
import run as core
os.chdir(ROOT)
core.SOURCES=[API/p for p in core.SOURCES]
OUT=ws.OUT=core.OUT=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'layout-lists'
OUT.mkdir(exist_ok=True,parents=True)
os.environ['TMPDIR']=str(OUT)
RUST=ws.RUST
LASER=core.LASER

def harvest():
    # Preserve Cargo freshness when repeating a byte-identical instrumentation.
    old={}
    for name in ['lib.rs','space.rs','child_list.rs','list_wire.rs']:
        path=OUT/'observed/layout/api/src'/name
        if path.is_file(): old[path]=(path.read_bytes(),path.stat().st_mtime_ns)
    work=ws.mirror('observed')
    src=work/'layout/api/src'
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod list_wire;\n')
    path=src/'list_wire.rs'
    shutil.copyfile('oracle/wire.rs',path)
    with path.open('a') as f:
        f.write("""
pub fn observe_item(v:PlacedChild) {
    observe(vec![v.offset.x.raw() as u32 as u64,v.offset.y.raw() as u32 as u64,v.fragment.0 as u64]);
}
pub fn observe(a: Vec<u64>) {
    use std::{io::Write,fs::OpenOptions};
    let Some(path)=std::env::var_os("LIST_TRACE") else {return};
    let line=format!("{}\\n",a.iter().map(u64::to_string).collect::<Vec<_>>().join(" "));
    OpenOptions::new().append(true).open(path).unwrap().write_all(line.as_bytes()).unwrap();
}
""")
    path=src/'space.rs'
    path.write_text(ws.method(path.read_text(),'normalize_for',
        'crate::list_wire::observe(crate::list_wire::encode(self,deps,hints));'))
    path=src/'child_list.rs'
    code=path.read_text().replace('items.into_iter().peekable()', 'items.into_iter().inspect(|v|crate::list_wire::observe_item(*v)).peekable()')
    code=ws.method(code,'push_inner','crate::list_wire::observe_item(child);')
    code=ws.method(code,'replace','crate::list_wire::observe_item(item);')
    path.write_text(code)
    for path,(prior,stamp) in old.items():
        if prior==path.read_bytes(): os.utime(path,ns=(stamp,stamp))
    log=OUT/'trace'
    log.write_text('')
    result=ws.suite(work,'exact-layout','--','--include-ignored',env={'LIST_TRACE':str(log)})
    observed=log.read_text().splitlines()
    lines=[x for x in observed if len(x.split())==44]
    placed=[x for x in observed if len(x.split())==3]
    assert placed and lines and len(placed)+len(lines)==len(observed)
    (OUT/'placed').write_text('\n'.join(sorted(set(placed)))+'\n')
    result.update(child_calls=len(placed),child_values=len(set(placed)))
    (OUT/'inputs').write_text('\n'.join(sorted(set(lines)))+'\n')
    result.update(calls=len(lines),unique=len(set(lines)))
    return result

if __name__=='__main__' and sys.argv[1:]==['harvest']:
    print(harvest())
    sys.exit()

def command(*args,cwd=OUT,**kw):
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,text=True,**kw)
    if p.returncode:
        print(p.stdout[-3000:])
        p.check_returncode()
    return p.stdout

def join():
    return core.join()+'\n'+'\n'.join(Path(f).read_text() for f in Path('SOURCES').read_text().split())+'\n'

def generate():
    flags=core.rust()
    command('rustc',*flags,ROOT/'oracle/make.rs','-o',OUT/'make',cwd=RUST)
    command(OUT/'make')
    data=(OUT/'cases').read_bytes()
    assert data and len(data)%648==0
    return data

def tests(data, folder=OUT):
    s=Path('oracle/replay.lsrk').read_text()
    trace=(folder/'intern').read_bytes()
    lit=''.join(rf'\x{x:02x}' for x in trace)
    s+=f'\npub fn test_la_lists_intern() -> u32:\n\tfacets fuel\n\treturn la_lists_interner_cases(b"{lit}")\n'
    s+=Path('oracle/lane_test.lsrk').read_text()
    lane=(folder/'lanes').read_bytes()
    lit=''.join(rf'\x{x:02x}' for x in lane)
    s+=f'\npub fn test_la_lists_lane_items() -> u32:\n\tfacets fuel\n\treturn la_lists_lane_trace(b"{lit}")\n'
    hashes=(folder/'hashes').read_bytes()
    assert data and len(data)%648==0 and len(hashes)==8*(len(data)//648)
    data=b''.join(data[i*648:(i+1)*648]+hashes[i*8:(i+1)*8] for i in range(len(data)//648))
    for i in range(0,len(data),656*64):
        block=data[i:i+656*64]
        lit=''.join(f'\\x{x:02x}' for x in block)
        s+=f'\npub fn test_la_lists_spaces_{i}() -> bool:\n\tfacets fuel\n\treturn la_lists_cases(data: b"{lit}", count: {len(block)//656})\n'
    from traces import child_tests
    s+=Path('oracle/child_test.lsrk').read_text()+'\n'+child_tests(folder)[0]
    # Every ABI call of the sampled child matrix, with K's verified answers.
    import abi_trace
    abi=''.join(Path('oracle',f+'.lsrk').read_text() for f in ['probe','lane_abi','child_abi'])
    s+=abi_trace.k_replay(abi)[0]
    for profile in ('release','debug','streams','suite'):
        data=lzma.decompress(Path(f'oracle/abi-{profile}.xz').read_bytes())
        for i,block in enumerate(abi_trace.chunks(data)):
            lit=''.join(rf'\x{x:02x}' for x in block)
            s+=f'\npub fn test_la_lists_abi_{profile}_{i}() -> u32:\n\tfacets fuel\n\treturn la_abi_replay(data: b"{lit}")\n'
    return s

def vectors(src):
    # All inputs come from this copy. The lead supplies only its shared
    # types, vendored units and core, via LISTS_API in a kmutate copy.
    import tempfile
    from mutate import focus
    with tempfile.TemporaryDirectory(dir=OUT) as tmp:
        folder=Path(tmp)
        for key in ['intern','lanes','hashes','children','drain']:
            (folder/key).write_bytes(Path('oracle',key+'.bin').read_bytes())
        (folder/'groups').write_bytes(lzma.decompress(Path('oracle/groups.xz').read_bytes()))
        data=lzma.decompress(Path('oracle/vectors.xz').read_bytes())
        source=focus(src+tests(data,folder),'')
        entry='\npub fn la_lists_run() -> u32:\n\tfacets fuel\n'
        names=re.findall(r'(?m)^pub fn (test_la_lists_\w+)\(\) -> (\w+):',source)
        assert names
        for index,(name,kind) in enumerate(names,1):
            cond='not '+name+'()' if kind=='bool' else name+'()!=0'
            entry+=f'\tif {cond}: return {index}\n'
        path=folder/'vectors.lsrk'
        path.write_text(source.replace('pub fn ','fn ')+entry+'\treturn 0\n')
        value=int(command(LASER,'run',path,'--entry','la_lists_run',cwd=folder))
        if value:
            raise RuntimeError(names[value-1][0])
        print(len(names),'committed vector and private tests passed')

def wasm_replay(source, expected):
    # Export the actual Pilot test entry points. Node reads the value only
    # on success. A boolean uses the low byte of an otherwise zero word.
    tests=re.findall(r'(?m)^pub fn (test_la_lists_\w+)\(\) -> (\w+):',source)
    assert len(tests)==expected
    (OUT/'exports.json').write_text(json.dumps([(name,int(kind=='bool')) for name,kind in tests]))
    path=OUT/'tests.lsrk'
    path.write_text(source.replace('pub fn test_la_lists_','@export_abi\npub fn test_la_lists_'))
    core.build(path,'wasm32',['-o',OUT/'tests.wasm','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576'])
    count=int(command('node',ROOT/'oracle/wasm.mjs'))
    assert count==expected
    return count


def main(e):
    from groups import read_source
    def names(sources):
        # The lead's groups.names moved into its module linker; keep the
        # same duplicate and unresolved-call diagnosis for this join.
        declarations={}
        calls=set()
        for path in sources:
            src=re.sub(r"//[^\n]*","",read_source(path))
            for symbol in re.findall(r"^(?:pub )?(?:fn|const|record|slab|sum|owner) +(\w+)",src,re.M):
                if symbol in declarations:
                    raise ValueError(f"{symbol} defined in {path} and {declarations[symbol]}")
                declarations[symbol]=path
            calls.update(re.findall(r"\b((?:la_|lu_|base_|La[A-Z])\w*)\(",src))
        missing=sorted(calls-declarations.keys())
        if missing:
            raise ValueError(f"unresolved joined calls {missing}")
        return len(declarations)
    from traces import child_tests
    import mutate
    from adapter.integrate import adapt
    from bench import bench

    files=[*core.SOURCES,*map(Path,Path('SOURCES').read_text().split())]
    snapshots=Path(os.environ.get('BASE_SNAPSHOTS',API.parents[1]/'base/snapshot'))
    table=(API/'vendor/base/table.lsrk').read_bytes()
    if snapshots.is_dir():
        versions={p.parent.name:hashlib.sha256(p.read_bytes()).hexdigest()
                  for p in snapshots.glob('[0-9]*/table.lsrk')}
    else:
        # The lead copies only layout/api for each group. Its parent gate
        # checks the actual snapshots before it creates the isolated copy.
        versions=json.loads(Path('oracle/table-snapshots.json').read_text())
    matches=sorted(v for v,digest in versions.items() if digest==hashlib.sha256(table).hexdigest())
    assert matches and matches[-1]==max(versions), ('stale shared table',matches)
    print('Shared vendor/base/table.lsrk matches base snapshots', ', '.join(matches))
    e['base_table']=dict(matches=matches,sha256=hashlib.sha256(table).hexdigest())
    e['production_symbols']=names(files)
    e['production_sha256']=hashlib.sha256(join().encode()).hexdigest()
    src=join()+''.join(Path('oracle',f+'.lsrk').read_text() for f in ['probe','lane_abi','child_abi'])
    if mode=='vectors': return vectors(src)
    path=OUT/'lists.lsrk'
    path.write_text(src)
    if mode=='source': return
    e['rung1']={'commands':[
        'laser verify lists.lsrk --target={native64,wasm32} --lean --json',
        'laser build lists.lsrk --release --lean --target=native64 --emit-abi . --static-lib liblists.a',
        'laser build lists.lsrk --release --lean --target=wasm32 -o lists.wasm']}
    for target in ['native64','wasm32']:
        e['rung1'][target]=core.verify(path,target)
        args=['--emit-abi',OUT,'--static-lib',OUT/'liblists.a'] if target=='native64' else ['-o',OUT/'lists.wasm']
        core.build(path,target,args)
    if mode=='build': return
    if mode=='matrix':
        from adapter.integrate import prepare
        from adapter.matrix import compare
        work,env,_=prepare(ws,command,core)
        return compare(ws,command,core,work,env)
    if mode=='adapter':
        harvest()
        generate()
        return adapt(ws,command,core)
    if mode=='bench': return bench(command,core,OUT,RUST)
    trace=harvest()
    data=generate()
    replay=OUT/'replay.lsrk'
    replay.write_text(src+tests(data))
    result=json.loads(command(LASER,'test',replay,'--json','--native-timeout-ms','3600000'))
    print({k:v for k,v in result.items() if k!='entries'})
    assert result['ok'] and result['passed'] and not result['failed'] and not result['entry_errors']
    assert [x['status'] for x in result['entries']]==['complete']
    assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    e['rung2']=r=dict(commands=[
        'CARGO_PROFILE_RELEASE_LTO=false cargo build --offline --locked --release -p exact-layout --message-format=json',
        'rustc --edition=2024 -Copt-level=3 -Cpanic=abort -Ccodegen-units=1 oracle/make.rs --extern exact_layout=<rlib> -o make',
        './make','laser test replay.lsrk --json --native-timeout-ms 3600000','node oracle/check.mjs',
        'laser build tests.lsrk --target=wasm32 --release --lean -o tests.wasm --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576',
        'node oracle/wasm.mjs','laser test changed.lsrk --json per control and executable mutation'],
        harvest=trace,tests=result)
    r['wasm_normalization']=int(command('node',ROOT/'oracle/check.mjs'))
    r['wasm_tests']=wasm_replay(replay.read_text(),result['passed'])
    r['traces']={}
    for name,width in [('cases',648),('hashes',8),('intern',20),('lanes',44),('children',104),('drain',12),('groups',None)]:
        raw=(OUT/name).read_bytes()
        if width:
            assert raw and len(raw)%width==0
        if name in ['cases','groups']:
            ref='vectors' if name=='cases' else name
            assert raw==lzma.decompress(Path('oracle',ref+'.xz').read_bytes()),name
        else:
            assert raw==Path('oracle',name+'.bin').read_bytes(),name
        count=len(raw)//width if width else child_tests(OUT)[1]
        r['traces'][name]=dict(count=count,sha256=hashlib.sha256(raw).hexdigest())
    audit=(OUT/'audit').read_bytes()
    assert audit==lzma.decompress(Path('oracle/audit.xz').read_bytes())
    if mode=='quick': return
    assert trace['child_values']==r['traces']['groups']['count']
    assert r['wasm_normalization']==r['traces']['cases']['count']
    r['rejected']=mutate.reject(LASER,OUT,replay.read_text())
    r['mutations_rejected']=len(r['rejected'])
    suites,skipped,edges,matrix=adapt(ws,command,core)
    audit_result=dict(sha256=hashlib.sha256(audit).hexdigest(),bytes=len(audit))
    e['rung3']={'suites':suites,'child_matrix':matrix,'release_edges':edges,'skip_faults':skipped,'audit':audit_result,'scope':'space.rs, lanes.rs, child_list.rs',
        'commands':['rustc --edition=2024 --crate-type=rlib --crate-name=lists_k -Copt-level=3 instrumented.rs -Lnative=. -lstatic=lists',
                    'CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_PANIC=unwind cargo build --offline --locked --release -p exact-layout --message-format=json for both flags.rs arms',
                    'rustc --edition=2024 -Copt-level=3 -Cpanic=unwind -Ccodegen-units=1 oracle/flags.rs --extern exact_layout=<rlib>',
                    'cargo build --offline --locked -p exact-layout --message-format=json for dev and --release with unwind, both arms',
                    'rustc --edition=2024 -Cpanic=unwind oracle/child_matrix.rs with matching debug assertions, compare full streams and inject LISTS_POINT_FAULT=status,offset',
                    'cargo tree --offline --locked -p exact-layout-grid',
                    'relink oracle/make.rs --cfg lists_adapter against adapted exact-layout, compare eight streams, rerun with LISTS_SKIP for each binding']}
    assert e['rung3']['suites'][0]['passed']==trace['passed']
    assert all(x['ignored']==x['failed']==0 for x in e['rung3']['suites'])
    assert compiler_commit()==e['compiler_pin']
    e['passed']=True


def compiler_commit():
    pin=os.environ.get("K_PIN") or os.environ["LASER_PIN"]
    assert os.environ.get('LASER_PIN',pin)==pin
    if 'KPORT' in os.environ:
        assert pin==core.PIN.read_text().strip()
    assert pin==Path('oracle/compiler-pin').read_text().strip(), 'rerun with the recorded compiler pin'
    assert re.fullmatch('[a-f0-9]{40}',pin), pin
    return pin

def rust_environment(e):
    if 'RUST_TREE' not in os.environ:
        raise RuntimeError('Set RUST_TREE to the pinned Exact3 checkout')
    e['rustc']=command('rustc','--version',cwd=RUST).strip()
    assert e['rustc'].startswith('rustc 1.100.1 '), e['rustc']
    if (RUST/'.git').exists():
        e['exact3_pin']=command('git','-C',RUST,'rev-parse','HEAD').strip()
    else:
        e['exact3_pin']=os.environ.get('EXACT3_PIN',Path('oracle/exact3-pin').read_text().strip())
    assert e['exact3_pin']==Path('oracle/exact3-pin').read_text().strip()
    if sys.platform=='darwin':
        # The unmodified paid_by_use test uses GNU nm options.
        nm=shutil.which('llvm-nm') or shutil.which('gnm')
        if not nm:
            found=subprocess.run(['xcrun','--find','llvm-nm'],capture_output=True,text=True)
            if not found.returncode: nm=found.stdout.strip()
        if nm:
            tools=OUT/'bin'
            tools.mkdir(exist_ok=True)
            link=tools/'nm'
            if link.is_symlink(): link.unlink()
            link.symlink_to(nm)
            os.environ['PATH']=str(tools)+os.pathsep+os.environ['PATH']

if __name__=='__main__':
    mode=sys.argv[1] if len(sys.argv)>1 else 'check'
    assert mode in ('check','source','build','adapter','matrix','bench','quick','vectors')
    e=dict(host={'platform':platform.platform(),'jobs':int(os.environ.get('CARGO_BUILD_JOBS',1))},passed=False)
    try:
        if mode not in ('source','build','vectors'):
            rust_environment(e)
            e['compiler_pin']=compiler_commit()
        main(e)
    finally:
        if mode=='check':
            path=OUT/'evidence.json'
            path.write_text(json.dumps(e,indent=2)+'\n')
            shutil.copyfile(path,ROOT/'evidence.json')
            print('Evidence written to',ROOT/'evidence.json')
