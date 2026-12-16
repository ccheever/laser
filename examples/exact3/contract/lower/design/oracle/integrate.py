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
    results["bypass_rejected"]=bypass(results)
    return results

def require_hits(expected,observed):
    missing=set(expected)-set(observed)
    if missing:
        raise AssertionError('unobserved design calls: '+','.join(sorted(missing)))

def bypass(results):
    """Force an early return at every generated entry in a real caller."""
    import subprocess
    expected=set(re.findall(r'^pub fn (cl_\w+)\(', (work/'abi/design.rs').read_text(),re.M))
    traced={}
    for suite in ('contract-lower','exact-core-eval','adapted'):
        for name in results[suite]['calls']:
            traced[name]=(work/('reached_'+suite)/name).read_text().partition('\n')[::2]
    require_hits(expected,traced)
    assert expected and {'cl_declare_theme','cl_theme_design'} <= set(results['exact-core-eval']['calls'])
    assert {'cl_theme_scan_read','cl_theme_keys'}<=set(results['adapted']['calls'])
    scratch=work/'bypass'
    scratch.mkdir(exist_ok=True)
    marker=scratch/'skipped'
    refused=[]
    for name in sorted(expected):
        binary,test=traced[name]
        marker.unlink(missing_ok=True)
        (scratch/name).unlink(missing_ok=True)
        args=[binary]
        if test and test!='main':
            args+=['--exact',test,'--test-threads=1']
        env=dict(os.environ,DESIGN_SKIP=name,DESIGN_TRACE=str(scratch),DESIGN_BYPASS_MARKER=str(marker))
        def attempt(argv):
            return subprocess.run(argv,cwd=lower,env=env,stdout=subprocess.DEVNULL,
                                  stderr=subprocess.DEVNULL,timeout=120)
        attempt(args)
        if not marker.exists() and len(args)>1:
            attempt([binary,'--test-threads=1'])
        assert marker.is_file() and marker.read_text()==name,('bypass not reached',name,test)
        # This must fail even when the early return happened to agree with Rust.
        seen={f.name for f in scratch.iterdir()}
        try:
            require_hits([name],seen)
        except AssertionError:
            refused.append(name)
        else:
            raise AssertionError('bypassed entry accepted: '+name)
    print('Bypassed calls rejected',len(refused),flush=True)
    return refused
