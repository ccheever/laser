"""Capture a sequence of Vulkan requests and compare the K owner step by step."""
import runtime as rt
import hashlib,json,os,platform,re,shutil,sys,struct
from pathlib import Path

def configure(name):
    global s,unit,entry,targets
    unit=name
    entry='gv_'+name+'_next'
    targets={'submit':[10,15,22,23,33],'rules':list(range(1,9)),'probe':[1,2,3],'audit':list(range(1,7)),'model':list(range(1,11)),'note':list(range(1,7)),'instance':[1,2,3],'dispatch':[1,2,3,11,12,13,14,15,16,17],'bootstrap':[1,11,12,13,14,15,16,17,18,19,20],'device':[1,2,3,31,32,33],'lifetime':[11,12,13,14,15,16,18,20,22,27,29]}[name]
    s=rt.s=Path(os.environ['CARGO_TARGET_DIR']).resolve()/('vulkan_'+name)
    s.mkdir(exist_ok=True)
    if unit=='probe':shutil.copyfile('shared/adapter.lsrk',s/'adapter.lsrk')
    if unit=='lifetime':shutil.copyfile('shared/context.lsrk',s/'context.lsrk')
    shutil.copyfile('adapter/'+unit+'.lsrk',s/'unit.lsrk')
    if unit=='dispatch':
        rules=Path('adapter/rules.lsrk').read_text()
        prefix=rules[rules.index('fn gv_rules_contains'):rules.index('// Operation 7')]
        (s/'prefix').write_text(prefix)
        (s/'unit.lsrk').write_text(prefix+(s/'unit.lsrk').read_text())
    if unit=='note':
        prefix=Path('vendor/base/006/radix.lsrk').read_text()+Path('workers/messages.lsrk').read_text().split('// Debug spellings')[0]
        (s/'prefix').write_text(prefix)
        (s/'unit.lsrk').write_text(prefix+(s/'unit.lsrk').read_text())
    if unit=='audit':
        prefix=Path('adapter/rules.lsrk').read_text()+Path('adapter/adapter.lsrk').read_text()
        (s/'prefix').write_text(prefix)
        (s/'unit.lsrk').write_text(prefix+(s/'unit.lsrk').read_text())
    log=rt.run([rt.laser,'build','unit.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libdriver.a'],'build')
    return list(map(int,re.search(r'(?:LEAN )?(\d+)/(\d+)(?: CheckIr|\))',log).groups()))

