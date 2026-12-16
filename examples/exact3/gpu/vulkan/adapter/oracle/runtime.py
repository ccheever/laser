"""Compare provider and reopen request traces to the pinned Rust bodies."""
from pathlib import Path
import os,sys,shutil,re,json,hashlib,platform,subprocess
root=Path(__file__).resolve().parents[2]
os.chdir(root)
sys.path.insert(0,str(root/'oracle'))
import laser_report
s=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'vulkan_runtime'
s.mkdir(exist_ok=True)
laser=os.environ['LASER']
commands=[]
def run(args,log,env=None,expected=0):
    r=subprocess.run(args,cwd=s,text=True,capture_output=True,env={**os.environ,**(env or {})})
    (s/(log+'.log')).write_text(r.stdout+r.stderr)
    command=' '.join(map(str,args)).replace(str(s),'$FLOW').replace(laser,'$LASER').replace(str(s.parent),'$CARGO_TARGET_DIR')
    commands.append(dict(command=command,exit=r.returncode))
    if r.returncode!=expected:raise SystemExit((r.stdout+r.stderr)[-2400:])
    return r.stdout

def build():
    shutil.copyfile('shared/provider.lsrk',s/'provider.lsrk')
    unit=Path('adapter/runtime.lsrk').read_text()
    prefix=Path('vendor/base/006/radix.lsrk').read_text()+Path('workers/messages.lsrk').read_text().split('// A caller lends')[0]
    (s/'prefix').write_text(prefix)
    (s/'runtime.lsrk').write_text(unit)
    (s/'flow.lsrk').write_text(unit.split('\n',1)[0]+'\n'+prefix+unit.split('\n',1)[1])
    log=run([laser,'build','flow.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libflow.a'],'build')
    return list(map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups()))

def oracle():
    ws=s/'gpu'
    if ws.exists():shutil.rmtree(ws)
    shutil.copytree(Path(os.environ['RUST_TREE'])/'gpu',ws,ignore=shutil.ignore_patterns('target','.git'))
    vulkan=ws/'vulkan'
    # Only the opaque ash::Instance is a test double. Preserve the method
    # bodies and the provider trait. The driver-only tests live separately.
    body=(vulkan/'src/ffi/provider.rs').read_text().split('#[cfg(test)]')[0]
    body=body.replace('use ash::{Entry, vk};','use crate::sim as ash;\nuse self::ash::{Entry, vk};')
    (vulkan/'tests/provider.rs').write_text(body)
    shutil.copyfile('adapter/oracle/runtime.rs',vulkan/'tests/runtime.rs')
    binding=(s/'abi/flow.rs').read_text()
    for mode in ('real','skip','replace'):
        source=binding
        if mode=='skip':
            source,n=re.subn(r'(?m)^pub fn gv_runtime\(.*?\{',r'\g<0>\n    if q[0].to_string()==std::env::var("GV_FAULT").unwrap(){return Ok(0);}',source)
            assert n==1
        if mode=='replace':
            source=source.replace('pub fn gv_runtime(', 'pub fn original(')
            source+='\npub fn gv_runtime(q:&mut[u64],f:u32,c:i32,v:u64,d:&[u64],m:&[u8],b:&mut[u8])->Result<u32,LaserError>{let fault=q[0].to_string()==std::env::var("GV_FAULT").unwrap();original(q,f,c,v,d,m,b).map(|x| x^(fault as u32))}\n'
        (s/'bridge.rs').write_text(source)
        lib=s/('libruntime_'+mode+'.rlib')
        run(['rustc','--edition=2024','--crate-type=rlib','--crate-name','runtime_bridge','bridge.rs','-L','native=.','-lstatic=flow','-o',lib],mode+'-bridge')
        out=run(['cargo','rustc','--manifest-path',ws/'Cargo.toml','--offline','--locked','--release','-p','exact-gpu-vulkan','--features','surface-tests','--test','runtime','--message-format=json-render-diagnostics','--','--extern',f'runtime_bridge={lib}'],mode+'-cargo')
        exe=next(r['executable'] for r in map(json.loads,out.splitlines()) if r.get('executable') and r['target']['name']=='runtime')
        for target in ([None] if mode=='real' else [3,21,35]):
            label=mode if target is None else mode+'-'+str(target)
            result=run([exe,'--test-threads=1'],label,{'GV_FLOW':str(s/label),'GV_FAULT':str(target)},0 if mode=='real' else 101)
            if target is not None:
                commands[-1]['fault_at']=target
                assert 'request mismatch' in result and 'scripted_open ... FAILED' in result
    path=Path('adapter/oracle/runtime-vectors')
    if 'record' in sys.argv:shutil.copyfile(s/'real',path)
    assert path.read_bytes()==(s/'real').read_bytes()
    return path

