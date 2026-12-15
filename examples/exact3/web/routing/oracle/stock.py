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


def compare(w,stock,linked):
    for label in ['web','dependent']:
        left=set(stock[label]['failing_names'])
        right=set(names((w/(label+'.log')).read_text()))
        linked[label]['only_linked']=sorted(right-left)
        linked[label]['only_stock']=sorted(left-right)


def run_stock(w,rust,clean):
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
        for key,package in [('dependent','exact-web-routes-check'),('web','exact-static-web')]:
            log=w/('stock-'+key+'.log')
            cmd=base+[package]
            with log.open('w') as out:
                result=subprocess.run(cmd,cwd=tree,env=env,stdout=out,stderr=subprocess.STDOUT)
            text=log.read_text()
            data[key]=dict(totals(text),command=' '.join(cmd),exit=result.returncode,failing_names=names(text))
            print(key,{k:v for k,v in data[key].items() if k!='failing_names'},flush=True)
            if result.returncode:
                out=Path('oracle/failures')/('stock-'+key+'.txt')
                out.parent.mkdir(exist_ok=True)
                out.write_text(clean(re.sub(r'(?m)^test .*? \.\.\. (ok|ignored.*)\n','',text)))
            if 'passed' not in data[key]:raise RuntimeError('No stock results for '+package)
    finally:
        for f,body in backup.items():(tree/f).write_bytes(body)
    (w/'stock-results.json').write_text(json.dumps(data,indent=2)+'\n')
    return data
