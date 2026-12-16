"""Fast check for seeded source faults. Only the test graph exports the probe."""
from pathlib import Path
import os,re,subprocess,tempfile
from vectors import stage,tests

def module(dst,replace=None):
    stage(dst)
    source='\n'.join(Path(p).read_text() for p in Path('order').read_text().split())
    if replace:
        a,b=replace
        assert a in source
        source=source.replace(a,b,1)
    replay=Path('oracle/replay.lsrk').read_text()+'\n'+'\n'.join(tests())
    names=re.findall(r'pub fn (test_lo_storage_\w+)\(\)',replay)
    calls=['@export_abi','pub fn lo_storage_probe() -> u32:','\tfacets no_gc, fuel']
    calls.extend(f'\tif not {name}(): return {i+1}' for i,name in enumerate(names))
    calls.append('\treturn 0')
    (dst/'batch.lsrk').write_text(source+'\n'+replay+'\n'+'\n'.join(calls)+'\n')
    return names

def probe(dst,replace=None):
    names=module(dst,replace)
    cmd=[os.environ['LASER'],'build','batch.lsrk','--dev','--lean','--target=wasm32','--wasm-ld-arg=-zstack-size=2097152','-o','batch.wasm']
    subprocess.run(cmd,cwd=dst,check=True,stdout=subprocess.DEVNULL)
    p=subprocess.run(['node',str(Path('oracle/probe.cjs').resolve()),'batch.wasm'],cwd=dst,capture_output=True,text=True)
    if p.returncode:
        raise RuntimeError(p.stderr)
    result=int(p.stdout)
    if result: return names[result-1]
    return None

if __name__=='__main__':
    with tempfile.TemporaryDirectory() as temp:
        bad=probe(Path(temp))
        if bad: raise SystemExit(bad)
