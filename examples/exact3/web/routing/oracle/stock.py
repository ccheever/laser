"""Run original packages under the same host restrictions as the linked suite."""
from collections import Counter
from pathlib import Path
import json, os, platform, re, shutil, subprocess


def totals(text):
    counts=Counter()
    # A test may spawn another harness. Only the outer summary counts.
    for part in re.split(r'(?m)^ +(?:Running .*\.rs \(|Doc-tests )',text):
        matches=re.findall(r'(?m)^test result: [A-Zok]+\. (\d+) passed; (\d+) failed; (\d+) ignored',part)
        if matches:
            counts.update(dict(zip(('passed','failed','ignored'),map(int,matches[-1]))))
    return dict(counts)


def names(text):
    # Take each outer harness final list. Captured browser stderr includes
    # nested std_site test summaries.
    result=[]
    for part in re.split(r'(?m)^ +(?:Running .*\.rs \(|Doc-tests )',text):
        body,sep,summary=part.rpartition('\ntest result: ')
        if sep and summary.startswith('FAILED.'):
            failures=body.rpartition('\nfailures:\n')[2].strip().splitlines()
            result.extend(name.strip() for name in failures if name.strip())
    return sorted(result)


def paired(left,right):
    # Missing summaries, truncated packages and failures outside a test
    # harness are never baseline matches. Preserve repeated names.
    def valid(result):
        return (all(k in result for k in ('passed','failed','ignored','exit','failing_names'))
                and result['passed']+result['failed']>0
                and len(result['failing_names'])==result['failed']
                and result['exit']==(101 if result['failed'] else 0))
    if not valid(left) or not valid(right):return False
    a=Counter(left['failing_names'])
    b=Counter(right['failing_names'])
    right['only_linked']=sorted((b-a).elements())
    right['only_stock']=sorted((a-b).elements())
    return a==b and all(left[k]==right[k] for k in ('passed','failed','ignored'))


def check_pairing():
    shared=dict(passed=1,failed=2,ignored=1,exit=101,failing_names=['x','x'])
    clean=dict(passed=3,failed=0,ignored=1,exit=0,failing_names=[])
    assert paired(clean,dict(clean)) and paired(shared,dict(shared))
    for change in [dict(passed=0),dict(ignored=0),dict(exit=0),
                   dict(failing_names=['x','y']),dict(failing_names=['x']),
                   dict(passed=2,failed=1,failing_names=['x'])]:
        assert not paired(shared,dict(shared,**change)),change
    assert not paired(clean,dict(clean,exit=101))
    assert not paired(shared,dict(clean)) and not paired(clean,dict(shared))


def compare(w,stock,linked):
    check_pairing()
    mismatches=[]
    for label,control in stock.items():
        trial=linked[label]
        trial['failing_names']=names((w/(label+'.log')).read_text())
        trial['matches_stock']=paired(control,trial)
        if not trial['matches_stock']:mismatches.append(label)
    return mismatches


def run_stock(w,rust,clean,providers=False):
    tree=w/'linked'
    assert tree.resolve()!=rust.resolve() and (tree/'web/src/routing_linked.rs').is_file()
    files=['web/src/lib.rs','web/build.rs','web/src/route_requests.rs','web/src/routing_linked.rs']
    backup={f:(tree/f).read_bytes() for f in files}
    assert not (rust/files[-1]).exists()
    env=dict(os.environ,CARGO_TARGET_DIR=str(w/'linked-target'),CARGO_PROFILE_TEST_DEBUG='0',
             NODE_OPTIONS='--require="'+str(Path('oracle/tempdir.cjs').resolve())+'"',RUST_TEST_THREADS='2')
    base=['cargo','test','--offline','--locked','--no-fail-fast','-p']
    if platform.system()=='Darwin':
        base=['sandbox-exec','-p','(version 1)(allow default)(deny network*)']+base
    data={}
    try:
        for f in files[:-1]:shutil.copyfile(rust/f,tree/f)
        (tree/files[-1]).unlink()
        cases=[('siblings' if providers else 'requests',['exact-static-web','--test','route_requests',
                '--test','routed_items','--','--include-ignored'])]
        if not providers:
            cases.extend([('shell',['exact-static-web','--lib','--','--ignored','route_shell_builds_one_document_per_pattern']),
                          ('dependent',['exact-web-routes-check']),('web',['exact-static-web'])])
        for key,args in cases:
            if key in ('requests','siblings'):
                site=w/('stock-'+key+'-site')
                if site.exists():shutil.rmtree(site)
                env['EXACT_ROUTE_REQUESTS_OUT']=str(site)
            else:env.pop('EXACT_ROUTE_REQUESTS_OUT',None)
            log=w/('stock-'+key+'.log')
            cmd=base+args
            with log.open('w') as out:
                result=subprocess.run(cmd,cwd=tree,env=env,stdout=out,stderr=subprocess.STDOUT)
            text=log.read_text()
            data[key]=dict(totals(text),command=' '.join(cmd),exit=result.returncode,failing_names=names(text))
            print(key,{k:v for k,v in data[key].items() if k!='failing_names'},flush=True)
            if result.returncode:
                out=Path('oracle/failures')/('stock-'+key+'.txt')
                out.parent.mkdir(exist_ok=True)
                out.write_text(clean(re.sub(r'(?m)^test .*? \.\.\. (ok|ignored.*)\n','',text)))
            if key in ('requests','siblings'):
                from publication import inventory
                expected=json.loads(Path('oracle/publication.json').read_text())
                files=inventory(site)
                assert files==expected and files
                data[key]['published']=len(files)
            if 'passed' not in data[key]:raise RuntimeError('No stock results for '+key)
    finally:
        for f,body in backup.items():(tree/f).write_bytes(body)
    (w/('provider-stock-results.json' if providers else 'stock-results.json')).write_text(json.dumps(data,indent=2)+'\n')
    return data
