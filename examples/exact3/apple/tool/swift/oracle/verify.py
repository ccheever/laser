from pathlib import Path
import json, re, os
from mutate import tests

def approvals(build):
    found = re.search(r'LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean',build)
    assert found,build[:300]
    approved,total=map(int,filter(None,found.groups()))
    return dict(approved=approved,residual=total-approved)

def differential(work,laser,run,src,sdk,extra=''):
    import cases as fixtures, jobs, row_jobs
    cases=tests()+'\n'+fixtures.tests()+'\n'+jobs.tests()+"\n"+row_jobs.tests()+'\n'+extra
    (work/'survey.lsrk').write_text(src+'\n'+cases)
    count=cases.count('pub fn test_at_')
    env=dict(os.environ,SDKROOT=str(sdk)) if sdk and sdk.exists() else os.environ
    native=json.loads(run(laser,'test','survey.lsrk','--pilot-fuel','200000000','--json',env=env))
    assert native['ok'] and native['passed']==count and native['failed']==0
    assert [(e['path'],e['status']) for e in native['entries']]==[('survey.lsrk','complete')]
    assert native['arms']==['native-o3','native-asan-ubsan','pilot']
    wasm=run(laser,'build','survey.lsrk','--release','--lean','--target=wasm32',
             '--wasm-ld-arg','-zstack-size=1048576','-o','survey.wasm')
    script=Path('../oracle/wasm.js').resolve()
    result=run('node',str(script),'survey.wasm',str(count))
    assert result.strip()==str(count)+' Wasm replays'
    return dict(arms=native['arms'],passed=count,wasm=count,wasm_lean=approvals(wasm),
                bytes=(work/'survey.wasm').stat().st_size)

if __name__=='__main__':
    from check import work,laser,run,source,sdk
    print(differential(work,laser,run,source(),sdk))
