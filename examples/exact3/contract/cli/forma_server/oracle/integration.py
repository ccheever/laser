"""Separate the original suite's status from adapter regressions."""
import json,os,re,shutil
from pathlib import Path
import suite, recover
from adapter.install import install

def compare(report,work):
    rows=report['rungs']['3']
    for label in ['stock','adapted','stock_full','adapted_full']:
        data=json.loads((work/(label+'.json')).read_text())
        if label.endswith('_full'):
            data['assigned']={name:sum(1 for n,state in recover.case.findall(
                (work/(label+'.log')).read_text(errors='replace').split('Running tests/it/main.rs (',1)[1].split('     Running ',1)[0]
                +'\n'+(work/(label+'-recovery.log')).read_text(errors='replace'))
                if state=='ok' and n.startswith(name+'::')) for name in suite.modules}
        data['label']=label
        rows.append(data)
    stock,adapted,reference,changed=rows
    added=set(changed['failures'])-set(reference['failures'])
    removed=set(reference['failures'])-set(changed['failures'])
    report.update(additional_failures=sorted(added),reference_only=sorted(removed),
        integrated=all(d['exit']==0 and not d.get('aborted') for d in rows))
    for row in rows:
        print(row['label'],row['passed'],'passed',len(row['failures']),'failed',row.get('aborted',[]))
    assert stock['exit']==adapted['exit']==0
    assert stock['passed']==adapted['passed']==79
    assert all(sorted(stock['assigned'][m])==sorted(adapted['assigned'][m]) for m in suite.modules)
    assert changed['dependent_passed']==reference['dependent_passed']>0
    assert not added and set(changed['aborted'])<=set(reference['aborted']),report['additional_failures']
    assert changed['passed']>=reference['passed']

def verify(report,work):
    os.environ.pop('EXACT_ROOT',None)
    suite.prepare()
    suite.suite('stock',False)
    suite.suite('stock_full',True)
    recover.collect('stock_full')
    os.environ['FS_BUILD']=str(work)
    install(work,suite.tree,suite.cli)
    suite.suite('adapted',False)
    suite.suite('adapted_full',True)
    recover.collect('adapted_full')
    compare(report,work)
