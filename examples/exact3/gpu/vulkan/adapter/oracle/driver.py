"""Capture a sequence of Vulkan requests and compare the K owner step by step."""
import runtime as rt
import hashlib,json,os,platform,re,shutil,sys,struct
from pathlib import Path

def configure(name):
    global s,unit,entry,targets
    unit=name
    entry='gv_'+name+'_next'
    targets={'submit':[10,15,22,23,33],'rules':list(range(1,9)),'probe':[1,2,3],'lifetime':[11,12,13,14,15,16,18,20,22,27,29]}[name]
    s=rt.s=Path(os.environ['CARGO_TARGET_DIR']).resolve()/('vulkan_'+name)
    s.mkdir(exist_ok=True)
    if unit=='probe':shutil.copyfile('shared/adapter.lsrk',s/'adapter.lsrk')
    if unit=='lifetime':shutil.copyfile('shared/context.lsrk',s/'context.lsrk')
    shutil.copyfile('adapter/'+unit+'.lsrk',s/'unit.lsrk')
    log=rt.run([rt.laser,'build','unit.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libdriver.a'],'build')
    return list(map(int,re.search(r'(?:LEAN )?(\d+)/(\d+)(?: CheckIr|\))',log).groups()))

def capture(path):
    ws=s/'gpu'
    if ws.exists():shutil.rmtree(ws)
    shutil.copytree(Path(os.environ['RUST_TREE'])/'gpu',ws,ignore=shutil.ignore_patterns('target','.git'))
    shutil.copyfile('adapter/oracle/'+unit+'.rs',ws/'vulkan/tests'/('gv_'+unit+'.rs'))
    if unit=='probe':
        src=ws/'vulkan/src'
        folder=ws/'vulkan/tests'
        a=(src/'ffi/adapter.rs').read_text()
        profile=(src/'profile.rs').read_text()
        fields=profile[profile.index('pub(super) struct Features'):].split('\n}',1)[0].replace('pub(super) struct','struct')+'\n}\n'
        choose=a[a.index('type Choice'):a.index('#[derive(Default)]',a.index('type Choice'))]
        (folder/'gv_probe.inc').write_text('#[derive(Default)]\n'+fields+choose)
        queue=a[a.index('let api = properties.api_version'):a.index('let queue_families = driver')]
        queue+=a[a.index('let (family, timestamp_valid_bits)'):a.index('let extensions = driver')]
        (folder/'gv_queue.inc').write_text('{'+queue+'Ok((api,family,timestamp_valid_bits))}')
        query=a[a.index('let mut maintenance1 ='):a.index('driver.get_physical_device_features2')]
        query+=a[a.index('let max_buffer_size ='):a.index('// Some headless implementations')]
        (folder/'gv_chain.inc').write_text('{'+query+'(mask(query),max_buffer_size)}')
    if unit=='lifetime':
        ffi=(ws/'vulkan/src/ffi.rs').read_text()
        drop=ffi[ffi.index('impl Drop for Context'):ffi.index('/// A selected physical device')]
        prepare=ffi[ffi.index('    fn prepare<M:'):ffi.index('    pub fn diagnostic_log')]
        (ws/'vulkan/tests/gv_life.inc').write_text(drop+'impl Context {\n'+prepare+'}\n')
    if unit=='rules':
        src=ws/'vulkan/src'
        ffi=(src/'ffi.rs').read_text()
        adapter=(src/'ffi/adapter.rs').read_text()
        callbacks=ffi[ffi.index('unsafe extern "system" fn diagnostic'):ffi.index('impl Instance {',ffi.index('unsafe extern "system" fn diagnostic'))]
        callbacks+=adapter[adapter.index('pub(crate) fn feedback_advisory'):adapter.index('/// The most preferred adapter')]
        (ws/'vulkan/tests/gv_filters.inc').write_text(callbacks)
    binding=(s/'abi/unit.rs').read_text()
    assert binding.count('pub fn '+entry+'(')==1
    for mode in ('real','skip','replace'):
        body=binding
        if mode!='real':
            body=body.replace('pub fn '+entry+'(', 'pub fn original(')
            body+='\npub fn '+entry+'(q:&mut[u64],f:u32,c:i32)->Result<u32,LaserError>{let hit=q[0].to_string()==std::env::var("GV_FAULT").unwrap();'
            if mode=='skip':body+='if hit{return Ok(0);} original(q,f,c)}\n'
            else:body+='original(q,f,c).map(|x| x^(hit as u32))}\n'
        (s/'bridge.rs').write_text(body)
        lib=s/('libdriver_'+mode+'.rlib')
        rt.run(['rustc','--edition=2024','--crate-type=rlib','--crate-name','runtime_bridge','bridge.rs','-L','native=.','-lstatic=driver','-o',lib],mode+'-bridge')
        out=rt.run(['cargo','rustc','--manifest-path',ws/'Cargo.toml','--offline','--locked','--release','-p','exact-gpu-vulkan','--features','surface-tests','--test','gv_'+unit,'--message-format=json-render-diagnostics','--','--extern',f'runtime_bridge={lib}'],mode+'-cargo')
        exe=next(r['executable'] for r in map(json.loads,out.splitlines()) if r.get('executable') and r['target']['name']=='gv_'+unit)
        for target in ([None] if mode=='real' else targets):
            label=mode if target is None else mode+'-'+str(target)
            result=rt.run([exe,'--test-threads=1'],label,{'GV_FLOW':str(s/label),'GV_FAULT':str(target)},0 if mode=='real' else 101)
            if target is not None:
                rt.commands[-1]['fault_at']=target
                assert 'request mismatch' in result and ' ... FAILED' in result
    if 'record' in sys.argv:shutil.copyfile(s/'real',path)
    assert path.read_bytes()==(s/'real').read_bytes()

