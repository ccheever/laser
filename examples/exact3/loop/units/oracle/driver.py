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
        return
    queries,events,ranks,closures,checks,products,options,lookups,costs,commands,margins,scoped,reviews,routes,covered_paths,chain_count,members,ranges,points=map(int,output.split())
    assert min(queries,events,ranks,closures,checks,products,options,lookups,costs,commands,margins,scoped,reviews,routes,covered_paths,chain_count,members,ranges,points)>=1_000_000
    return dict(command=' '.join(cmd)+' && compare_units compare',iterations=queries,price_events=events,rankings=ranks,closures=closures,triggers=checks,resources=products,flags=options,lookups=lookups,wide=costs,commands=commands,margins=margins,scope=scoped,reviews=reviews,routes=routes,covered=covered_paths,chain=chain_count,membership=members,index=ranges,endpoints=points,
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


def adapter(run,tree,work,path,cargo,filters):
    dest = work/'adapter'
    prepare_adapter(tree,dest)
    fixture.link(dest,path)
    contract = 'units::lo_contract'
    cmd = cargo+filters+[contract,'--test-threads=1']
    env = dict(os.environ,CARGO_TARGET_DIR=str(work/'adapter-target'),CARGO_PROFILE_TEST_DEBUG='0')
    log = run(cmd,cwd=dest,env=env)
    names = re.findall(r'^test ((?:units|hourly)::\S+) \.\.\. ok$',log,re.M)
    assert all(any(name.startswith(f) for name in names) for f in filters)
    assert contract in names
    binary = dest/re.search(r'Running unittests src/lib.rs \((.+)\)',log)[1]
    denied = []
    for key in [*fixture.bypasses,'price_start','price_event','rank','closure','trigger_step','trigger_message','resources','resource_message','flags','flag_message','dirs','owner','reads_file','wide','wide_message','command_step','command_message','every','margin','game_step','violations','route','covered','chain','membership','ranges','endpoints']:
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
    return dict(membership_bypass=scope_case,scope_bypass=scope_case,policy_bypasses=blocked,command=' '.join(cmd),passed=len(names),cases=names,claimed=False,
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
