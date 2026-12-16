"""Read stock results, replay observed operation transcripts and test K-only state."""
import threading
import os,sys,json,hashlib,shutil,re,struct,subprocess,shlex,platform,tempfile
from pathlib import Path

root=Path.cwd()
src=root/'storage'
oracle=src/'oracle'
sys.path.insert(0,str(root/'oracle'))
from graph import assemble
from sdk import sdk
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target/'xtc/storage'
mode=sys.argv[1] if len(sys.argv)>1 else 'full'
assert mode in ('audit','bench','edges','integration','build','harvest','full','mutate','replay','resolve','marker','walk')
if mode in ('edges','mutate'):
    temp=tempfile.TemporaryDirectory(dir=work/'tmp')
    work=Path(temp.name)
laser=os.environ['LASER']
if sys.platform=='darwin':
    s=os.getenv('XTC_SDK') or sdk()
    if s:os.environ['SDKROOT']=str(s)
    print('storage SDK',Path(s).name if s else 'default',flush=True)
source=assemble(root,work,{'storage'})
sha=lambda b:hashlib.sha256(b).hexdigest()
report={'modules':{f:sha((work/f).read_bytes()) for f in sorted(set(re.findall(r'from "([^"]+)" import',source)))},
        'host':platform.platform(),'compiler':os.environ['K_PIN'],'rust':os.environ['EXACT3_PIN'],
        'source_sha256':sha(source.encode()),'rungs':{str(i):{'commands':[]} for i in range(1,4)}}
def run(rung,args,refuse=False,directory=work,record=report['rungs']):
    args=list(map(str,args))
    result=subprocess.run(args,cwd=directory,capture_output=True,text=True)
    entry={'command':shlex.join(args),'exit':result.returncode}
    record[str(rung)]['commands'].append(entry)
    log=result.stdout+result.stderr
    if refuse and result.returncode and re.search(r'Error: storage assertion [1-9][0-9]*', log):
        entry['expected']='storage assertion'
    elif result.returncode or refuse:
        raise RuntimeError(entry['command']+'\n'+(log if len(log)<2350 else log[:1400]+log[-950:]))
    return log

def benchmark(exe):
    # wait4 reports each fresh child separately. Darwin reports bytes.
    def sample(engine):
        with tempfile.TemporaryFile() as out:
            p=subprocess.Popen([exe,'bench',engine],cwd=work,stdout=out)
            _,status,usage=os.wait4(p.pid,0)
            p.returncode=os.waitstatus_to_exitcode(status)
            assert p.returncode==0,engine
            out.seek(0)
            row=json.load(out)
            row['rss_bytes']=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
            return row
    for engine in ['rust','k']:sample(engine)
    pairs=[]
    for i in range(7):
        engines=['rust','k'] if i%2==0 else ['k','rust']
        pair=[sample(e) for e in engines+['rust']]
        assert len({(x['inputs'],x['bytes']) for x in pair})==1
        pairs.append(pair)
        print(json.dumps(pair),flush=True)
    (work/'baseline.json').write_text(json.dumps(dict(workload='marker round trip',
        compiler=report['compiler'],rustc=report['rustc'],host=report['host'],
        source=report['source_sha256'],pairs=pairs),indent=2)+'\n')

