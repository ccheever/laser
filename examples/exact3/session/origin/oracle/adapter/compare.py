from pathlib import Path
from .runs import prepare, suite
from .install import install
from .probe import vectors, observer, OBSERVER_CALLS
import hashlib, json, re

def snapshot(log):
    Path('evidence.json').write_text(json.dumps(log,indent=2).replace(str(Path.home()),'$HOME')+'\n')

def compare(tree,work,stock,adapted):
    from collections import Counter
    report={}
    same=True
    for name in ('session','host','dependent'):
        a,b=stock[name],adapted[name]
        left,right=Counter(a.get('cases_failed',[])),Counter(b.get('cases_failed',[]))
        counts=all(a.get(k)==b.get(k) for k in ('passed','failed','ignored','nested'))
        sane=all(s.get('passed',0)>0 and not s.get('count_error') and
                 bool(s['exit'])==bool(s.get('failed')) and
                 s.get('failed')==len(s.get('cases_failed',[])) for s in (a,b))
        report[name]=dict(only_stock=sorted((left-right).elements()),only_k=sorted((right-left).elements()),
                          counts_match=counts,complete_logs=sane)
        same &= sane and counts and left==right
    for arm in (stock,adapted):
        same &= arm['cli']['exit']==0 and arm['hourly']['exit']==0 and arm['hourly'].get('passed',0)>0
    report['clean_suites']=all(not arm[k]['exit'] for arm in [stock,adapted] for k in ['cli','session','hourly','host','dependent'])
    report['integrated']=same
    report['files']={}
    for p in [tree/'session/src/origin_tests.rs',*sorted((tree/'session/src/origin_tests').rglob('*.rs'))]:
        rel=p.relative_to(tree)
        assert p.read_bytes()==(work/'tree'/rel).read_bytes()
        module='::'.join(p.relative_to(tree/'session/src').with_suffix('').parts)
        expected=[module+'::'+case for case in re.findall(r'^#\[test\]\s*(?:#\[ignore[^\n]*\]\s*)?fn (\w+)\(',p.read_text(),re.M)]
        checks={}
        for tag,arm in [('stock',stock),('k',adapted)]:
            actual=arm['session']['origin']+arm['hourly']['origin']
            checks[tag]=sorted(set(expected).intersection(actual))
        report['files'][str(rel)]=dict(sha256=hashlib.sha256(p.read_bytes()).hexdigest(),cases=expected,passed=checks)
    return report

def reference(tree,work,log):
    prepare(tree,work)
    log['stock']=suite(tree,work,'stock')
    log['stock']['observer']=observer(work,'stock')
    snapshot(log)
    data=vectors(work,'stock')
    log['rung2']['stock_sentences']=len((work/'stock_ways.tsv').read_text().splitlines())
    path=Path('oracle/vectors.tsv')
    assert path.read_text()==data,'Rust reference drift'
    log['rung2']['private_vectors']=len(data.splitlines())
    log['rung2']['private_command']='cargo test --offline --locked -p exact-session --lib -- --exact origin::ses_origin_oracle::vectors'
    snapshot(log)

def linked(tree,work,log):
    install(tree,work)
    data=vectors(work,'linked')
    log['rung2']['linked_sentences']=len((work/'linked_ways.tsv').read_text().splitlines())
    assert data==Path('oracle/vectors.tsv').read_text()
    log['rung2']['linked_vectors']=len(data.splitlines())
    snapshot(log)
    log['rung3']=suite(tree,work,'linked')
    log['rung3']['observer']=observer(work,'linked')
    from .audit import trace
    log['trace']=trace(work)
    return finish(tree,work,log)

def finish(tree,work,log):
    from .children import children, path_probe
    log['children']=children(work)
    log['path_probe']=path_probe(work)
    from .substitution import substitutions
    log['substitution']=substitutions(tree,work,log['rung2']['omissions']['entries'])
    return assess(tree,work,log)

def assess(tree,work,log):
    report=compare(tree,work,log['stock'],log['rung3'])
    observed=log['rung3']['observer']
    report['observer']=bool(observed.get('observations')) and observed['observations']==log['stock']['observer'].get('observations')
    report['bypass']=set(observed.get('bypass',{}))==set(OBSERVER_CALLS) and all(r['refused'] for r in observed['bypass'].values())
    report['integrated'] &= report['observer'] and report['bypass'] and all(not r['exit'] for r in log['trace'].values())
    report['integrated'] &= all(r['matched'] for r in log['children'].values())
    report['integrated'] &= all(log['path_probe'][mode]['matched'] for mode in ['control','bypass'])
    from .coverage import index
    index(tree,log,report)
    report['integrated'] &= log['substitution']['fallback_refused'] and log['substitution']['entries']==log['rung2']['omissions']['entries']
    report['matched_controls']=report['integrated']
    report['integrated'] &= report['clean_suites']
    log['comparison']=report
    snapshot(log)
    print('Controls match',report['matched_controls'],'clean suites',report['clean_suites'],flush=True)
    return report['matched_controls']
