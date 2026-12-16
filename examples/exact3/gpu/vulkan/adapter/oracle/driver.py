"""Capture a sequence of Vulkan requests and compare the K owner step by step."""
import runtime as rt
import hashlib,json,os,platform,re,shutil,sys,struct
from pathlib import Path

def configure(name):
    global s,unit,entry,targets
    unit=name
    entry='gv_submit_next'
    targets=[10,15,22,23,33]
    s=rt.s=Path(os.environ['CARGO_TARGET_DIR']).resolve()/('vulkan_'+name)
    s.mkdir(exist_ok=True)
    shutil.copyfile('adapter/'+unit+'.lsrk',s/'unit.lsrk')
    log=rt.run([rt.laser,'build','unit.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libdriver.a'],'build')
    return list(map(int,re.search(r'(\d+)/(\d+) CheckIr',log).groups()))

def capture(path):
    ws=s/'gpu'
    if ws.exists():shutil.rmtree(ws)
    shutil.copytree(Path(os.environ['RUST_TREE'])/'gpu',ws,ignore=shutil.ignore_patterns('target','.git'))
    shutil.copyfile('adapter/oracle/'+unit+'.rs',ws/'vulkan/tests'/('gv_'+unit+'.rs'))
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
            status,code,op,args=text[:-1].split('|')
            fields=[struct.pack('<BQ',*map(int,pair.split('='))) for pair in args.split(',') if pair]
            cases[-1][1].append(struct.pack('<BiBB',int(status),int(code),int(op),len(fields))+b''.join(fields))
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
    proof=configure('submit')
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