def harvest():
    tree=Path(os.environ['RUST_TREE'])
    context = json.loads((oracle/'reference_inputs.json').read_text())
    for name,digest in context.items():
        assert sha((tree/name).read_bytes())==digest,'Rust reference changed: '+name
    report['reference_inputs_sha256']=sha((oracle/'reference_inputs.json').read_bytes())
    cache=(tree/'toolchain/src/cache.rs').read_text()
    lib=(tree/'toolchain/src/lib.rs').read_text()
    win=(tree/'toolchain/src/cache_windows.rs').read_text()
    def body(code,prefix):
        i=code.index(prefix)
        return code[i:code.index('\n}',i)+2]+'\n'
    local=(tree/'toolchain/src/local.rs').read_text()
    (work/'stock_local.rs').write_text(local)
    (work/'io_reference.rs').write_text(body(lib,'fn io('))
    shutil.copyfile(oracle/'regressions.rs',work/'regressions.rs')
    (work/'regressions').mkdir(exist_ok=True)
    for file in (oracle/'regressions').glob('*.jsonl'):
        shutil.copyfile(file,work/'regressions'/file.name)
    reference=body(local,'fn record(')+body(lib,'fn refuse(')+body(cache,'pub fn differs(')+body(cache,'fn names<A, B>')+body(win,'fn timestamp(')
    reference+=''.join(line+'\n' for line in local.splitlines() if line.startswith(('const RECORD:', 'const NO_LINKS:')))
    reference+=body(local,'pub(crate) fn keep(')
    reference+=body(lib,'fn io(')
    reference+=next(line for line in cache.splitlines() if line.startswith('const STAGE:'))+'\n'
    for prefix in ('fn private_dir(', 'pub(crate) fn create_private_dir(', 'pub(crate) fn write_private(', 'fn write_files(', 'pub fn stage(', 'pub fn publish('):
        reference+=body(cache,prefix)
    reference+=next(line for line in local.splitlines() if line.startswith('const UNWALKED:'))+'\n'
    for prefix in ('pub(crate) fn resolve_cache(', 'fn identity(', 'fn entered('):
        reference+=body(local,prefix)
    (work/'marker_reference.rs').write_text(cache[cache.index('#[derive(Debug, Serialize'):cache.index('impl Complete {')])
    stock=body(lib,'fn refuse(')+body(lib,'fn io(')
    stock+=''.join(line+'\n' for line in cache.splitlines() if line.startswith(('const ENTRY:', 'const STAGE:')))
    for prefix in ('pub fn differs(', 'pub fn unread(', 'fn stamps(', 'fn read_marker(', 'pub fn sweep(', 'fn names<A, B>', 'fn listed(', 'pub fn fast(', 'pub(crate) fn without_archive(', 'impl Complete {'):
        stock+=body(cache,prefix)
    for prefix in ('fn private_dir(', 'pub(crate) fn write_private(', 'fn write_files(', 'pub fn write_tree('):
        stock+=body(cache,prefix)
    (work/'cache_reference.rs').write_text(stock)
    validate=body(lib,'fn refuse(')+body(lib,'fn hex(')
    validate+=next(line for line in lib.splitlines() if line.startswith('const LIMIT:'))+'\n'
    validate+=lib[lib.index('pub(crate) const ALLOWED_PARTS'):lib.index('pub fn manifest(root:')]
    (work/'validation_reference.rs').write_text(validate)
    nt=(tree/'toolchain/src/local_windows.rs').read_text()
    path_ref=body(lib,'fn refuse(')+body(lib,'fn io(')
    path_ref+=body(nt,'pub(super) fn identity(')+body(nt,'pub(super) fn entered(')
    (work/'winpath_reference.rs').write_text(path_ref)
    windows=body(lib,'fn refuse(')+body(cache,'pub fn differs(')+body(cache,'pub fn unread(')
    windows+=body(nt,'fn open_error(')+body(win,'fn timestamp(')+body(win,'fn visit(')
    windows+=cache[cache.index('#[derive(Debug, Serialize'):cache.index('#[derive(Serialize, Deserialize)]')]
    (work/'win_reference.rs').write_text(windows)
    (work/'winwrite_reference.rs').write_text(body(lib,'fn refuse(')+body(lib,'fn io(')+body(win,'pub(super) fn write_files('))
    (work/'reference.rs').write_text(reference)
    for name in ['winpath.rs','winwrite.rs','tree.rs','tree_cases.rs','admit_cases.rs','admit_driver.rs','admission.rs','admission_cases.rs','driver.rs','installer.rs','resolver.rs','marker.rs','markers.rs','walk.rs','walk_cases.rs','windows.rs','main.rs','extra.rs','generated.rs','Cargo.lock']:
        shutil.copyfile(oracle/name,work/name)
    manifest=(oracle/'Cargo.toml').read_text().replace('reference/',str(tree.resolve())+'/')
    (work/'Cargo.toml').write_text(manifest)
    report['rustc']=run(2,['rustc','--version']).strip()
    run(2,['cargo','rustc','--offline','--locked','--release','--','-L',work,'-l','static=storage'])
    exe=target/'release/xtc-storage-oracle'
    if mode=='bench':return benchmark(exe)
    audit=json.loads(run(2,[exe,'audit']))
    assert all(audit.values()) and audit['read_app_at']==2,audit
    report['rungs']['2']['native_audit']=audit
    print('storage audit comparisons',audit,flush=True)
    if mode=='audit':return
    report['rungs']['2']['walk_pairs']=int(run(2,[exe,'walk']))
    print(report['rungs']['2']['walk_pairs'],'cache walk comparisons',flush=True)
    report['rungs']['2']['admit_pairs']=int(run(2,[exe,'admit']))
    print(report['rungs']['2']['admit_pairs'],'cache admission comparisons',flush=True)
    report['rungs']['2']['tree_pairs']=int(run(2,[exe,'tree']))
    print(report['rungs']['2']['tree_pairs'],'cache tree comparisons',flush=True)
    if mode=='walk':return
    if mode=='marker':
        run(2,[exe])
        print(run(2,[exe,'marker']),flush=True)
        return
    report['rungs']['2']['resolve_pairs']=int(run(2,[exe,'resolve']))
    print(report['rungs']['2']['resolve_pairs'],'live path resolution comparisons',flush=True)
    if mode=='resolve':return
    report['rungs']['2']['keep_pairs']=int(run(2,[exe,'keep']))
    report['rungs']['2']['install_pairs']=int(run(2,[exe,'install']))
    results=[json.loads(row) for row in run(2,[exe,'generated']).splitlines()]
    assert len(results)==7 and results[0]['entry']=='locations' and all(r['ok']+r['refused']>=1_000_000 for r in results)
    results.append(json.loads(run(2,[exe,'marker'])))
    assert results[-1]['ok']+results[-1]['refused']>=1_000_000
    report['rungs']['2']['generated']=results
    print(sum(r['ok']+r['refused'] for r in results),'generated storage comparisons',flush=True)
    return run(2,[exe]).encode()

