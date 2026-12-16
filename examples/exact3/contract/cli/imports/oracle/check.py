import json
from pathlib import Path
import shutil
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'oracle'))
from group_runner import evidence, finish, laser, oracle, repo, run, rust, work

src = rust/'contract/cli/src/sources'
tests = rust/'contract/cli/tests/it'


def capture():
    body = (src/'members.rs').read_text()
    rule = body[body.index('let relative ='):body.index(' {',body.index('if !relative'))]
    assert rule.count('if !relative') == 1
    (work/'predicate.rs').write_text('fn allowed(written: &str) -> bool {\n'+
        rule.replace('if !relative','!(!relative')+')}\n')
    shutil.copyfile(tests/'members.rs', work/'members.rs')
    shutil.copyfile(oracle/'member.rs', work/'member.rs')
    run(2,'oracle_build',['rustc','--edition=2024','member.rs','-o','member'])
    raw = run(2,'oracle_members',['./member'])
    vectors = oracle/'members.tsv'
    assert raw == vectors.read_text()
    rows = [line.split('\t') for line in raw.splitlines()]
    evidence['rungs']['2'][-1]['comparisons'] = len(rows)
    return 'pub fn test_cli_import_member_paths() -> bool:\n' + ''.join(
        f'\tif cli_link_members(b{json.dumps(path)})!={ok}: return false\n'
        for ok,path in rows)+'\treturn true\n'


def replay():
    report = json.loads(run(2,'replay',[laser,'test','replay.lsrk','--json']))
    assert report['ok'] and report['passed'] and len(report['entries'])==1
    assert report['entries'][0]['status']=='complete'
    evidence['rungs']['2'][-1]['passed']=report['passed']


def core():
    evidence['rustc_version']=run(2,'rustc',['rustc','--version']).strip()
    cases = capture()
    from stage import stage
    source = stage(repo,work)
    run(1,'build',[laser,'build','imports.lsrk','--release','--lean',
                   '--emit-abi','abi','--static-lib','libimports.a'])
    run(1,"verify",[laser,"verify","imports.lsrk","--lean"])
    from table_check import build as build_table
    build_table()
    from recovery import observe, edits
    cases += observe()
    if "bench" in sys.argv:
        print(run(2,"bench",["./recovery","bench"]))
        from paired import paired
        paired()
        return
    from identity import compare as compare_ids
    compare_ids(1_000_000)
    cases += edits() + (repo/'recovery_test.lsrk').read_text() + (repo/'walk_test.lsrk').read_text()
    (work/"replay.lsrk").write_text(source+"\n"+cases)
    replay()
    (work/'fault.lsrk').write_text(source.replace('b"../"','b"xx/"')+'\n'+cases)
    fault=json.loads(run(2,'mutation',[laser,'test','fault.lsrk','--json'],exits=(1,)))
    assert fault['failed']>0
    from wasm import wasm
    wasm()
    from sweeps import retain
    for name in (repo/'order').read_text().split():
        retain(name)
    from walk import observe_walk
    from member_join import member_join
    from negative import controls, diagnostic_controls, graph_controls
    observe_walk()
    member_join()
    retain('member_join')
    from fix_walk import build,compare as compare_fix,tests as fix_tests
    build()
    compare_fix(1_000_000)
    fix_tests()
    retain('fix_walk')
    graph_controls()
    from table_check import check as table_check
    table_check(1_000_000)
    from meta_check import check as metadata_check
    metadata_check(1_000_000)
    from choice_check import check as choices_check
    choices_check(1_000_000)
    from formatter import check as format_check
    format_check()
    controls()
    diagnostic_controls()


def compare(stock, adapted, trace):
    from group_runner import failures
    from collections import Counter
    for item in [stock,adapted]:
        if item['missing'] or item['assigned_passed']!=sorted(trace['calls']):
            failures.append('missing assigned cases')
    required=json.loads((oracle/'entries.json').read_text())
    for case,entries in required.items():
        if not set(entries)<=set(trace['calls'][case]):
            failures.append('missing calls for '+case)
    covered={case for case,entries in trace['calls'].items() if entries}
    covered.add(evidence['formatter']['case'])
    if covered!=set(trace['calls']): failures.append('missing assigned K replay')
    evidence['assigned_replayed']=len(covered)
    for kind in ('contract','dependent'):
        before=Counter(stock[kind]['failures'])
        after=Counter(adapted[kind]['failures'])
        evidence[kind+'_delta']=dict(added=sorted((after-before).elements()),removed=sorted((before-after).elements()))
        if (after-before) or sum(before.values())+stock[kind]['passed']>sum(after.values())+adapted[kind]['passed']:
            failures.append('new failures or missing tests in '+kind)
    if set(adapted.get('aborts',[]))-set(stock.get('aborts',[])):
        failures.append('new abort')
    evidence['integrated_clean']=all(r['exit']==0 and not r.get('aborts') for r in [stock,adapted])
    # The fixture directory is a sibling of the target. Keep reports portable.
    base=str(work.parent.parent/'contract-import-fixtures')
    for step in evidence['rungs']['3']:
        for k,v in step.get('env',{}).items():
            step['env'][k]=v.replace(base,'$CARGO_TARGET_DIR/../contract-import-fixtures')


def main():
    from suite import suite
    from trace import trace
    core()
    stock=suite('stock')
    adapted=suite('adapter')
    from entry_controls import controls as entry_controls
    entry_controls()
    trace()
    compare(stock,adapted,evidence['rungs']['3'][-1])
    from entry_test import check as entry_test
    entry_test()


if __name__=='__main__':
    if sys.argv[1:]==['bench']:
        core()
    elif not sys.argv[1:]:
        finish(main)
    else:
        raise SystemExit('usage: check.sh [bench]')
