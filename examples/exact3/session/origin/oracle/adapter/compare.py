from pathlib import Path
from .runs import environment, prepare, suite
from .install import install, dependency
from .probe import vectors
from generate import generate
import hashlib, json, os, re, shutil

def snapshot(log):
    Path('evidence.json').write_text(json.dumps(log,indent=2)+'\n')

def compare(tree,work,stock,adapted):
    report={}
    for name in ('session','dependent'):
        a,b=stock[name],adapted[name]
        left,right=set(a.get('cases_failed',[])),set(b.get('cases_failed',[]))
        report[name]=dict(only_stock=sorted(left-right),only_k=sorted(right-left))
    report['integrated']=all(not arm[key].get('exit') and not arm[key].get('count_error') and
        (key=='cli' or arm[key].get('passed',0)>0) for arm in [stock,adapted] for key in ['cli','session','hourly','dependent'])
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

def reference(tree,work,log,resume=False):
    if not resume:
        prepare(tree,work)
        log['stock']=suite(tree,work,'stock')
    else:
        log['stock']=json.loads((work/'stock.json').read_text())
        environment(work)
    snapshot(log)
    data=vectors(work,'stock')
    path=Path('oracle/vectors.tsv')
    if not path.exists() and resume: path.write_text(data)
    assert path.read_text()==data,'Rust reference drift'
    log['rung2']['private_vectors']=len(data.splitlines())
    log['rung2']['private_command']='cargo test --offline --locked -p exact-session --lib -- --exact origin::ses_origin_oracle::vectors'
    snapshot(log)

def linked(tree,work,log):
    install(tree,work)
    data=vectors(work,'linked')
    assert data==Path('oracle/vectors.tsv').read_text()
    log['rung2']['linked_vectors']=len(data.splitlines())
    snapshot(log)
    log['rung3']=suite(tree,work,'linked')
    from .audit import trace
    log['trace']=trace(work)
    report=compare(tree,work,log['stock'],log['rung3'])
    log['comparison']=report
    snapshot(log)
    return report['integrated']
