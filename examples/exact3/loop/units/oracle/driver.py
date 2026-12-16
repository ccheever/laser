"""Integration with the private, pinned Unit API in separate scratch trees."""
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import fixture
import budget
import rank
import graph
import registry
import triggers
import resources
import flags
import lookup
import wide
import command
import margin
import scope
import review
import route
import covered
import chain
import membership
import index
import endpoints
import settings
import projection
import limits
import definition
import selection
import declared
import decode
import timing
import workspaces
import warning_order
import copies
import report
import load as table_load
import owner as table_owner
import output as table_output


def driver(run,tree,work,path,mode):
    dest = work/'release'
    fixture.generator(tree,dest,path)
    rank.generator(dest)
    graph.add(dest,'adapter','compare')
    triggers.generator(dest)
    resources.add(dest,'adapter','compare')
    flags.generator(dest)
    lookup.add(dest,'adapter','compare')
    wide.generator(dest)
    command.generator(tree,dest)
    margin.generator(tree,dest)
    scope.generator(tree,dest)
    review.generator(tree,dest)
    route.generator(tree,dest)
    covered.generator(tree,dest)
    chain.generator(tree,dest)
    membership.generator(tree,dest)
    index.generator(dest)
    endpoints.generator(dest)
    settings.generator(dest)
    projection.generator(dest)
    limits.generator(dest)
    definition.generator(tree,dest)
    selection.generator(tree,dest)
    declared.generator(dest)
    decode.generator(dest)
    timing.generator(dest)
    workspaces.generator(tree,dest)
    warning_order.generator(dest)
    copies.generator(dest)
    report.generator(dest)
    cmd = ['cargo','build','--release','--offline','--locked','-p','exact-loop',
           '--example','compare_units','--message-format=json']
    env = dict(os.environ,CARGO_TARGET_DIR=str(work/'release-target'))
    messages = run(cmd,cwd=dest,env=env)
    binary, = [e['executable'] for e in
               (json.loads(s) for s in messages.splitlines() if s.startswith('{'))
               if e.get('target',{}).get('name')=='compare_units' and e.get('executable')]
    output = run([binary,mode])
    if mode=='bench':
        Path('oracle/bench.csv').write_text(output)
        print(output,end='')
        prices=run([binary,'pricebench'])
        Path('oracle/budget_bench.csv').write_text(prices)
        print(prices,end='')
        reports=run([binary,'reportbench'])
        Path('oracle/report_bench.csv').write_text(reports)
        print(reports,end='')
        return
    queries,events,ranks,closures,checks,products,options,lookups,costs,commands,margins,scoped,reviews,routes,covered_paths,chain_count,members,ranges,points,obs_settings,obs_projection,obs_limits,obs_definition,obs_selection,obs_declared,obs_timing,obs_workspaces,obs_warning_order,copied,obs_decode,decode_deferred,obs_report=map(int,output.split())
    assert min(queries,events,ranks,closures,checks,products,options,lookups,costs,commands,margins,scoped,reviews,routes,covered_paths,chain_count,members,ranges,points,obs_settings,obs_projection,obs_limits,obs_definition,obs_selection,obs_declared,obs_timing,obs_workspaces,obs_warning_order,copied,obs_decode,obs_report)>=1_000_000
    return dict(command=' '.join(cmd)+' && compare_units compare',iterations=queries,price_events=events,rankings=ranks,closures=closures,triggers=checks,resources=products,flags=options,lookups=lookups,wide=costs,commands=commands,margins=margins,scope=scoped,reviews=reviews,routes=routes,covered=covered_paths,chain=chain_count,membership=members,index=ranges,endpoints=points,settings=obs_settings,projection=obs_projection,limits=obs_limits,definition=obs_definition,selection=obs_selection,declared=obs_declared,timing=obs_timing,workspaces=obs_workspaces,warning_order=obs_warning_order,copies=copied,decode=obs_decode,decode_reader_refusals=decode_deferred,report=obs_report,
                entries=['gate','hourly_host','price','hard_over','file_unit','control',
                         'game_path','literal','read_only_prepare'])


