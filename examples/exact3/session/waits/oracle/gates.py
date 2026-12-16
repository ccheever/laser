"""Public Rust suite, dependency and wait tests against the same CLI."""
from check import Path, env, d, run, re, json
from integrate import browser

def results(log):
    targets=[]
    for part in re.split(r'^ *(?:Running |Doc-tests )',log,flags=re.M)[1:]:
        count=re.findall(r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',part,re.M)
        if not count:continue
        name=part.split(' (')[0].splitlines()[0]
        if name=='unittests src/lib.rs':name=re.search(r'/(exact_session(?:_host_engine)?)-[a-f0-9]+\)',part)[1]
        failed=sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED$',part,re.M)))
        targets.append(dict(target=name,passed=int(count[-1][0]),failed=int(count[-1][1]),ignored=int(count[-1][2]),failures=failed))
    return dict(targets=targets,**{k:sum(t[k] for t in targets) for k in ('passed','failed','ignored')})

def integrated(w):
    # Keep socket paths within sockaddr_un on Linux.
    env['TMPDIR']=str(d.parent.parent)
    env['EXACT_SESSION_TEST_PREBUILT']='1'
    package=browser(w)
    run('cargo','build','--offline','--locked','-p','exact-cli','--bins',cwd=w)
    log=run('cargo','test','--offline','--locked','--no-fail-fast','-p','exact-session','-p','exact-session-host-engine','--','--test-threads=1',cwd=w,allow=True)
    (d/(w.name+'.log')).write_text(log)
    counts=results(log)
    counts['browser']=package
    counts['wait_units']=len(re.findall(r'^test (?:condition|observed)::tests::.* \.\.\. ok$',log,re.M))
    counts['exit']=run.code
    log=run('cargo','test','--offline','--locked','-p','exact-session','--test','wait_conditions','--','--ignored','hourly_web','--test-threads=1',cwd=w,allow=True)
    (d/(w.name+'-web.log')).write_text(log)
    counts['web']=results(log)
    counts['web']['exit']=run.code
    print({k:v for k,v in counts.items() if k!='targets'},flush=True)
    return counts

def failure_output(log):
    """Keep the useful first lines while omitting addresses and huge dumps."""
    failures={}
    for name in set(re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M)):
        marker="thread '"+name+"'"
        if marker not in log:continue
        region=log.split(marker,1)[1].split('---- ',1)[0].split('note: run with',1)[0]
        lines=[s.strip() for s in region.splitlines()[1:] if s.strip()]
        excerpt='\n'.join(lines[:4])[:400]
        for var in ['OUT_DIR','RUST_TREE','CARGO_TARGET_DIR','TMPDIR','HOME']:
            if var in env:excerpt=excerpt.replace(env[var],'$'+var)
        failures[name]=excerpt
    return dict(sorted(failures.items()))


def failures(result):
    return sorted(t['target']+' '+name for t in result['targets'] for name in t['failures'])


def matches_stock(result, stock):
    # Include duplicate names (the zero-test doc targets) and refuse a
    # truncated run even when all expected failures have already appeared.
    def targets(run):
        return sorted((t['target'],t['passed'],t['failed'],t['ignored'],sorted(t['failures']))
                      for t in run['targets'])
    def complete(run):
        return (run['targets'] and run['exit']==(101 if run['failed'] else 0)
                and all(t['failed']==len(t['failures']) for t in run['targets'])
                and all(run[k]==sum(t[k] for t in run['targets']) for k in ('passed','failed','ignored')))
    for run,reference in ((result,stock),(result['web'],stock['web'])):
        if not complete(run) or not complete(reference) or targets(run)!=targets(reference):
            return False
    return (result['wait_units']==stock['wait_units']>0
            and not result['web']['exit'] and result['web']['passed']>0
            and all(any(t['target']==name and t['passed'] and not t['failed'] for t in result['targets'])
                    for name in ('tests/wait_conditions.rs','exact_session_host_engine')))


def check_comparator(stock):
    from copy import deepcopy
    assert matches_stock(stock,stock)
    refused=[]
    for fault in ('renamed_failure','missing_target','extra_failure','aborted','missing_unit','missing_web'):
        run=deepcopy(stock)
        t=next(t for t in run['targets'] if t['failures'])
        if fault=='renamed_failure': t['failures'][0]+='_other'
        if fault=='missing_target': run['targets'].pop()
        if fault=='extra_failure':
            t['failures'].append('unexpected')
            t['failed']+=1
            run['failed']+=1
        if fault=='aborted': run['exit']=-9
        if fault=='missing_unit': run['wait_units']-=1
        if fault=='missing_web': run['web']['targets'].clear()
        assert not matches_stock(run,stock),fault
        refused.append(fault)
    return refused
