"""Check the same shared files through real sibling imports and through the flat consumer."""
import json
from pathlib import Path

def imports(work,run,laser,arms,execute):
    probes={}
    for test in sorted(Path('shared').glob('*_tests.lsrk')):
        wasm=work/(test.stem+'.wasm')
        proof=json.loads(run(laser,'build',test,'--release','--lean','--target=wasm32','-o',wasm,'--json'))
        assert proof['ok'] and proof['verification_mode']=='lean4'
        item=probes[test.stem]=dict(approved=proof['checks_elided'],residual=proof['checks_emitted'])
        if execute:
            native=json.loads(run(laser,'test',test,'--json'))
            tests=json.loads(run('node','oracle/wasm.mjs',wasm))
            assert native['ok'] and native['arms']==arms and native['passed']==len(tests)>0
            item.update(passed=native['passed'],arms=arms,wasm=tests)
    assert probes
    return probes