def capture(path):
    ws=s/'gpu'
    if ws.exists():shutil.rmtree(ws)
    shutil.copytree(Path(os.environ['RUST_TREE'])/'gpu',ws,ignore=shutil.ignore_patterns('target','.git'))
    shutil.copyfile('adapter/oracle/'+unit+'.rs',ws/'vulkan/tests'/('gv_'+unit+'.rs'))
    if unit=='note':
        code=Path('adapter/oracle/audit.rs').read_text()
        check=Path('adapter/oracle/note.rs').read_text()
        code=code[:code.index('fn check(')]+check+code[code.index('fn pipeline('):]
        assert code.count('let out = &mut file;')==1
        code=code.replace('let out = &mut file;', 'let out = &mut file; every_format(out);')
        (ws/'vulkan/tests/gv_note.rs').write_text(code)
    if unit=='dispatch':
        ffi=(ws/'vulkan/src/ffi.rs').read_text()
        drop=ffi[ffi.index('impl Drop for Instance'):ffi.index('unsafe extern "system" fn diagnostic')]
        body=ffi[ffi.index('        // SAFETY: The owned entry and callback data outlive'):ffi.index('/// Borrowed handles for a runtime graphics binding')]
        (ws/'vulkan/tests/gv_instance_drop.inc').write_text(drop)
        (ws/'vulkan/tests/gv_dispatch.inc').write_text('{'+body.rsplit('}',1)[0])
    if unit=='bootstrap':
        ffi=(ws/'vulkan/src/ffi.rs').read_text()
        body=ffi[ffi.index('        let platform = instance.platform;',ffi.index('    fn on_adapter')):ffi.index('    /// Prepares the shared pool')]
        (ws/'vulkan/tests/gv_bootstrap.inc').write_text('{'+body)
    if unit=='instance':
        src=ws/'vulkan/src'
        folder=ws/'vulkan/tests'
        ffi=(src/'ffi.rs').read_text()
        platform=(src/'present.rs').read_text()
        declarations=platform[platform.rindex('#[derive(',0,platform.index('pub enum SurfacePlatform')):platform.index('/// A first attachment')]
        declarations+=ffi[ffi.index('unsafe extern "system" fn diagnostic'):ffi.index('impl Instance {')]
        (folder/'gv_platform.inc').write_text(declarations)
        version=ffi[ffi.index('        let (entry, api) = unsafe'):ffi.index('        #[cfg(feature = "runtime-creation")]',ffi.index('        let (entry, api) = unsafe'))]
        (folder/'gv_version.inc').write_text('{'+version+'Ok(api)}')
        plan=ffi[ffi.index('        let diagnostics = Arc::new'):ffi.index('        // SAFETY: The owned entry and callback data outlive')]
        (folder/'gv_instance.inc').write_text('{'+plan+'Ok(inspect(&info, maintenance))}')
    if unit=='device':
        src=(ws/'vulkan/src/ffi/adapter.rs').read_text()
        folder=ws/'vulkan/tests'
        create=src[src.index('        let priorities ='):src.index('        // SAFETY: All requested features')]
        create=create.replace('#[cfg(test)]','#[cfg(any())]')
        (folder/'gv_create.inc').write_text('{'+create+'inspect(&info, &extensions)}')
        choose=src[src.index('type Choice'):src.index('#[derive(Default)]',src.index('type Choice'))]
        (folder/'gv_choose.inc').write_text(choose)
        head=src[src.index('let mut present_fences ='):src.index('                let headless =')]
        tail=src[src.index('                available.map_err'):src.index('            Ok(Self {',src.index('                available.map_err'))]
        body=head+"""
                trace.push(31);
                make.map_err(|e| format!("probe headless maintenance: {e:?}"))?;
                trace.push(32);
                let count=vk::SurfacePresentModeCompatibilityEXT{present_mode_count:n,..Default::default()};
                trace.push(33);
        """+tail+'Ok((fixed_fifo,present_fences))'
        (folder/'gv_head.inc').write_text('{'+body+'}')
        load=src[src.index('        Self {',src.index('impl Extensions {')):].split('        }',1)[0]
        load=re.sub(r'p\s+\.maintenance5','p.maintenance5',load)
        names=re.findall(r'^            (\w+): (.+)$',load,re.M)
        assert len(names)==7
        (folder/'gv_load.inc').write_text('['+','.join(test for name,test in names)+']')
        probe=Path('adapter/oracle/probe.rs').read_text()
        chain=probe[probe.index('fn mask('):probe.index('fn check(')]
        (folder/'gv_mask.inc').write_text(chain.replace("vk::PhysicalDeviceFeatures2<'_>","&vk::DeviceCreateInfo<'_>").replace('vk::BaseOutStructure','vk::BaseInStructure'))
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
        out=rt.run(['cargo','rustc','--manifest-path',ws/'Cargo.toml','--offline','--locked','--release','-p','exact-gpu-vulkan','--features','surface-tests,runtime-creation' if unit in ('instance','bootstrap','dispatch') else 'surface-tests','--test','gv_'+unit,'--message-format=json-render-diagnostics','--','--extern',f'runtime_bridge={lib}'],mode+'-cargo')
        exe=next(r['executable'] for r in map(json.loads,out.splitlines()) if r.get('executable') and r['target']['name']=='gv_'+unit)
        for target in ([None] if mode=='real' else targets):
            label=mode if target is None else mode+'-'+str(target)
            flags=['--nocapture'] if unit=='model' and target is None else []
            result=rt.run([exe,'--test-threads=1',*flags],label,{'GV_FLOW':str(s/label),'GV_FAULT':str(target)},0 if mode=='real' else 101)
            if unit=='model' and target is None:
                assert (s/'real.log').read_text().count('handed: device Δ\n')==2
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
            assert len(row)<=(128 if unit in ("audit","note") else 64)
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
    proof=configure(sys.argv[1] if sys.argv[1:2] in (['rules'],['lifetime'],['probe'],['audit'],['model'],['note'],['device'],['instance'],['bootstrap'],['dispatch']) else 'submit')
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
