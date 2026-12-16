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
    results["controls"]=bypass(results)
    return results

def require_hits(expected,observed):
    missing=set(expected)-set(observed)
    if missing:
        raise AssertionError('unobserved design calls: '+','.join(sorted(missing)))

def bypass(results):
    """Run real consumers. Trace markers only establish that a fault fired."""
    import subprocess
    from stage import oracle
    expected=set(re.findall(r'^pub fn (cl_\w+)\(', (work/'abi/design.rs').read_text(),re.M))
    reached={name for info in results.values() for name in info['calls']}
    require_hits(expected,reached)
    assert expected and {'cl_declare_theme','cl_theme_design','cl_theme_document'} <= set(results['exact-core-eval']['calls'])
    assert {'cl_theme_scan_read','cl_theme_keys'}<=set(results['adapted']['calls'])
    folder=work/'bypass'
    folder.mkdir(exist_ok=True)
    marker=folder/'skipped'
    # Get paths from the live test run. The cargo layout varies by version.
    log=(work/'contract-lower.log').read_text()
    regression=re.search(r'Running tests/llp1245_regressions.rs \((.*)\)',log)[1]
    trace=work/'reached_adapted'
    def exe(name): return (trace/name).read_text().splitlines()[0]
    targets={'lower':[regression,'--test-threads=1'],
             'public':[exe('cl_package_unband')],
             'private':[exe('cl_theme_number_tokens'),'design_','--nocapture','--test-threads=1']}
    def attempt(suite,name='',control=''):
        marker.unlink(missing_ok=True)
        env=os.environ.copy()
        for key in ('DESIGN_TRACE','DESIGN_SKIP','DESIGN_REPLACE'): env.pop(key,None)
        if name: env.update({control:name,'DESIGN_BYPASS_MARKER':str(marker)})
        proc=subprocess.run(targets[suite],cwd=lower,env=env,capture_output=True,text=True,timeout=120)
        log=proc.stdout+proc.stderr
        (folder/(suite+'-'+name+'-'+control+'.log')).write_text(log)
        if name: assert marker.is_file() and marker.read_text()==name,('control not reached',name)
        if proc.returncode:
            assert proc.returncode==101 and 'test result: FAILED.' in log,(suite,name,proc.returncode,log[-600:])
            return 'failed test'
        if suite=='lower':
            assert 'test result: ok.' in log
            return None
        if suite=='public':
            rows=[line for line in proc.stdout.splitlines() if line[:2] in ('B ','L ','U ')]
            path=oracle/'vectors.tsv'
        else:
            rows=[line.split('DESIGN ',1)[1] for line in proc.stdout.splitlines() if 'DESIGN [' in line]
            path=oracle/'private.jsonl'
        reference=path.read_text().splitlines()
        if rows!=reference:
            for i,(got,want) in enumerate(zip(rows,reference)):
                if got!=want: return 'answer '+str(i+1)
            return 'answer count'
    for suite in targets:
        assert attempt(suite) is None,('baseline failed',suite)
    checks={}
    for name in sorted(expected):
        if name in ('cl_declare_theme','cl_theme_design'):
            suite='lower'
        else:
            assert name in results['adapted']['calls'],name
            # The private raw band comparison also invokes the checked
            # helper. Always use the public Rust vectors for that API.
            suite='public' if name=='cl_theme_banded' or exe(name)==targets['public'][0] else 'private'
        checks[name]=dict(suite=suite,skip=attempt(suite,name,'DESIGN_SKIP'),
                          replace=attempt(suite,name,'DESIGN_REPLACE'))
        if name=='cl_theme_document':
            # The lower regressions use external designs. Their inline
            # count really is zero. Keep the stock skip control as well
            # as both controls on the inline declaration fixture.
            checks[name]['lower_skip']=attempt('lower',name,'DESIGN_SKIP')
            assert checks[name]['lower_skip']
        print(name,checks[name],flush=True)
    missed=[n for n,r in checks.items() if not r['skip'] or not r['replace']]
    assert not missed,('undetected adapter controls',missed)
    return checks