def prepare_adapter(tree,dest):
    fixture.overlay(tree,dest,True)
    budget.adapter(dest)
    rank.adapter(dest)
    graph.adapter(dest)
    triggers.adapter(dest)
    resources.adapter(dest)
    flags.adapter(dest)
    lookup.adapter(dest)
    wide.adapter(dest)
    command.adapter(dest)
    margin.adapter(dest)
    scope.adapter(dest)
    review.adapter(dest)
    route.adapter(dest)
    covered.adapter(dest)
    chain.adapter(dest)
    membership.adapter(dest)
    index.adapter(dest)
    endpoints.adapter(dest)
    settings.adapter(dest)
    projection.adapter(dest)
    limits.adapter(dest)
    definition.adapter(dest)
    selection.adapter(dest)
    declared.adapter(dest)
    decode.adapter(dest)
    timing.adapter(dest)
    workspaces.adapter(dest)
    warning_order.adapter(dest)
    copies.adapter(dest)
    report.adapter(dest)
    table_load.adapter(dest)
    table_owner.adapter(dest)
    table_output.adapter(dest)


def adapter(run,tree,work,path,cargo,filters):
    dest = work/'adapter'
    prepare_adapter(tree,dest)
    for file in ('reader_tests.rs','census_tests.rs','trigger_paths_tests.rs'):
        source=Path('loop/src/units')/file
        assert (dest/source).read_bytes()==(tree/source).read_bytes(),file
    assert (dest/'loop/src/tests.rs').read_bytes()==(tree/'loop/src/tests.rs').read_bytes()
    for file in ('tests/budgets.rs','hourly/pool_tests.rs','hourly/platform_tests.rs'):
        source=Path('loop/src')/file
        assert (dest/source).read_bytes()==(tree/source).read_bytes()
    fixture.link(dest,path)
    contract = 'units::lo_contract'
    cmd = cargo+filters+[contract,'--test-threads=1']
    env = dict(os.environ,CARGO_TARGET_DIR=str(work/'adapter-target'),CARGO_PROFILE_TEST_DEBUG='0')
    log = run(cmd,cwd=dest,env=env)
    names = re.findall(r'^test ((?:units|hourly|tests)::\S+) \.\.\. ok$',log,re.M)
    assert all(any(name.startswith(f) for name in names) for f in filters)
    assert contract in names
    binary = dest/re.search(r'Running unittests src/lib.rs \((.+)\)',log)[1]
    denied = []
    for key in [*fixture.bypasses,'price_start','price_event','rank','closure','trigger_step','trigger_message','resources','resource_message','flags','flag_message','dirs','owner','reads_file','wide','wide_message','command_step','command_message','every','margin','game_step','violations','route','covered','chain','membership','ranges','endpoints','settings','projection','limits','definition','select','declared','decode','timing_inputs','workspace_step','warning_order','copies','report','load','requirements']:
        output = run([binary,'--exact',contract],cwd=dest,
                     env=dict(os.environ,LOOP_UNIT_BYPASS=key),reject=True)
        assert f'test {contract} ... FAILED' in output
        denied.append(key)
    trigger_case, = [name for name in names if '::blocking_trigger_paths::' in name]
    trigger_refusals = trigger_bypasses(run,binary,dest,trigger_case)
    policy, = [name for name in names if name.endswith('::blocking_policy_refuses_each_invariant')]
    blocked=[]
    for key in ('command_step','command_message','violations','route','covered','chain'):
        output=run([binary,'--exact',policy],cwd=dest,env=dict(os.environ,LOOP_UNIT_BYPASS=key),reject=True)
        assert f'test {policy} ... FAILED' in output
        blocked.append(key)
    scope_case, = [name for name in names if '::game_scope_failures_reach_' in name]
    output=run([binary,'--exact',scope_case],cwd=dest,env=dict(os.environ,LOOP_UNIT_BYPASS='game_step'),reject=True)
    assert f'test {scope_case} ... FAILED' in output
    output=run([binary,'--exact',scope_case],cwd=dest,env=dict(os.environ,LOOP_UNIT_BYPASS='membership'),reject=True)
    assert f'test {scope_case} ... FAILED' in output
    output=run([binary,'--exact',scope_case],cwd=dest,env=dict(os.environ,LOOP_UNIT_BYPASS='workspace_step'),reject=True)
    assert f'test {scope_case} ... FAILED' in output
    extra=[]
    for key,label in [('timing_inputs','timing_reader_must_name_each_file_exactly'),('hourly_host','census_accounts_for_every_baseline_blocker'),('gate','blocking_rows_retain_their_inputs_from_the_pooled_selection'),('load','timing_reader_must_name_each_file_exactly'),('load','blocking_rows_retain_their_inputs_from_the_pooled_selection'),('owner','blocking_rows_retain_their_inputs_from_the_pooled_selection'),('dirs','blocking_rows_retain_their_inputs_from_the_pooled_selection'),('requirements','requirements_resolve_the_configured_executable_in_the_working_tree')]:
        case,=[x for x in names if x.endswith('::'+label)]
        output=run([binary,'--exact',case],cwd=dest,env=dict(os.environ,LOOP_UNIT_BYPASS=key),reject=True)
        assert f'test {case} ... FAILED' in output
        extra.append([key,case])
    choice='tests::an_hourly_path_selects_only_its_declaring_row'
    assert choice in names
    for key in ('declared','select','decode'):
        output=run([binary,'--exact',choice],cwd=dest,env=dict(os.environ,LOOP_UNIT_BYPASS=key),reject=True)
        assert f'test {choice} ... FAILED' in output
    failures=[]
    for key,case in [('definition', 'tests::budgets::measurements_bound_selections_and_explicit_rows_refuse_missing_readings'), ('limits', 'hourly::pool_tests::pooled_limits_refuse_zero_and_default_to_their_settings')]:
        output=run([binary,'--exact',case],cwd=dest,env=dict(os.environ,LOOP_UNIT_BYPASS=key),reject=True)
        assert f'test {case} ... FAILED' in output
        failures.append([key,case])
    policy=[]
    for case in ['hourly::pool_tests::the_early_target_pool_name_is_reserved', 'hourly::platform_tests::a_hostless_row_runs_on_macos_and_linux_refuses_apple_rows_and_unbudgeted_timing', 'hourly::platform_tests::a_linux_row_needs_its_own_processor_budget']:
        output=run([binary,'--exact',case],cwd=dest,env=dict(os.environ,LOOP_UNIT_BYPASS='settings'),reject=True)
        assert f'test {case} ... FAILED' in output
        policy.append(case)
    return dict(settings_bypasses=policy,validation_bypasses=failures,selection_bypasses=['declared','select','decode'],selection_test=choice,reader_bypasses=extra,workspace_bypass=scope_case,membership_bypass=scope_case,scope_bypass=scope_case,policy_bypasses=blocked,command=' '.join(cmd),passed=len(names),cases=names,claimed=False,
                registry=registry.compare(run,tree,dest,env),
                bypass_command='LOOP_UNIT_BYPASS=$ENTRY exact_loop_tests --exact '+contract,
                bypasses_rejected=denied,trigger_probe=trigger_refusals)


def trigger_bypasses(run,binary,dest,case):
    denied=[]
    for key in ['trigger_step','trigger_message']:
        output=run([binary,'--exact',case],cwd=dest,
                   env=dict(os.environ,LOOP_UNIT_BYPASS=key),reject=True)
        assert f'test {case} ... FAILED' in output
        denied.append(key)
    return dict(command='LOOP_UNIT_BYPASS=$ENTRY exact_loop_tests --exact '+case,
                refused=denied)


def stock(tree,work):
    # A separate diagnostic. Preserve a red stock suite as a failure.
    dest = work/'stock-tree'
    fixture.copy(tree,dest)
    env = dict(os.environ,CARGO_TARGET_DIR=str(work/'stock-target'),CARGO_PROFILE_TEST_DEBUG='0')
    prefix = ['cargo','test','--offline','--locked','-p','exact-loop']
    failed = []
    for selection in [['--lib','--','units::table_checks::'],
                      ['--test','module_registry_selection','--']]:
        cmd = prefix+selection+['--test-threads=1']
        status = subprocess.run(cmd,cwd=dest,env=env)
        if status.returncode:
            failed.append(selection)
    if failed:
        raise RuntimeError(f'Stock suites failed: {failed}')
