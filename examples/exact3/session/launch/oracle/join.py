"""Use the lead assembler read-only and leave all outputs in group scratch."""
import json
import os
from pathlib import Path
import sys
import tempfile


def joined(run,target,laser):
    root=Path.cwd()
    sys.path.insert(0,str(root.parent/'oracle'))
    from combined import assemble
    os.chdir(root.parent)
    try:
        groups=json.loads(Path('joined.json').read_text())['groups']
        if 'launch' not in groups:
            groups.append('launch')
        staged={}
        with tempfile.TemporaryDirectory(dir=target) as tmp:
            d=Path(tmp)
            assemble(groups,d,staged)
            result=dict(groups=groups,sha256=staged['sha256'])
            for arch in ('native64','wasm32'):
                v=json.loads(run(laser,'verify','session.lsrk','--lean','--target='+arch,
                                 '--json',cwd=d).stdout)
                assert v['ok'] and v['lean_certify_ok']
                count=v['lean_approved_sites']
                result[arch]=dict(approved=count,residual=v['lean_total_sites']-count)
                print(arch,result[arch],flush=True)
            run(laser,'build','session.lsrk','--release','--lean','--emit-abi','.',
                '--static-lib','libsession.a',cwd=d)
            run(laser,'build','session.lsrk','--release','--lean','--target=wasm32',
                '-o','session.wasm',cwd=d)
            result['bytes']={n:(d/n).stat().st_size for n in ('libsession.a','session.wasm')}
            return result
    finally:
        os.chdir(root)
