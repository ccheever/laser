import re
from group_runner import run,work,repo,evidence,laser

def wasm():
    names=re.findall(r'^pub fn (test_cli_\w+)\(\) -> bool:',(work/'replay.lsrk').read_text(),re.M)
    assert names and len(set(names))==len(names)
    args=[arg for name in names for arg in ('--wasm-export','laser_'+name)]
    run(1,'wasm_build',[laser,'build','replay.lsrk','--release','--lean','--target=wasm32',
                         *args,'-o','imports.wasm'])
    actual=run(2,'wasm',['node',repo.parent/'shared/oracle/wasm.js','imports.wasm',*names])
    assert actual.splitlines()==names
    evidence['rungs']['2'][-1].update(passed=len(names),target='wasm32')
