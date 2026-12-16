"""Re-run tests hidden by a stack overflow, retaining the original termination."""
from pathlib import Path
import re, subprocess, json, os
from suite import work,tree,cli,modules

case=re.compile(r'^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)',re.M)
def collect(label):
    path=work/(label+'.json')
    result=json.loads(path.read_text())
    output=(work/(label+'.log')).read_text(errors='replace')
    m=re.search(r'Running tests/it/main.rs \((.*?)\)',output)
    assert m,output[-700:]
    it=tree/m[1]
    env=dict(os.environ,TMPDIR=str(work/'tmp'))
    env.pop('EXACT_ROOT',None)
    cwd=tree/cli
    names=re.findall(r'^(.+): test$',subprocess.check_output([it,'--list'],text=True,cwd=cwd,env=env),re.M)
    assignment=output[m.end():].split('     Running ',1)[0]
    done=dict(case.findall(assignment))
    missing=[n for n in names if n not in done]
    aborted=[]
    extra=[]
    logs=[]
    def retry(batch):
        p=subprocess.run([it,'--exact','--test-threads=1',*batch],cwd=cwd,env=env,
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors='replace')
        observed=dict(case.findall(p.stdout))
        logs.append(p.stdout)
        extra.extend(observed.items())
        rest=[n for n in batch if n not in observed]
        if rest:
            if len(batch)==1:
                assert p.returncode<0 and 'stack overflow' in p.stdout,p.stdout[-500:]
                aborted.extend(rest)
            else:
                for n in rest: retry([n])
    for n in missing:
        if n.startswith('stack_depth::'):retry([n])
    rest=[n for n in missing if not n.startswith('stack_depth::')]
    for i in range(0,len(rest),64):retry(rest[i:i+64])
    (work/(label+'-recovery.log')).write_text('\n'.join(logs))
    cases=case.findall(output)+extra
    dep=output.split('Running unittests src/lib.rs (target/debug/build/exact-agent-mcp/')[-1]
    assert dep!=output
    result.update(aborted=aborted,retried=len(missing),recovered=len(extra),
        dependent_passed=sum(t=='ok' for _,t in case.findall(dep)),
        passed=sum(t=='ok' for _,t in cases),ignored=sum(t=='ignored' for _,t in cases),
        failures=sorted(n for n,t in cases if t=='FAILED'))
    result['assigned']={m:sum(t=='ok' and n.startswith(m+'::') for n,t in cases) for m in modules}
    result['errors']=[line[:230].replace(str(work),'$WORK') for line in output.splitlines() if line.startswith(('error:','fatal runtime','  process didn'))]
    path.write_text(json.dumps(result,indent=2))
    print(label,result['passed'],len(result['failures']),aborted)
    return result

if __name__=='__main__':
    import suite
    suite.prepare()
    suite.suite('stock_full',True)
    collect('stock_full')
