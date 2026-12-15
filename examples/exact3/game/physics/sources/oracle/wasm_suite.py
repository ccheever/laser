"""Exercise the private state assertions and Rust replay batches on Wasm."""
import re
from overlay import root, work

def wasm_suite(run,laser,src):
    cases=re.findall(r'^pub fn (test_\w+)\(\) -> bool:',src,re.M)
    assert cases
    driver='\n@export_abi\npub fn ps_all() -> u32:\n\tfacets fuel\n'
    for i,name in enumerate(cases,1):
        driver+=f'\tif not {name}(): return {i}\n'
    (work/'suitewasm.lsrk').write_text(src+driver+'\treturn 0\n')
    run(laser,'build','suitewasm.lsrk','--release','--lean','--target=wasm32','-o','suite.wasm')
    failure=int(run('node',root/'suite.js'))
    assert not failure, cases[failure-1]
    return len(cases)
