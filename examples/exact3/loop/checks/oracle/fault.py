"""Use a checked Wasm replay for fault rejection without rebuilding Rust."""
import os,re,subprocess,tempfile
from pathlib import Path
from vectors import stage
laser=os.environ['LASER']
root=Path.cwd()

def probe(d, change=None):
    stage(d)
    source=(d/"replay.lsrk").read_text()
    if change:
        old,new=change
        assert old in source
        source=source.replace(old,new,1)
    names=re.findall(r'pub fn (test_lo_checks_\w+)\(\)',source)
    assert names
    calls=['@export_abi','pub fn lo_checks_probe() -> u32:','\tfacets no_gc, fuel']
    calls.extend(f'\tif not {name}(): return {n}' for n,name in enumerate(names,1))
    (d/"probe.lsrk").write_text(source+'\n'+'\n'.join(calls)+'\n\treturn 0\n')
    command=[laser,'build','probe.lsrk','--dev','--lean','--target=wasm32','--wasm-ld-arg=-zstack-size=2097152','-o','probe.wasm']
    subprocess.run(command,cwd=d,check=True,stdout=subprocess.DEVNULL)
    subprocess.run(["node",root/"oracle/probe.cjs","probe.wasm"],cwd=d,check=True)
    return len(names)

if __name__=="__main__":
    with tempfile.TemporaryDirectory() as d:
        print(probe(Path(d)))
