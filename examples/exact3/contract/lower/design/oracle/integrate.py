from stage import work, lower, stage, overlay
from adapter.install import install
from harvest import harvest
import re, os, shutil

def integrate(run):
    stage()
    install(lower,work)
    results={}
    for package in ['contract-lower','exact-core-eval','adapted']:
        trace=work/('reached_'+package)
        if trace.exists(): shutil.rmtree(trace)
        trace.mkdir()
        os.environ['DESIGN_TRACE']=str(trace)
        if package=='adapted':
            harvest(run,'adapter')
            results[package]={'vectors':'matched'}
        else:
            log=run(package,['cargo','test','--offline','--locked','--no-fail-fast','-p',package],overlay)
            suites=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
            passed,failed,ignored=[sum(map(int,v)) for v in zip(*suites)]
            assert passed and not failed
            results[package]=dict(passed=passed,failed=failed,ignored=ignored)
        hits=sorted(p.name for p in trace.iterdir())
        assert hits,package+' did not call K'
        results[package]['calls']=hits
        print(package,results[package],flush=True)
    return results
