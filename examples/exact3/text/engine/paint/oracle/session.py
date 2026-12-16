"""Independent in-engine session checks. No arena crosses an ABI."""
import json
import os
from pathlib import Path
import runpy
import sys
root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root.parent/'oracle'))
from groups import fragment, members, here
from run import run, commands, test, laser, scratch
from seams import verify

def check():
    support=runpy.run_path(str(root/'oracle/stage.py'))['support']
    seams=['prepared_refs','paint_state','shape_wait','placements','levels','columns','safety','runs','breaks','discretionary','piece_map','alignment_map']
    sources=[*(here/p for p in support),*(here/'shared'/(s+'.lsrk') for s in seams),*members('paint',native=True)]
    production='\n'.join(fragment(p) for p in sources)
    (scratch/'session.lsrk').write_text(production)
    body=production+'\n'+(root/'oracle/session_test.lsrk').read_text()
    count=test(body,'exercise')
    lean={target:verify(run,laser,'session.lsrk',target) for target in ('native64','wasm32')}
    run(laser,'build','exercise.lsrk','--target=wasm32','--release','--lean','-o','replay.wasm')
    wasm=int(run('node',here/'oracle/wasm.mjs'))
    assert wasm==count
    return dict(lean=lean,passed_per_arm=count,wasm=wasm,commands=commands)

if __name__=='__main__':
    print(json.dumps(check(),indent=2))