def lit(b):return 'b"'+''.join(f'\\x{x:02x}' for x in b)+'"'
def check_case(row):
    k,*args=row
    if k=='located':return f'return xtc_local_located({lit(args[0].encode())})=={str(args[1]).lower()}'
    if k=='listed':
        present,mode,target,a,b,actual,wanted,tag,reason=args
        def values(name,row):
            return f'var {name}: FixedArray[u64, {len(row)+1}]=fixed_new()\n\t'+''.join(f'{name}[{i}]={v}\n\t' for i,v in enumerate(row))
        return values('a',actual)+values('b',wanted)+f'''let tag=xtc_cache_listed(present: {str(present).lower()}, mode: {mode}, is_unix: true, target: {lit(target.encode())}, held: {lit(a)}, pinned: {lit(b)}, actual: a.as_slice().take({len(actual)}), wanted: b.as_slice().take({len(wanted)}))
	if tag!={tag}: return false
	return xtc_listed_reason(tag:, a: {lit(a)}, b: {lit(b)}, expected: {lit((reason or '').encode())})'''
    if k=='difference':
        name,what,tag,reason=args
        return f'return xtc_difference_trial(name: {lit(name.encode())}, extra: {lit(what.encode())}, tag: {tag}, expected: {lit(reason.encode())})'
    if k=='winpath':
        single,path,tape,status,ids=args
        words=[v for pair in ids for v in pair]
        return f'return xtc_storage_winpath(single: {str(single).lower()},path: {lit(path.encode())},tape: {lit(tape)},status: {status},expected: {lit(words)})'
    if k=='winwrite':
        count,inputs,tape,status=args
        return f'return xtc_winwrite_trial(count: {count}, inputs: {lit(inputs)}, tape: {lit(tape)}, status: {status})'
    if k=='win_error':
        raw,bad,code,_=args
        return f'return xtc_win_open_invalid(raw: {str(raw).lower()}, not_directory: {str(bad).lower()})=={str(code=="invalid").lower()}'
    if k=='win_stamp':
        leaf,write,change,row=args
        def signed(data):
            x=int.from_bytes(bytes(data),'little',signed=True)
            return '0-9223372036854775807-1' if x==-(1<<63) else str(x)
        checks=' and '.join(f'dst[{i}]=={x}' for i,x in enumerate(row))
        return f'''var dst: FixedArray[u64, 8]=fixed_new()
	if not xtc_win_stamp(leaf: {lit(leaf.encode())}, size: 19, device: 9, inode: 13, written: {signed(write)}, changed: {signed(change)}, edit dst: dst.as_mut_slice()): return false
	return {checks}'''
    if k=='marker':
        raw,answer,digest=args
        return f'return xtc_marker_trial(input: {lit(raw)}, expected: {lit(answer or [])}, digest: {lit(digest.encode())}, accepted: {str(answer is not None).lower()})'
    if k=='components':
        path,stack=args
        return f'''var buf: FixedArray[u8, {len(stack)+1}]=fixed_new()
	buf[{len(stack)}]=251
	let n=xtc_enter_parts(edit stack: buf.as_mut_slice(), at: 0, path: {lit(path)})
	return n=={len(stack)} and buf[{len(stack)}]==251 and buf.as_slice().eq_at(0,{lit(stack)})'''
    if k=='record':
        origin,cache,result=args
        size=0 if result is None else len(result)
        head=f'''var dst: FixedArray[u8, {size+1}]=fixed_new()
	dst[{size}]=172
	let a={lit(origin)}
	let b={lit(cache)}
	let n=xtc_local_record(origin: a, cache: b, edit dst: dst.as_mut_slice().take_mut({size}))
	if dst[{size}]!=172: return false
	'''
        if result is None:return head+'return n==0-2'
        return head+f'''if n!={size} or not dst.as_slice().eq_at(0,{lit(result)}): return false
	if xtc_local_record(origin: a, cache: b, edit dst: dst.as_mut_slice().take_mut({size-1}))!=0-1: return false
	return xtc_local_checked(origin: a, cache: b, read: {lit(result)}, edit scratch: dst.as_mut_slice())'''
    if k=='timestamp':
        t,sec,ns=args
        return f'''var buf: FixedArray[i64, 2]=fixed_new()
	if not xtc_cache_timestamp(ticks: {t}, edit dst: buf.as_mut_slice()): return false
	return buf[0]=={sec} and buf[1]=={ns}'''
    if k=='names':
        a,b,code,error=args
        return f'return xtc_cache_names(held: {lit(a)}, pinned: {lit(b)})=={code}'
    assert k=='read'
    path,kind,limit,result,tag,ops=args
    data=bytes([kind])+struct.pack('<Q',limit)+path.encode()
    tape=b''.join(struct.pack('<13I',*op) for op in ops)
    published=int(result.get('Ok') is not None)
    size=len(result.get('Ok') or [])
    expr=f'xtc_storage_trial(input: {lit(data)}, tape: {lit(tape)}, tag: {tag}, count: {size}, published: {published})'
    if 'Err' not in result:return 'return '+expr
    code,message,fix=result['Err']
    assert fix is None and code==({3:'unavailable',9:'invalid',10:'unavailable' if kind else 'toolchain.io',11:'toolchain.io'}.get(tag,'invalid'))
    reason=message.encode()
    osmsg=reason if tag in (9,10,11) else b''
    shown=path.encode() if tag!=5 else path.rstrip('/').split('/')[-1].encode()
    return f'''if not {expr}: return false
	var dst: FixedArray[u8, {len(reason)+1}]=fixed_new()
	dst[{len(reason)}]=171
	let n=xtc_local_reason(tag: {tag}, path: {lit(shown)}, os: {lit(osmsg)}, limit: {limit}, edit dst: dst.as_mut_slice().take_mut({len(reason)}))
	return n=={len(reason)} and dst[{len(reason)}]==171 and dst.as_slice().eq_at(0,{lit(reason)})'''

