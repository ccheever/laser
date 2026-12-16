"""Compare libtest failures by name and reject missing runs independently."""
from collections import Counter
from pathlib import Path
from batches import panic_cases

REACH={'margin_parse','margin_start_only','margin_uniform','margin_nonzero','reach_admit'}
WEB={'reach_admit','margin_parse'}|set('pitch scope page_source classify window height height_scan sheet runs cards program reach walk links view_events publish_window parse validate neutral bodies compact media'.split())
DRAG={'target','choice','height_style','height_script'}

def misses(calls,required):
    return sorted(required-{k for k,v in calls.items() if v>0})

def check_dispatch(stage):
    stage['missing_dispatch']=(misses(stage['web']['observed'],WEB)
        +misses(stage['admission']['observed'],REACH|{'reach_enabled','margin_default','navigation_shell'})
        +misses(stage['drag']['observed'],DRAG))

def compare(suite,names):
    actual=suite['failed_tests']
    expected=Counter(names)
    observed=Counter(actual)
    missing=sorted((expected-observed).elements())
    unexpected=sorted((observed-expected).elements())
    suite['stock_delta']=dict(missing=missing,unexpected=unexpected)
    return (bool(suite.get('summaries')) and suite.get('failed')==len(actual)
            and suite['exit']==(101 if actual else 0) and not missing and not unexpected)

def assess(stage,stock):
    # Lead controls rerun the stock failures in each package. Supplement them
    # with the current checkout's browser, pixel and keyed fixture controls.
    def baseline(package):
        path=Path('../oracle/failures/stock-'+package+'.txt')
        names=set(panic_cases(path.read_text()))
        assert names,path
        return names
    expected={
        'web':set(),'admission':set(),'published':set(),
        'keyed':set(stock['keyed-stack']['failed_tests']),
        'painted':set(stock['pixels']['failed_tests']),
        'dependent':baseline('exact-web-routes-check'),
        'crate':baseline('exact-static-web')|set(stock['list-browser']['failed_tests'])
    }
    failures=[]
    for name,names in expected.items():
        suite=stage[name]
        if not compare(suite,names): failures.append(name)
    for name in ('drag','published'):
        if stage[name].get('differences') or not stage[name].get('matching_files'):
            failures.append(name+' products')
    for name in ('web','admission','published'):
        if not stage[name].get('passed'): failures.append(name+' empty')
    if stage['drag']['exit']: failures.append('drag')
    if any(not b['complete'] for b in stage['crate']['batches']): failures.append('incomplete batch')
    if stage['missing_dispatch']: failures.append('dispatch')
    stage.update(status='partial',regressions=failures,exit=int(bool(failures)))
    return not failures

def controls():
    # Same count with a different name is a regression. A build error
    # without a runnable target must never count as baseline parity.
    case=dict(exit=101,summaries=1,failed=1,failed_tests=['a'])
    assert compare(case,['a']) and not compare(case,['b'])
    assert not compare(dict(case,summaries=0),['a'])
    assert not compare(dict(case,exit=1),['a'])
    assert not compare(dict(case,exit=0,failed=0,failed_tests=[]),['a'])
    for required in (WEB,REACH,DRAG):
        for entry in required:
            assert misses(dict.fromkeys(required-{entry},1),required)==[entry]
