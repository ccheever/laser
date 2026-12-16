"""Separate stock-equivalent Cargo failures from regressions. Neither awards rung 3."""
import copy, re
from pathlib import Path
import json
import group_stage

def default_pair(lead):
    stock,adapted=lead['stock'],lead['adapted']
    names=sorted(stock['failures'])
    # A build failure with zero executed cases is never a matching test run.
    if not names or len(set(names))!=len(names):return False
    for outcome in (stock,adapted):
        if outcome['exit']!=101 or sorted(outcome['failures'])!=names:return False
        if outcome['session']['failed']!=len(names) or outcome['origin']['failed']:return False
        if not all(outcome[p]['passed'] for p in ('session','origin')):return False
        if outcome['suites']!=stock['suites']:return False
        if sorted(outcome['diagnostics'])!=sorted(stock['diagnostics']):return False
    return True

def failed_names(result):
    return sorted(re.findall(r'^test (\S+) \.\.\. FAILED$',result.get('diagnostics',''),re.M))

def joined(report):
    build=report.get('fleet',{})
    try: group_stage.check_archives(report['groups'],report['compiler'])
    except (KeyError,ValueError,TypeError): return False
    count=sum(len(g['archives']) for g in report['groups'].values())
    return (build.get('units')==count==report.get('link',{}).get('archives') and
            all(build.get(arch,{}).get('verification')=='lean4' and build[arch].get('bytes',0)>0
                for arch in ('native64','wasm32')))

def parity(report,lead):
    if not joined(report):return False
    if report['failed']!=['lead','native']:return False
    if not default_pair(lead) or lead['differential']!='passed':return False
    if not lead['bypass'] or set(lead['bypass'])!=set(lead['result_controls']):return False
    if not all(r['discard_refused'] for r in lead['result_controls'].values()):return False
    if report['link']['smoke']!='passed':return False
    if report['coverage']['recorded']!=47 or report['coverage']['unreported']:return False
    if any(row.get('exit')!=(1 if name=='lead' else 0)
           for name,row in report['groups'].items()):return False
    shot=report['groups']['snapshot']['observations']
    if not shot['adapter_calls'] or not all(shot['adapter_calls'].values()):return False
    if not set(shot['bypass'])==set(shot['replace'])==set(shot['fallback'])==set(shot['adapter_calls']):return False
    if any(v not in ('vectors','exit') for k in ('bypass','replace') for v in shot[k].values()):return False
    if set(shot['fallback'].values())!={'no observed dependence'}:return False
    if shot['stock_full']!=shot['adapted_full'] or not shot['mutations']['trials'] or not shot['faults']['refused']:return False
    if sorted(shot['stock_full']['failed'])!=sorted(lead['stock']['failures']):return False
    if not all(shot['controls'][k]==len(shot[k]) for k in ('adapter_calls','bypass','replace','fallback')):return False
    for name in ('canvas','text'):
        group=report['groups'][name]['observations']
        for test in (('extended',) if name=='canvas' else ('wire','portable','ascii','bucket_guards')):
            profile=group[test]
            if not profile['wasm'] or profile['wasm']!=profile.get('passed',profile.get('count')):return False
    native=report['native']
    stock=native['stock_full']
    if stock!=native['adapted_full'] or stock['exit']!=101 or not stock['errors']:return False
    if native['stock']!=native['adapted'] or native['stock']['exit'] or native['stock']['failed']:return False
    # Reaching the end proves the negative controls and clients ran.
    if not native.get('provider_clients') or not native.get('shared_storage'):return False
    if not all(native['skip-'+which]['exit'] for which in ('SHOT_VISIT','GESTURE_SYNC')):return False
    group=report['groups']['gestures']
    if group.get('nonrefused') or group['failures'] or group['exit']:return False
    client=group['lead_client']
    if client['native']!=3 or client['wasm32']!=3 or not client['allocation_controls']:return False
    suite=group['integration']
    if suite['stock-suite']['exit']!=101 or suite['stock_parity']['compiler_errors']!=stock['errors']:return False
    if suite['stock_parity']['failed_tests']!=sorted(lead['stock']['failures']):return False
    if suite['exit']!=101 or suite['image-consumer']['exit']:return False
    if any(suite[k]['failed'] or not suite[k]['passed'] for k in ('dependent','focused')):return False
    errors=sorted([list(e) for e in re.findall(r'^error\[(E\d+)\]: (.*)\n +--> ([^\n]+)',suite['diagnostics'],re.M)])
    if errors!=stock['errors'] or failed_names(suite):return False
    for side in ('inputs','stock-contract'):
        result=suite[side]
        if result['exit']!=101 or failed_names(result)!=sorted(lead['stock']['failures']):return False
        if result['combined']['failed']!=len(lead['stock']['failures']):return False
    return True

def controls(report,lead):
    # Counts alone must never mask a substituted failure or a missing call.
    altered=copy.deepcopy(lead)
    altered['adapted']['failures'][0]='unexpected_test'
    assert not parity(report,altered)
    altered=copy.deepcopy(lead)
    next(iter(altered['result_controls'].values()))['discard_refused']=False
    assert not parity(report,altered)
    altered=copy.deepcopy(report)
    altered['native']['adapted_full']['errors'][0][2]='different.rs:1:1'
    assert not parity(altered,lead)
    altered=copy.deepcopy(report)
    altered['groups']['gestures']['integration']['inputs']['diagnostics']+='\ntest unexpected ... FAILED'
    assert not parity(altered,lead)
    altered=copy.deepcopy(report)
    altered['groups']['snapshot']['observations']['fallback']['apple_snapshot_install']='changed'
    assert not parity(altered,lead)
    for arch in ('native64','wasm32'):
        altered=copy.deepcopy(report)
        del altered['fleet'][arch]
        assert not parity(altered,lead)
    return ['default test name','discarded result','image source location','additional gesture failure',
            'discarded snapshot publication','missing native build','missing wasm32 build']

def classify(report,root):
    if not report['failed'] and joined(report):
        report['comparison']='passed'
        return 0
    try:
        lead=json.loads((Path(root)/'evidence.json').read_text())
        if lead['compiler']==report['compiler'] and lead['rust_pin']==report['rust_pin'] and parity(report,lead):
            report['comparison_controls']=controls(report,lead)
            report['comparison']='matched stock failures'
            return 0
    except (KeyError,ValueError,TypeError,OSError):
        pass
    report['comparison']='failed'
    return 1