def pack(path):
    cases=[]
    for line in path.read_text().splitlines():
        kind,text=line.split(' ',1)
        if kind=='start':
            row=list(map(int,text.split(',')))
            assert len(row)<=64
            cases.append((struct.pack('<B'+'Q'*len(row),len(row),*row),[]))
        else:
            assert kind=='step' and text.endswith('.')
            status,code,op,args,*value=text[:-1].split('|')
            fields=[struct.pack('<BQ',*map(int,pair.split('='))) for pair in args.split(',') if pair]
            cases[-1][1].append(struct.pack('<BiBB' if unit=='submit' else '<IiBB',int(status),int(code),int(op),len(fields))+(struct.pack('<Q',int(value[0])) if value else b'')+b''.join(fields))
    tests=[Path('adapter/oracle/'+unit+'_tests.lsrk').read_text()]
    for i,(initial,steps) in enumerate(cases):
        if i%8==0:tests.append(f'@export_abi\npub fn test_gv_{unit}_steps_{i}() -> bool:\n\tfacets fuel')
        data=initial+bytes([len(steps)])+b''.join(steps)
        literal=''.join(chr(92)+'x%02x'%b for b in data)
        tests.append(f'\tif not gv_step_case(data: b"{literal}"): return false')
        if i%8==7 or i+1==len(cases):tests.append('\treturn true\n')
    return '\n'.join(tests)+'\n'

def replay(path):
    tests=pack(path)
    (s/'tests').write_text(tests)
    (s/'replay.lsrk').write_text((s/'unit.lsrk').read_text()+'\n'+tests)
    report=rt.laser_report.check(json.loads(rt.run([rt.laser,'test','replay.lsrk','--json'],'test')),'replay.lsrk')
    log=rt.run([rt.laser,'build','replay.lsrk','--release','--target=wasm32','--lean'],'wasm')
    shutil.copyfile('oracle/wasm.cjs',s/'wasm.cjs')
    wasm=int(rt.run(['node','wasm.cjs','replay.wasm'],'node'))
    assert report['passed']==wasm==tests.count('pub fn test_')
    return dict(tests=wasm,arms=report['arms'],wasm=wasm,wasm_lean=list(map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())),
                traces=path.read_text().count('start '),requests=path.read_text().count('step '))

if __name__=='__main__':
    proof=configure(sys.argv[1] if sys.argv[1:2] in (['rules'],['lifetime'],['probe']) else 'submit')
    path=Path('adapter/oracle/'+unit+'-vectors')
    if 'test' not in sys.argv:capture(path)
    stats=replay(path)
    print(proof,stats,flush=True)
    if 'test' not in sys.argv:
        data=dict(compiler=os.environ['K_PIN'],exact3=os.environ['EXACT3_PIN'],host=[platform.system(),platform.machine()],
                  rustc=rt.run(['rustc','--version'],'rustc').strip(),lean=proof,replay=stats,
                  controls={'skipped':targets,'replaced':targets},sha256=hashlib.sha256(path.read_bytes()).hexdigest(),commands=rt.commands)
        Path('adapter/'+unit+'-evidence.json').write_text(json.dumps(data,indent=2)+'\n')
        import seam_sweep
        assert seam_sweep.campaign(unit) is not False
