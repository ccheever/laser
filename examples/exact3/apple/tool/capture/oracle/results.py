"""Compare original and adapted named suites, retaining failed test output."""
from pathlib import Path
from workspace import work
import json,os,sys,subprocess,re

def join():
    env=dict(os.environ,AT_WORK=str(work))
    code="""import sys, json, os
sys.path.insert(0, 'oracle')
import combined
result = combined.build(['controls', 'selection', 'capture'])
with open(os.environ['CAP']+'/joined.json','w') as f:
    json.dump(result,f)
"""
    subprocess.run([sys.executable,'-B','-c',code],cwd='..',env=env,check=True)

def save(label,data):
    (work/(label+'.json')).write_text(json.dumps(data,indent=2))

def read(label):
    return json.loads((work/(label+'.json')).read_text())

def integration():
    record={}
    for label in ['stock','adapted']:
        result={**read(label),**read(label+'-extended'),**read(label+'-worker')}
        for name,r in result.items():
            if r['failed']:
                output=(work/f'{label}-{name}.log').read_text()
                # Capture the failure for review, dropping machine-specific paths.
                error=output.split('failures:\n',1)[-1][-4500:]
                for key in ['CAP','LANE_ROOT','CARGO_TARGET_DIR','HOME']:
                    if os.environ.get(key): error=error.replace(os.environ[key],'$'+key)
                r['output']=error
        record[label]=result
    for name,entry in record['stock'].items():
        adapted=record['adapted'][name]
        for field in ['command','passed','failed','ignored','filtered']:
            if entry[field]!=adapted[field]:
                raise RuntimeError(f"{name} changed {field}: {entry[field]} -> {adapted[field]}")
        if name!='library' and (adapted['failed'] or (name!='clipboard' and not adapted['passed'])):
            raise RuntimeError('primary suite did not pass '+name)
    return record

def replay_native(code,data):
    from vectors import replay
    import native_report
    tests=replay(data)+'\n'+Path('oracle/regressions.lsrk').read_text()+'\n'+Path('oracle/provider_edges.lsrk').read_text()
    from request_vectors import tests as request_tests
    tests+=request_tests()
    n=len(re.findall(r'^pub fn test_at_',tests,re.M))
    (work/'replay.lsrk').write_text(code+tests)
    passed=native_report.run(work,os.environ,'replay.lsrk',n)
    args=['build','replay.lsrk','--release','--lean','--target=wasm32','-o','replay.wasm']
    log=subprocess.check_output([os.environ['LASER']]+args,cwd=work,text=True,stderr=subprocess.STDOUT)
    counts=re.search(r'LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean',log)
    a,total=[int(v) for v in counts.groups() if v]
    js=Path('../oracle/wasm.js').resolve()
    out=subprocess.check_output(['node',js,'replay.wasm',str(passed)],cwd=work,text=True)
    return dict(command=native_report.command('replay.lsrk'),passed=passed,vectors=len(data.splitlines()),
                arms=['native-o3','native-asan-ubsan','pilot'],wasm=dict(command='laser '+' '.join(args),
                execution=f'node ../oracle/wasm.js replay.wasm {passed}',passed=int(out.split()[0]),approved=a,residual=total-a))

def worker(label):
    from suites import suite
    result=suite(label,'worker',['exact-macos','--test','worker','--','--test-threads=1'])
    save(label+'-worker',dict(worker=result))

def summary():
    joined=read('joined')
    joined['sources']=len(joined.pop('order'))
    return dict(joined=joined,adapter_bypasses=read('bypass'),clipboard_arguments=read('arguments'),
                manifest_comparisons=read('grants'),suites=integration(),
                exclusions=['No PID 1 signal','No simulator creation or device installation','No independent review'])