def pack(path):
    import struct
    def counted(values):
        return bytes([len(values)])+b''.join(values)
    def pairs(text):
        return counted([struct.pack('<BQ',*map(int,f.split('='))) for f in text.split(',') if f])
    def blob(text):
        data=bytes.fromhex(text)
        return bytes([len(data)])+data
    cases=[]
    for line in path.read_text().splitlines():
        kind,text=line.split(' ',1)
        if kind=='start':
            initial=pairs(text)
            steps=[]
        elif kind=='step':
            failed,code,value,ids,detail,op,fields=text.split('|')
            devices=counted([struct.pack('<Q',int(v)) for v in ids.split(',') if v])
            steps.append(struct.pack('<BiQ',int(failed),int(code),int(value))+devices+blob(detail)+bytes([int(op)])+pairs(fields))
        else:
            assert kind=='end' and text.endswith('.')
            cases.append(initial+counted(steps)+blob(text[:-1]))
    assert len(cases)==272
    tests=[Path('adapter/oracle/runtime_tests.lsrk').read_text()]
    for i,case in enumerate(cases):
        if i%8==0:tests.append(f'@export_abi\npub fn test_gv_flow_{i}() -> bool:\n\tfacets fuel')
        literal=''.join(chr(92)+'x%02x'%b for b in case)
        tests.append(f'\tif not gv_flow_case(data: b"{literal}"): return false')
        if i%8==7:tests.append('\treturn true\n')
    return '\n'.join(tests)+'\n'

def replay(path):
    tests=pack(path)
    (s/'tests').write_text(tests)
    (s/'replay.lsrk').write_text((s/'flow.lsrk').read_text()+'\n'+tests)
    report=laser_report.check(json.loads(run([laser,'test','replay.lsrk','--json'],'test')),'replay.lsrk')
    log=run([laser,'build','replay.lsrk','--release','--target=wasm32','--lean'],'wasm')
    shutil.copyfile('oracle/wasm.cjs',s/'wasm.cjs')
    wasm=int(run(['node','wasm.cjs','replay.wasm'],'node'))
    assert report['passed']==wasm==tests.count('pub fn test_')
    return dict(tests=wasm,arms=report['arms'],wasm=wasm,wasm_lean=list(map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())),
                traces=path.read_text().count('start '),requests=path.read_text().count('step '))

if __name__=='__main__':
    proof=build()
    path=Path('adapter/oracle/runtime-vectors') if 'test' in sys.argv else oracle()
    stats=replay(path)
    print(proof,stats,flush=True)
    if 'test' not in sys.argv:
        data=dict(compiler=os.environ['K_PIN'],exact3=os.environ['EXACT3_PIN'],host=[platform.system(),platform.machine()],
                  rustc=run(['rustc','--version'],'rustc').strip(),lean=proof,replay=stats,
                  controls={'skipped':[3,21,35],'replaced':[3,21,35]},sha256=hashlib.sha256(path.read_bytes()).hexdigest(),commands=commands)
        Path('adapter/runtime-evidence.json').write_text(json.dumps(data,indent=2)+'\n')
        import seam_sweep
        assert seam_sweep.campaign('runtime') is not False
