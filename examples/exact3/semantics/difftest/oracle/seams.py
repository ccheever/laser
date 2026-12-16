"""Stage published modules as siblings, then test through their public imports."""
from test_report import checked
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess as sp
import sys
import tempfile
from interface import verify

def stage_shared(dest):
    paths = {}
    for path in sorted(Path('shared').glob('*.lsrk')):
        if path.stem.endswith('_tests'):
            continue
        shutil.copyfile(path, dest/path.name)
        paths[str(path)] = hashlib.sha256(path.read_bytes()).hexdigest()
    return paths

def probe_shared(dest, only=None, mutate=False):
    versions = stage_shared(dest)
    shutil.copyfile('shared.lsrk', dest/'shared.lsrk')
    paths = sorted(Path('shared').glob((only or '*')+'_tests.lsrk'))
    assert paths
    if not only:
        verify()
        paths.append(Path('oracle/provider_tests.lsrk'))
        providers={'cc_shared':'contract/cli/shared','ct_shared':'contract/types/shared',
                   'cp_types':'engine/core-plan/types','text':'base/text'}
        for alias, file in providers.items():
            src=Path('vendor',file+'.lsrk')
            shutil.copyfile(src,dest/(alias+'.lsrk'))
            versions[str(src)]=hashlib.sha256(src.read_bytes()).hexdigest()
        # origin-state/time calls private decimal and origin helpers.
        body=['from "text.lsrk" import base_validate, base_compare']
        for name in ['num/records','num/decimal','engine/origin-state/types','engine/origin-state/time']:
            src=Path('vendor',name+'.lsrk')
            body.append(src.read_text())
            versions[str(src)]=hashlib.sha256(src.read_bytes()).hexdigest()
        (dest/'os_time.lsrk').write_text('\n'.join(body))
    imports, bodies = {}, []
    for path in paths:
        for line in path.read_text().splitlines():
            if line.startswith('from '):
                source, names = line.split(' import ')
                imports.setdefault(source, {}).update(dict.fromkeys(names.split(', ')))
            else:
                bodies.append(line)
    guard = only in (None,'strings')
    if guard:
        bodies.append(Path('oracle/strings_bounds.lsrk').read_text())
    entry = dest/'seams.lsrk'
    header = [k+' import '+', '.join(v) for k,v in imports.items()]
    entry.write_text('\n'.join(header+bodies)+'\n')
    laser = os.environ['LASER']
    wasm = dest/'seams.wasm'
    obj = json.loads(sp.check_output([laser,'build',entry,'--target=wasm32','--release','--lean','-o',wasm,'--json']))
    assert obj['ok'] and obj['verification_mode']=='lean4'
    count = int(sp.check_output(['node','oracle/wasm.js',wasm,'strings' if guard else '']))
    if mutate:
        return count
    test = json.loads(sp.check_output([laser,'test',entry,'--json']))
    checked(test,entry)
    assert test['ok'] and len(test['arms'])==3 and test['passed']==count>0
    print('shared',count,'tests per target',flush=True)
    return dict(sha256=versions, tests=count, arms=test['arms'], wasm=count,
                approved=obj['lean_approved'], residual=obj['lean_total']-obj['lean_approved'])

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        print(probe_shared(Path(tmp), *sys.argv[1:]))
