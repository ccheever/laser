"""Verify the lead's shared import and run the same tests as wasm exports."""
import hashlib
import json
import os
import shutil
import subprocess
from join import root, joined


def modules(work):
    laser = os.environ['LASER']
    types = root.parent/'types.lsrk'
    shutil.copyfile(types, work/'types.lsrk')
    content = joined()
    names = 'from "types.lsrk" import WebSpan, WebPaintUpdate\n'
    local = ''.join('  '*(len(s)-len(s.lstrip('\t')))+s.lstrip('\t')+'\n'
                    for s in types.read_text().splitlines())
    assert content.count(local) == 1
    (work/'group.lsrk').write_text(names+content.replace(local,''))
    subprocess.run([laser, 'check', 'group.lsrk'], cwd=work, check=True)
    return 'laser check group.lsrk (sibling types.lsrk)'


def wasm_tests(work, count):
    text = (work/'tests.lsrk').read_text()
    source = text.replace('pub fn test_web_edits_', '@export_abi\npub fn test_web_edits_')
    (work/'replay.lsrk').write_text(source)
    command = ['build','replay.lsrk','--release','--lean','--target=wasm32','-o','replay.wasm']
    subprocess.run([os.environ['LASER'], *command], cwd=work, check=True)
    result = subprocess.check_output(['node', root/'oracle/wasm-tests.mjs','replay.wasm',str(count)], cwd=work)
    info={}
    for tool in ('clang','wasm-ld','node'):
        if shutil.which(tool):
            info[tool]=subprocess.check_output([tool,'--version'],text=True).splitlines()[0]
    return dict(tools_on_path=info, source_sha256=hashlib.sha256(source.encode()).hexdigest(),
                wasm_sha256=hashlib.sha256((work/'replay.wasm').read_bytes()).hexdigest(),
                command='laser '+' '.join(command), run='node oracle/wasm-tests.mjs replay.wasm <count>', **json.loads(result))
