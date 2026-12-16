"""Count the last libtest summary in each target, excluding nested child runs."""
import json
import os
from pathlib import Path
import re

def targets(output):
    return re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',output)[1:]

def totals(output):
    counts=[]
    for part in targets(output):
        sums=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',part)
        if sums:counts.append(tuple(map(int,sums[-1])))
    return dict(zip(('passed','failed','ignored'),map(sum,zip(*counts)))) if counts else {}

def names(log):
    # Trace writes from a second test can split a progress line mid-name.
    # The terminal failure lists are emitted after all workers have joined.
    cases=set()
    for part in targets(log) or [log]:
        summaries=list(re.finditer(r'(?m)^test result: (\w+)\. \d+ passed; (\d+) failed;',part))
        if summaries and int(summaries[-1][2])==0:
            continue
        if summaries:
            part=part[:summaries[-1].start()]
        block=re.search(r'(?m)^failures:\n((?:    [^\n]+\n)+)\n\Z',part)
        if block:
            cases.update(name.strip() for name in block[1].splitlines())
        else:
            cases.update(re.findall(r'(?m)^test (.+) \.\.\. FAILED$',part))
    return sorted(cases)

def collect(work):
    summary={}
    for source in ['results','full','stock-full']:
        path=work/(source+'.json')
        if path.exists():summary.update(json.loads(path.read_text()))
    stock=work/'stock.json'
    if stock.exists():summary['stock-routes']=json.loads(stock.read_text())
    for name,entry in summary.items():
        log=(work/(name+'.log')).read_text()
        entry.update(totals(log))
        if entry['exit']:entry['failures']=names(log)
        if 'calls' in entry:
            trace=Path('oracle')/(name+'-calls.json')
            calls=entry.pop('calls')
            trace.write_text(json.dumps(calls,indent=2,sort_keys=True)+'\n')
            entry['trace']=str(trace)
            if name in ('focused','fixtures'):
                tests=set(re.findall(r'(?m)^test (\S+) \.\.\. ',log))
                assert len(tests)==entry['passed'] and entry['ignored']==0,(name,tests)
                entry['no_direct_call']=sorted(tests-set(calls))
            entry['observed']=len(calls)
            entry['invocations']=sum(sum(row.values()) for row in calls.values())
    return summary

def verify(summary):
    for name in ['focused','fixtures','dependent']:
        entry=summary[name]
        assert entry['observed']>0 and entry['passed']>0,name
    for name in ['focused','fixtures']:
        calls=json.loads(Path(summary[name]['trace']).read_text())
        if name=='focused':
            assert summary[name]['no_direct_call']==[
                'derive::tests::cache_leaves_distinguish_signed_zero_and_retain_nan',
                'leaf_updates::tests::only_passive_resource_items_elide_scopes_in_release']
            expected={
                'derives_reference::cache_template':'web_derive_emit',
                'derives_reference::modal_plan':'web_derives_validation',
                'derives_reference::passive_lists':'web_derives_leaves',
                'leaf_updates::tests::leaf_work_counts_every_iteration_and_refuses_missing_hooks':'web_leaf_updates_emit',
                'visit_writes::tests::seeded_visit_graph_follows_arguments_branches_and_continuations':'web_visit_writes',
                'derive::tests::field_paths_and_conservative_reads_keep_their_outcomes':'web_derives_definition',
            }
            for test,fn in expected.items():assert calls[test][fn]>0,(test,fn)
        else:
            assert summary[name]['no_direct_call']==[
                'runner_refuses_the_derive_before_releasing_a_command']
            for case in ['modal_and_root_numeric_derive_publish','initializer_helper_bytes_are_selected_only_with_activation_inputs','activation_initializers_publish_in_runner_order']:
                assert calls[case],case
    # Pair unmodified test targets before judging a failing suite. A
    # compiler failure, missing target or unmatched failure is always red.
    failed=[]
    for key,entry in summary.items():
        if key.startswith('stock-'):
            continue
        control='stock-routes' if key=='dependent' else 'stock-'+key
        if control not in summary:
            if entry['exit'] or entry['failed']:
                failed.append(key)
            continue
        stock=summary[control]
        def complete(run):
            return (all(k in run for k in ['passed','failed','ignored']) and
                    run['failed']==len(run.get('failures',[])) and
                    (run['exit']==101 if run['failed'] else run['exit']==0))
        if not complete(entry) or not complete(stock) or any(
            entry.get(k)!=stock.get(k) for k in ('passed','failed','ignored','failures')):
            failed.append(key)
    return failed

def compare_failures(summary):
    lead=Path('../oracle/failures/stock-exact-static-web.txt')
    web=[e for name,e in summary.items() if name.startswith('web')]
    totals={k:sum(e[k] for e in web) for k in ('passed','failed','ignored')}
    totals['targets']=sum(e['command'].count('--test ') for e in web)
    failed=set(case for e in web for case in e.get('failures',[]))
    info=dict(integration_tests=totals)
    controls=[e for name,e in summary.items() if name.startswith('stock-web')]
    if controls:
        stock_names={case for e in controls for case in e.get('failures',[])}
        info['stock_integration_tests']={k:sum(e[k] for e in controls) for k in ('passed','failed','ignored')}
        info['stock_integration_tests']['targets']=sum(e['command'].count('--test ') for e in controls)
        info.update(linked_only=sorted(failed-stock_names),stock_only=sorted(stock_names-failed))
    if lead.is_file():
        known=set(names(lead.read_text()))
        info.update(lead_log=str(lead), also_in_lead_stock=len(failed & known),
                    absent_from_lead_stock=sorted(failed-known))
    if 'stock-routes' in summary:
        info['same_routes_failures']=summary['dependent'].get('failures',[])==summary['stock-routes'].get('failures',[])
        def diagnostics(run):
            log=Path(summary[run]['failure']).read_text()
            matches=dict(re.findall(r"(?m)^thread '([^']+)' .*panicked at ([^\n]+\n[^\n]+)",log))
            return {case:matches.get(case) for case in summary[run]['failures']}
        if summary['stock-routes']['exit'] and summary['dependent']['exit']:
            stock=diagnostics('stock-routes')
            linked=diagnostics('dependent')
            info['same_routes_panic_sites_and_first_lines']=all(stock.values()) and stock==linked
    return info

if __name__=='__main__':
    work=Path(os.environ['TMPDIR'])
    evidence=Path('evidence.json')
    data=json.loads(evidence.read_text())
    import compare
    data['rung2']['stock_crate']=json.loads((work/'stock-vectors.json').read_text())
    data['publications']=compare.verify()
    data['rung3']=collect(work)
    data['comparison']=compare_failures(data['rung3'])
    print(data['comparison'])
    evidence.write_text(json.dumps(data,indent=2)+'\n')
    print('Nonzero runs',verify(data['rung3']))
