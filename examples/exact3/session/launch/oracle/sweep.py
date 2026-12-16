"""Run the relevant frozen cases on each kmutate candidate in isolation."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import sys
import tempfile
import render
from replay_result import complete

def program(name):
    source = Path(name+'.lsrk').read_text().replace('../types.lsrk','types.lsrk')
    if name in ('streams','walk','index'):
        source+=Path('oracle/'+name+'-tests.lsrk').read_text()
    elif name=='queue':
        actor=Path('actor.lsrk').read_text()
        source+=actor[actor.index('pub fn ses_launch_probe'):actor.index('@export_abi\npub fn ses_launch_hold')]
        source+=Path('oracle/queue-tests.lsrk').read_text()
    elif name in ('startup','actor'):
        source += Path('oracle/'+name+'-tests.lsrk').read_text()
    else:
        if name in ('close','resolved','identity'):
            if name=='identity':
                close=Path('close.lsrk').read_text()
                source='from "number.lsrk" import base_digits\n'+source
                source+=close[close.index('fn ses_launch_write'):close.index('fn ses_launch_edits')]
                source+=Path('oracle/identity-tests.lsrk').read_text()
            elif name=='close':
                source += Path('oracle/replay.lsrk').read_text()
            else:
                close=Path('close.lsrk').read_text()
                source+=close[close.index('fn ses_launch_write'):close.index('fn ses_launch_number')]
                source+=Path('oracle/scene-tests.lsrk').read_text()
        kind = {'identity':'digest','close':'end','resolved':'scene'}[name]
        for i,line in enumerate(Path('oracle/vectors.jsonl').read_text().splitlines()):
            tag,*args = json.loads(line)
            if tag==kind or (kind=='scene' and tag=='replace'):
                source += f'\npub fn test_ses_launch_{tag}_{i}() -> bool:\n'
                source += {'digest':render.digest_case,'end':render.end_case,'scene':render.scene_case,'replace':render.replace_case}[tag](*args)
    return source


def main(name,directory):
    file=Path(directory)/'probe.lsrk'
    if name=='whole':
        from build_source import assemble
        source=assemble(file.parent,types=os.environ['SESSION_TYPES'])+'\n'+render.replay()
        file.write_text(source)
        result=subprocess.check_output([os.environ['LASER'],'test',file,'--json'],text=True)
        assert complete(json.loads(result),file)['ok']
        return
    source=program(name)
    if name in ('startup','actor'):
        shutil.copyfile(Path(os.environ['SESSION_TYPES']),file.parent/'types.lsrk')
    for provider in Path('vendor/base').glob('*.lsrk'):
        shutil.copyfile(provider,file.parent/provider.name)
    file.write_text(source)
    wasm=file.with_suffix('.wasm')
    subprocess.run([os.environ['LASER'],'build',file,'--release','--lean','--target=wasm32',
                    '-o',wasm],check=True)
    n=subprocess.check_output(['node','oracle/wasm.js',wasm],text=True)
    assert int(n)==source.count('pub fn test_')>0


if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as directory:
        main(sys.argv[1],directory)
