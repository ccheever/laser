"""Replay raw representation boundaries independently from the Rust corpus."""
import hashlib,json,os,shutil
from pathlib import Path
from assembly import assemble
from stage import work
from outcomes import require_complete

def verify(run,evidence):
    laser=os.environ['LASER']
    folder=work/'limits'
    folder.mkdir(exist_ok=True)
    shutil.copyfile('../types.lsrk',folder/'types.lsrk')
    from assembly import stage_shared
    stage_shared(folder)
    shutil.copyfile('vendor/base/007/fields.lsrk',folder/'fields.lsrk')
    suite=assemble()+'\n'+Path('oracle/private.lsrk').read_text()+'\n'+Path('oracle/boundaries.lsrk').read_text()
    from allocation import allocation_tests
    suite+=allocation_tests(suite)+'\n'+Path('oracle/constant_limits.lsrk').read_text()+'\n'+Path('oracle/observe_limits.lsrk').read_text()
    src=folder/'limits.lsrk'
    src.write_text(suite)
    result=json.loads(run(laser,'test',src,'--json','--pilot-fuel','200000000','--native-timeout-ms','3600000'))
    entry=require_complete(result,src)
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    wasm=folder/'limits.wasm'
    run(laser,'build',src,'--release','--lean','--target=wasm32','-o',wasm)
    calls=int(run('env','BINDINGS_LIMITS=1','node','oracle/wasm.mjs',wasm))
    report=dict(entry=entry,compiler_pin=evidence['compiler_pin'],host=evidence['host'],
                commands=evidence['rung1']['commands'],sha256=hashlib.sha256(suite.encode()).hexdigest(),
                arms=result['arms'],passed=result['passed'],wasm_calls=calls)
    print(result['passed'],result['arms'],calls)
    Path('limits.json').write_text(json.dumps(report,indent=2)+'\n')
