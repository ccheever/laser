"""Inject a small diagnostic arena in a second, test-only copy of its function."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

def edges(group):
    part=(group/'diagnostic.lsrk').read_text()
    assert part.count('arena_new(0)')==1
    bounded=part.replace('arena_new(0)','arena_new(8)').replace(
        '@export_abi\npub fn rc_keys_diagnostic(', 'fn rc_keys_bounded_error(')
    return '\n'+bounded+'\n'+(group/'oracle/edges.lsrk').read_text()

if __name__=='__main__':
    group=Path.cwd()
    sys.path.insert(0,str(group.parent/'oracle'))
    from keys_group import source
    from sibling import sibling
    imports=sibling(group)
    target=Path(os.environ['CARGO_TARGET_DIR'])
    laser=os.environ['LASER']
    work=Path(tempfile.mkdtemp(prefix='keys_edges.',dir=target))
    os.environ['TMPDIR']=str(work)
    (work/'tests.lsrk').write_text(source(group)+edges(group))
    def run(*cmd):
        return subprocess.check_output(cmd,cwd=work,text=True)
    result=json.loads(run(laser,'test','tests.lsrk','--json'))
    assert result['ok'] and result['passed'] and all(e['status']=='complete' for e in result['entries'])
    run(laser,'build','tests.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm')
    count=int(run('node',group.parent/'oracle/schedule/wasm.js'))
    assert count==result['passed']
    print('Additional three-arm and Wasm tests',count)
    if len(sys.argv)==1:
        file=group/'evidence.json'
        data=json.loads(file.read_text())
        data['rungs']['2']['edge_cases']=dict(command='python3 oracle/edges.py',
                                             three_arm=count,wasm=count,sibling_recheck=imports)
        file.write_text(json.dumps(data,indent=2)+'\n')
