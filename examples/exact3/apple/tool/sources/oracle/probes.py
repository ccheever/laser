"""Standalone host-boundary reproducers and fixture comparisons. Never start a simulator or server."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

root=Path(__file__).resolve().parents[1]
tree=Path(os.environ['RUST_TREE'])
work=Path(os.environ['TMPDIR'])/'probes'
work.mkdir(exist_ok=True)
sys.path.append(str(root.parent/'oracle'))
import native_report
from replay import lit
native_report.FLAGS.extend(['--pilot-fuel','100000000'])
env=dict(os.environ)
if env.get('AT_SDKROOT'): env['SDKROOT']=env['AT_SDKROOT']
laser=env['LASER']
stats={'commands':[]}

def call(args,run_env=env):
    args=[str(v) for v in args]
    stats['commands'].append(' '.join(args).replace(laser,'laser').replace(str(root.parent),'..').replace(str(work),'$WORK'))
    p=subprocess.run(args,cwd=work,env=run_env,text=True,capture_output=True)
    if p.returncode: raise RuntimeError(p.stdout[-900:]+p.stderr[-1800:])
    return p.stdout+p.stderr

def approvals(log):
    m=re.search(r'LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean',log)
    a,b=[int(n) for n in m.groups() if n]
    return dict(approved=a,residual=b-a)

def compare(name,src):
    path=name+'.lsrk'
    count=src.count('pub fn test_at_')
    (work/path).write_text(src)
    stats['commands'].append(native_report.command(path))
    passed=native_report.run(work,env,path,count,log=name+'.json')
    log=call([laser,'build',path,'--target=wasm32','--release','--lean','-o',name+'.wasm'])
    call(['node',root.parent/'oracle/wasm.js',name+'.wasm',count])
    stats[name]=dict(native=passed,wasm=passed,lean=approvals(log),sha256=hashlib.sha256(src.encode()).hexdigest())
    print(name,passed,'on all arms and Wasm',flush=True)

def hook_inputs():
    tests=tree/'apple/tool/tests'
    raw=(tests/'image_load.rs').read_text()
    args=(tests/'vectors/arguments.rs').read_text()
    def part(text,a,b):
        start=text.index(a)
        return text[start:text.index(b,start)]
    src=part(args,'fn attach(','#[test]')
    src+=r'''
fn main(){
    let home=std::path::Path::new(env!("RUST_TREE"));
    let image_host_src=std::fs::read_to_string(home.join("apple/swift/ImageHost.swift")).unwrap();
    let image_load_src=std::fs::read_to_string(home.join("apple/swift/ImageLoad.swift")).unwrap();
'''
    for variable,end in [('seeded_no_hook','let bin_no_hook'),('seeded_stale','let bin_stale'),('swapped','let bin_swapped')]:
        src+=part(raw,'let '+variable+' =',end)
        src+=f'std::fs::write("{variable}",{variable}).unwrap();\n'
    src+=r'''
    let icon=include_str!(concat!(env!("RUST_TREE"),"/vector/tests/arguments/app.contract")).split_once("component Icon").unwrap().1;
    for (i,(text,needle,value)) in [("x","x","y"),("","x","y"),("xx","x","y"),(icon,"  view\n    svg","replacement")].iter().enumerate(){
        let ans=attach(text,needle,value);
        if let Err(ref e)=ans {assert!(e.contains("expected one anchor"));}
        std::fs::write(format!("attach{i}"),ans.unwrap_or_default()).unwrap();
    }
}
'''
    (work/'harvest.rs').write_text(src)
    call(['rustc','--edition=2021','harvest.rs','-o','harvest'],os.environ)
    call(['./harvest'])
    host=(tree/'apple/swift/ImageHost.swift').read_bytes()
    load=(tree/'apple/swift/ImageLoad.swift').read_bytes()
    yield host,b'notifyImageLoadedHook(self, id, n.generation, view.loadedKind, source, view)',b'',1,(work/'seeded_no_hook').read_bytes()
    yield load,b'guard sessionView.currentImageSource(applied, id) == entry.identity.source else {',b'guard true else {',1,(work/'seeded_stale').read_bytes()
    yield load,b'sessionView.nativeInput(target, entry.event)',b'sessionView.nativeInput(target, .load)',0,(work/'swapped').read_bytes()
    icon=(tree/'vector/tests/arguments/app.contract').read_bytes().split(b'component Icon',1)[1]
    for i,text in enumerate([b'x',b'',b'xx',icon]):
        yield text,b'x' if i<3 else b'  view\n    svg',b'y' if i<3 else b'replacement',2,(work/f'attach{i}').read_bytes()
    for a,b,c,mode in [(b'aaaa',b'aa',b'X',0),(b'aaa',b'aa',b'X',0),(b'xx',b'x',b'Y',1),(b'abc',b'c',b'123',0),(b'abc',b'd',b't',0),(b'xxx',b'x',b'',0)]:
        yield a,b,c,mode,a.replace(b,c,1 if mode==1 else -1)

def hook_tests():
    def k(s): return lit(s.hex() or '-')
    for n,(text,needle,value,mode,want) in enumerate(hook_inputs()):
        args=f'input: {k(text)}, needle: {k(needle)}, value: {k(value)}, mode: {mode}, edit count: hits.as_mut_slice(), edit dst: buf.as_mut_slice()'
        capacity=len(want)
        short=''
        if capacity:
            short=f'if at_sources_fixture_patch({args}.take_mut({capacity-1}))!=-1 or buf[0]!=77: return false'
        yield f'''@export_abi
pub fn test_at_sources_hook_{n}() -> bool:
	var hits: FixedArray[u32, 1]=fixed_new()
	var buf: FixedArray[u8, {capacity+1}]=fixed_new()
	buf[0]=77
	buf[{capacity}]=77
	{short}
	if at_sources_fixture_patch({args}.take_mut({capacity}))!={capacity}: return false
	return hits[0]=={text.count(needle)} and buf[{capacity}]==77 and buf.as_slice().eq_at(0,{k(want)})
'''
    yield '''@export_abi
pub fn test_at_sources_bad_patch() -> bool:
	var hits: FixedArray[u32, 1]=fixed_new()
	var buf: FixedArray[u8, 1]=fixed_new()
	if at_sources_fixture_patch(input: b"a", needle: b"", value: b"x", mode: 0, edit count: hits.as_mut_slice(), edit dst: buf.as_mut_slice())!=-1: return false
	if at_sources_fixture_patch(input: b"a", needle: b"a", value: b"x", mode: 3, edit count: hits.as_mut_slice(), edit dst: buf.as_mut_slice())!=-1: return false
	return at_sources_fixture_patch(input: b"a", needle: b"a", value: b"x", mode: 0, edit count: hits.as_mut_slice().take_mut(0), edit dst: buf.as_mut_slice())==-1
'''

def main():
    files=sorted(Path('repro').glob('*.lsrk'))
    assert len(files)==11
    stats['reproducers']=[str(p) for p in files]
    compare('boundaries','\n'.join(p.read_text() for p in files))
    code=Path('oracle/fixture_patch.lsrk').read_text()
    tests='\n'.join(hook_tests())
    compare('hooks',code+'\n'+tests)
    (work/'fixture_patch.lsrk').write_text(code)
    log=call([laser,'build','fixture_patch.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libpatch.a'])
    stats['patch_lean']=approvals(log)
    shutil.copyfile('oracle/patches.rs',work/'patches.rs')
    call(['rustc','--edition=2021','-O','patches.rs','-L','native=.','-lstatic=patch','-o','patches'],os.environ)
    count=1000000 if '--full' in sys.argv else 1000
    stats['generated']=int(call(['./patches',count]).strip())
    assert stats['generated']==count
    if '--full' in sys.argv:
        import fast
        stats['survey']=fast.run(work,env,Path('oracle/fixture_patch.lsrk'),tests)
    (work/'probes.json').write_text(json.dumps(stats,indent=2)+'\n')
if __name__=='__main__': main()
