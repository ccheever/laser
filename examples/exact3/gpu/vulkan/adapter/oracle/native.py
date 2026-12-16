"""Compile the untouched result module in an isolated integration test."""
from pathlib import Path
import os,shutil,subprocess,json,re,hashlib,sys,platform
root=Path(__file__).resolve().parents[2]
os.chdir(root)
s=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'vulkan_result'
s.mkdir(exist_ok=True)
rust=Path(os.environ['RUST_TREE']).resolve()
laser=os.environ['LASER']
commands=[]
def run(args,name,extra=None,fail=False):
    r=subprocess.run(args,cwd=s,env={**os.environ,**(extra or {})},capture_output=True,text=True)
    (s/(name+'.log')).write_text(r.stdout+r.stderr)
    commands.append(dict(command=' '.join(map(str,args)).replace(str(s),'$RESULT').replace(laser,'$LASER').replace(str(s.parent),'$CARGO_TARGET_DIR'),exit=r.returncode))
    if r.returncode!=(101 if fail else 0):sys.exit((r.stdout+r.stderr)[-2300:])
    return r.stdout

def prepare():
    for p in map(Path,['shared.lsrk','shared/native_result.lsrk']):shutil.copyfile(p,s/p.name)
    pre='from "shared.lsrk" import GvError, GvSubmitError\nfrom "native_result.lsrk" import gv_native_error, gv_native_lost, gv_submit_error\n'
    pre+=Path('vendor/base/006/radix.lsrk').read_text()+Path('workers/messages.lsrk').read_text().split('// A caller lends')[0]
    (s/'prefix').write_text(pre)
    (s/'render.lsrk').write_text(pre+Path("adapter/reason.lsrk").read_text())
    out=run([laser,"build","render.lsrk","--release","--lean","--emit-abi","abi","--static-lib","librender.a"],'build')
    return list(map(int,re.search(r'LEAN (\d+)/(\d+)',out).groups()))

def oracle():
    ws=s/'gpu'
    if ws.exists():shutil.rmtree(ws)
    shutil.copytree(rust/'gpu',ws,ignore=shutil.ignore_patterns('target','.git'))
    t=ws/'vulkan/tests'
    shutil.copyfile('adapter/oracle/native.rs',t/'native.rs')
    shutil.copyfile('adapter/oracle/native_adapter.rs',t/'native_adapter.rs')
    binding=(s/'abi/render.rs').read_text()
    for mode in ('real','skipped','replaced'):
        body=binding
        if mode=='skipped':
            body,n=re.subn(r'(?m)^pub fn gv_native_render\(.*?\{',r'\g<0>\n    return Ok(0);',body)
            assert n==1
        if mode=='replaced':
            body=body.replace('pub fn gv_native_render(','pub fn actual_render(')
            body+='\npub fn gv_native_render(kind:u32,native:i32,a:u32,b:u32,detail:&[u8],dst:&mut [u8])->Result<u64,LaserError>{actual_render(kind,native,a,b,detail,dst).map(|x|x^(1<<32))}\n'
        (s/'bridge.rs').write_text(body)
        lib=s/('libbridge_'+mode+'.rlib')
        run(['rustc','--edition=2024','--crate-name','bridge','--crate-type=rlib','bridge.rs','-L','native=.','-lstatic=render','-o',lib],mode+'-bridge')
        data=run(['cargo','rustc','--manifest-path',ws/'Cargo.toml','--offline','--locked','--release','-p','exact-gpu-vulkan','--test','native','--message-format=json','--','--extern',f'bridge={lib}'],mode+'-cargo')
        binary=next(r['executable'] for r in map(json.loads,data.splitlines()) if r.get('executable') and r['target']['name']=='native')
        output=run([binary,'--test-threads=1'],mode,{'GV_NATIVE_VECTORS':str(s/mode)},mode!='real')
        if mode!='real':assert ' ... FAILED' in output and ('render status' if mode=='skipped' else 'differential') in output
    saved=Path('adapter/oracle/native-vectors')
    if 'record' in sys.argv:shutil.copyfile(s/'real',saved)
    assert saved.read_bytes()==(s/'real').read_bytes()
    return saved

def replay_source(vectors):
    def quoted(field):
        return 'b"'+''.join(chr(92)+'x%02x'%b for b in bytes.fromhex(field))+'"'
    rows=vectors.read_text().splitlines()
    body=[Path("adapter/oracle/reason_tests.lsrk").read_text()]
    for i,line in enumerate(rows):
        if i%12==0:
            body.append(f'@export_abi\npub fn test_gv_result_{i}() -> bool:\n\tfacets fuel')
        k,n,a,b,txt,lost,text=line.removesuffix('.').split('\t')
        result=(2+int(lost))*(1<<32)+len(text)//2
        body.append(f'\tif not gv_render_matches(kind: {k}, code: {n}, a: {a}, b: {b}, text: {quoted(txt)}, expected: {result}, bytes: {quoted(text)}): return false')
        if i%12==11 or i+1==len(rows):body.append('\treturn true\n')
    return '\n'.join(body)+'\n'

def replay(vectors):
    tests=replay_source(vectors)
    (s/'tests').write_text(tests)
    (s/'replay.lsrk').write_text((s/'render.lsrk').read_text()+'\n'+tests)
    result=json.loads(run([laser,'test','replay.lsrk','--json'],'test'))
    sys.path.insert(0,str(root/'oracle'))
    import laser_report
    laser_report.check(result,'replay.lsrk')
    assert result["ok"] and result["passed"]==tests.count('pub fn test_') and len(result['arms'])==3
    run([laser,'build','replay.lsrk','--release','--lean','--target=wasm32'],'wasm')
    shutil.copyfile('oracle/wasm.cjs',s/'wasm.cjs')
    wasm=int(run(['node','wasm.cjs','replay.wasm'],'node'))
    assert wasm==result['passed']
    return dict(tests=wasm,arms=result["arms"],wasm=wasm,vectors=len(vectors.read_bytes().splitlines()))

if __name__=='__main__':
    proof=prepare()
    vectors=oracle()
    stats=replay(vectors)
    result=dict(host=[platform.system(),platform.machine()],rustc=run(['rustc','--version'],'rustc').strip(),
                compiler=os.environ['K_PIN'],exact3=os.environ['EXACT3_PIN'],lean=proof,
                replay=stats,controls=['skipped','replaced'],sha256=hashlib.sha256(vectors.read_bytes()).hexdigest(),
                commands=commands)
    Path('adapter/native-evidence.json').write_text(json.dumps(result,indent=2)+'\n')
    print(stats)
    sys.path.insert(0,str(root/'oracle'))
    import seam_sweep
    assert seam_sweep.campaign('reason') is not False
    assert seam_sweep.campaign('native_result') is not False
