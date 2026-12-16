"""Install only the three assigned body overlays. Cargo sees the original tests."""
import os,re
from pathlib import Path as P
from harvest import cargo,native,pkg,reset,write
from adapter.install import install
engine='exact-core-engine'

def tests(rust):
    for file in ['src/routing_tests.rs','src/routing_tests/heading.rs','tests/declarative_scene_1209.rs']:
        path=pkg/file
        src=(rust/path).read_text()
        names=re.findall(r'(?m)^#\[test\]\n(?:#\[should_panic[^\n]*\]\n)?fn (\w+)\(',src)
        assert names and len(names)==src.count('#[test]')
        yield file,names

def assigned(rust,tree,stage):
    logs=[]
    for name,flags in [('portable',''),('native',native)]:
        for label,args in [('scene',['--test','declarative_scene_1209']),('unit',['--lib','routing_tests::'])]:
            logs.append(cargo(tree,'adapted_'+name+'_'+label,[engine,*args],stage,flags,True))
    cargo(tree,'dialog_order',[engine,'--lib','dialog_commands_follow_action_order'],stage,native,True)
    cargo(tree,'development',[engine,'--features','development','--lib','a_hundred_refused'],stage,'',True)
    cases={}
    for file,names in tests(rust):
        assert (tree/pkg/file).read_bytes()==(rust/pkg/file).read_bytes()
        passed=[n for n in names if any(re.search(r'(?m)^test (?:[\w:]+::)?'+n+r'(?: - should panic)? \.\.\. ok$',log) for log in logs)]
        cases[file]=dict(passed=len(passed),missing=sorted(set(names)-set(passed)))
    stage['assigned']=cases
    return cases

def bypass(tree,stage):
    # Compile a separate negative control. Do not retain instrumentation
    # in either the ordinary integration build or the committed K source.
    file=tree/pkg/'routes-k/lib.rs'
    original=file.read_text()
    probes=[
        ('ce_routes_publication','false','a_hundred_refused_repeats_are_a_hundred_turns_each_with_its_diagnostic',''),
        ('ce_routes_index','false','a_hundred_refused_repeats_are_a_hundred_turns_each_with_its_diagnostic',''),
        ('ce_routes_apply','1','a_hundred_refused_repeats_are_a_hundred_turns_each_with_its_diagnostic',''),
        ('ce_routes_covered','0','a_scrolls_answer_is_the_whole_rule_over_the_live_scene',''),
        ('ce_routes_mounts','0','a_scrolls_answer_is_the_whole_rule_over_the_live_scene',''),
        ('ce_routes_cover','0','a_scrolls_answer_is_the_whole_rule_over_the_live_scene',''),
        ('ce_routes_judge','0','a_scroll_is_judged_by_the_route_and_not_by_the_presented_scene',''),
        ('ce_routes_scan','2','a_clean_scroll_reads_the_same_entries_whatever_was_visited',''),
        ('ce_routes_receive','1','dialog_commands_follow_action_order',native),
        ('ce_routes_slot','0','dialog_commands_follow_action_order',native),
        ('ce_routes_dispatch','false','dialog_commands_follow_action_order',native),
        ('ce_routes_guard','0','navigation_back_guard_runs_without_modal_dialogs',native)]
    code=original
    for name,value,_,_ in probes:
        start=code.index('{',code.index('pub fn '+name+'('))+1
        code=code[:start]+'\nif std::env::var("CE_ROUTES_SKIP").as_deref()==Ok("'+name+'"){return Ok('+value+');}\n'+code[start:]
    controls=stage['negative_controls']={}
    try:
        write(file,code)
        for name,value,case,flags in probes:
            args=['--lib'] if name!='ce_routes_guard' else ['--test','declarative_scene_1209']
            os.environ['CE_ROUTES_SKIP']=name
            result=cargo(tree,'skip_'+name,[engine,*args,case],controls,flags,True)
            row=controls['skip_'+name]
            assert row['failed']==1 and row['exit'] and case in result and 'test result: FAILED' in result
            row['expected_failure']=case
            row.pop('failure',None)
    finally:
        os.environ.pop('CE_ROUTES_SKIP',None)
        write(file,original)

def full(rust,tree,stage):
    cargo(tree,'worker',['exact-engine-worker'],stage,allow=True)
    cargo(tree,'engine',[engine],stage,allow=True)
    if stage['engine']['exit']:
        args=[engine,'--lib']
        for target in sorted((rust/pkg/'tests').glob('*.rs')):
            if target.stem!='contract': args+=['--test',target.stem]
        cargo(tree,'remaining',args,stage,allow=True)

def integration(rust,tree,abi,stage):
    reset(rust,tree)
    cargo(tree,'stock_contract',[engine,'--test','contract'],stage,allow=True)
    install(rust,tree,abi,['covered','routing','dialogs'])
    import entries
    entries.controls(rust,tree,stage)
    cases=assigned(rust,tree,stage)
    full(rust,tree,stage)
    bypass(tree,stage)
    failures=[]
    for key,row in stage.items():
        if isinstance(row,dict) and 'exit' in row and (row['exit'] or (not row['passed'] and key!='stock_contract')):
            failures.append(key)
    stage['passed']=not failures
    if failures:
        assert set(failures)=={'engine','stock_contract'},failures
        def errors(label):
            output=(P(os.environ['TMPDIR'])/(label+'.log')).read_text()
            return sorted(re.findall(r'(?m)^error\[E\d+\].*\n +--> .*$',output))
        assert errors('engine')==errors('stock_contract') and len(errors('engine'))==1
        for key in failures:
            failure=stage[key]['failure']
            assert 'error[E0063]: missing field `clipboard` in initializer of `Links`' in failure and 'core-link/tests/fixtures/body.expr:1:1' in failure
    assert all(not c['missing'] for c in cases.values()),cases