def trial(rows):
    tests=['test_xtc_storage_private']
    body='\n'+(oracle/'replay.lsrk').read_text()
    for i,row in enumerate(rows):
        name=f'test_xtc_storage_{i}'
        body+=f'\npub fn {name}() -> bool:\n\tfacets no_gc, fuel\n\t{check_case(row)}\n'
        tests.append(name)
    body+='\n@export_abi\npub fn xtc_storage_tests() -> u32:\n\tfacets no_gc, fuel\n'
    for i,name in enumerate(tests):body+=f'\tif not {name}(): return {i+1}\n'
    return body+'\treturn 0\n'

# Limit concurrent compiler processes independently of Cargo's job count.
slots=threading.BoundedSemaphore(int(os.getenv('XTC_STORAGE_WORKERS','2')))
def wasm(code,refuse=False,directory=work,record=report['rungs']):
    with slots:
        run_wasm(code,refuse,directory,record)

def run_wasm(code,refuse,directory,record):
    (directory/'cases.lsrk').write_text(code)
    (directory/'run.js').write_text("""const {exports:m}=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('cases.wasm')))
m.memory.grow(1)
const p=m.__heap_base.value
const st=m.laser_xtc_storage_tests(p)
if(st)throw Error('trap '+st)
const failed=new DataView(m.memory.buffer).getUint32(p,true)
if(failed)throw Error('storage assertion '+failed)
""")
    stack=['--wasm-ld-arg=-zstack-size=131072'] if mode in ('mutate','edges') else []
    run(1,[laser,'build','cases.lsrk','--release','--lean','--target=wasm32',*stack,'-o','cases.wasm'],False,directory,record)
    run(2,['node','run.js'],refuse,directory,record)

