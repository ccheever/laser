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
    direct=[
        'forma_cli::a_shadcn_import_with_every_offer_accepted_compiles',
        'forma_cli::a_design_role_a_shadcn_import_makes_vary_is_named_and_refused',
        'forma_cli::an_astryx_import_with_every_offer_accepted_compiles',
        'forma_serve_base::a_lengths_when_under_scheme_dark_is_refused',
        'forma_serve_slots::the_slot_check_is_cheap',
        'forma_serve_slots::the_slot_check_alone_is_under_ten_milliseconds_on_a_clone_sized_design']
    entered={m:[n for n in names if n not in direct] for m,names in adapted['assigned'].items()}
    assert sum(map(len,entered.values()))==73
    report['assigned_replay']=dict(method='source inspection of each selected case and its subprocess helpers',
        direct_library_calls=direct,through_binary={m:len(v) for m,v in entered.items()})
    auxiliary=set()
    for key in ('library_replay','slot_replay'):
        if key in report:
            for name in report[key]['names']:
                if name=='selected_refusals': continue
                [path]=[case for case in direct if case.split('::',1)[1]==name]
                assert path not in auxiliary and path in adapted['assigned'][path.split('::',1)[0]]
                auxiliary.add(path)
    replay=report['assigned_replay']
    replay['separate_native_tests']=sorted(auxiliary)
    replay['unreplayed']=sorted(set(direct)-auxiliary)
    replay['total_by_module']={m:len(entered[m])+len(auxiliary.intersection(v)) for m,v in adapted['assigned'].items()}
    assert sum(replay['total_by_module'].values())+len(replay['unreplayed'])==stock['passed']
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
