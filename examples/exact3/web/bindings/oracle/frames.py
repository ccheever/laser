"""Focused join with the actual shared frame provider. The full join runs separately."""
from pathlib import Path
import json,hashlib,os,shutil
from assembly import assemble
from stage import work

def verify(run,evidence):
    dest=work/'frames'
    dest.mkdir(exist_ok=True)
    shutil.copyfile('../types.lsrk',dest/'types.lsrk')
    from assembly import stage_shared
    stage_shared(dest)
    shutil.copyfile('vendor/base/007/fields.lsrk',dest/'fields.lsrk')
    provider=Path('../expressions/frames.lsrk')
    header,body=provider.read_text().split('\n',1)
    assert header.startswith('from "types.lsrk" import ')
    src=dest/'framejoin.lsrk'
    src.write_text(header+'\n'+assemble()+'\n'+body)
    report=evidence['rung1']
    report.update(compiler_pin=evidence['compiler_pin'],provider=str(provider),
                  sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    laser=os.environ['LASER']
    for target in ['native64','wasm32']:
        data=json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
        assert data['ok'] and data['lean_certify_ok'] and data['verification_mode']=='lean4'
        approved=data['lean_approved_sites']
        report[target]=dict(approved=approved,residual=data['lean_total_sites']-approved)
    run(laser,'build',src,'--release','--lean','--static-lib',dest/'libframejoin.a')
    wasm=dest/'framejoin.wasm'
    run(laser,'build',src,'--release','--lean','--target=wasm32','-o',wasm)
    report['wasm']=json.loads(run('node','oracle/frames.mjs',wasm))
    print(report['wasm'])
    Path('frames.json').write_text(json.dumps(report,indent=2)+'\n')