def three_arms(path):
    result=json.loads(run(2,[laser,'test',path,'--json']))
    assert result['ok'] and result['passed']>0,result
    assert [(e['path'],e['status']) for e in result['entries']]==[(path,'complete')]
    assert all(t['status']=='passed' for t in result['entries'][0]['tests'])
    return result['passed']

def boundaries():
    extra=(oracle/'edges.lsrk').read_text()
    code=source+'\n'+extra+"""
@export_abi
pub fn xtc_storage_tests() -> u32:
	facets no_gc, fuel
	if not test_xtc_storage_edges(): return 1
	return 0
"""
    (work/'edges.lsrk').write_text(code)
    actual=three_arms('edges.lsrk')
    wasm(code)
    pairs=json.loads((oracle/'edge-seeds.json').read_bytes())
    for old,new in pairs:
        assert source.count(old)==1 and old!=new,old
        wasm(code.replace(old,new,1),True)
    report.update(three_arm=actual,wasm32=actual,refused=len(pairs),
                  tests_sha256=sha(extra.encode()),seeds_sha256=sha((oracle/'edge-seeds.json').read_bytes()))
    print('storage boundary suite',actual,'passed and',len(pairs),'refused',flush=True)

def integration():
    from adapter.run import integrated
    integrated(work,report['rungs']['3'])

def check():
    if mode=='edges':
        return boundaries()
    if mode=='full':
        (work/'evidence.json').unlink(missing_ok=True)
    if mode in ('full','integration'):
        from adapter.run import check_overlay
        check_overlay()
    if mode in ('mutate','replay','full'):
        from regressions import audit_replay
        report['rungs']['2']['audit_replay']=audit_replay(mode!='mutate')
    if mode not in ('mutate','replay'):
        snapshot=max((root.parent/'base/snapshot').glob('[0-9][0-9][0-9]'))
        for file in sorted((root/'vendor/base').glob('*.lsrk')):
            assert (snapshot/file.name).read_bytes()==file.read_bytes(),file.name
        report['base_snapshot']=snapshot.name
        print('storage base snapshot',snapshot.name,flush=True)
        run(1,[laser,'verify','xtc.lsrk','--lean'])
        log=run(1,[laser,'build','xtc.lsrk','--release','--lean','--static-lib','libstorage.a','--emit-abi','.'])
        a,n=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        report['rungs']['1'].update(approved=a,residual=n-a)
        print('storage Lean',a,n-a,'residual',flush=True)
        if mode=='build':return
        if mode=='integration':
            report['rustc']=run(2,['rustc','--version']).strip()
            return integration()
        run(2,[root/'shared/places/check.sh','--mutate'])
        report['places_sha256']=sha((root/'shared/places/evidence.json').read_bytes())
        data=harvest()
        if mode in ('audit','bench','resolve','marker','walk'):return
        if mode=='harvest':
            (work/'vectors.jsonl').write_bytes(data)
            assert data==(oracle/'vectors.jsonl').read_bytes(),'storage transcript changed'
            return
        assert data==(oracle/'vectors.jsonl').read_bytes(),'storage transcript changed'
    raw=(oracle/'vectors.jsonl').read_bytes()
    rows=[json.loads(line) for line in raw.splitlines()]
    body=trial(rows)
    if mode=='mutate':
        tests=(oracle/'edges.lsrk').read_text()
        body=body.replace('if not test_xtc_storage_private():', 'if not test_xtc_storage_edges() or not test_xtc_storage_private():')
        wasm(source+body+'\n'+tests)
        return
    counts=report['rungs']['2']
    counts.update(vectors=len(rows),private_tests=1,sha256=sha(raw))
    (work/'cases.lsrk').write_text(source+body)
    assert three_arms('cases.lsrk')==len(rows)+1
    counts['three_arm']=len(rows)
    print('storage three arms',len(rows),'and one private protocol test',flush=True)
    if shutil.which('node') and shutil.which('wasm-ld'):
        wasm(source+body)
        counts['wasm32']=len(rows)
    else:
        counts['wasm_skip']='missing node or wasm-ld'
        if mode=='full':raise RuntimeError('Wasm mutation runner unavailable')
    if mode=='replay':return
    report['replay_sha256']=sha((source+body).encode())
    from mutations import compare_seeds
    # Cargo only reads the completed native library and bindings. Wasm
    # faults use private directories and a different rung of the report.
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=1) as pool:
        suites=pool.submit(integration)
        compare_seeds(oracle, work, source, raw, body,
                      None, wasm, report['rungs'])
        print('storage refused',counts['refused'],'mutations',flush=True)
        suites.result()
try:
    check()
    report['passed']=True
    report['rungs']['3']['qualified']=report['rungs']['3'].get('status')=='Unix suites passed'
except BaseException as exc:
    report.update(passed=False,error=str(exc)[-1500:])
    raise
finally:
    if mode in ('full','integration','edges'):
        data=json.dumps(report,indent=2)
        for val,key in [(str(work),'$WORK'),(str(target),'$CARGO_TARGET_DIR'),(laser,'$LASER'),(str(root),'$CRATE')]:
            data=data.replace(val,key)
        if os.getenv('RUST_TREE'):data=data.replace(os.environ['RUST_TREE'],'$RUST_TREE')
        if mode=='edges':
            (target/'xtc/storage/edges.json').write_text(data+'\n')
        elif mode=='full':
            (target/'xtc/storage/main.json').write_text(data+'\n')
        else:
            (work/'integration.json').write_text(data+'\n')
