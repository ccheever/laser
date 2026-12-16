"""Rebuild the unit projections, harvest the pin and compare each input."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import tempfile

import fixture
import driver
import faults
import rank
import graph
import shutil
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
import limits as pool_limits
import definition
import selection
import declared
import decode
import timing
import workspaces
import warning_order
import copies
import report
import budget
import replay

root = Path.cwd()
tree = Path(os.environ['RUST_TREE']).resolve()
laser = os.environ['LASER']
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'loop/unit-check'
paths = [Path(s) for s in Path('order').read_text().splitlines()]
vectors = Path('oracle/vectors.jsonl')
obs_decode = work/'decode.jsonl'
obs_report = work/'report.jsonl'
lines = [line for p in paths for line in p.read_text().splitlines(keepends=True)]
imports = {}
for line in lines:
    if line.startswith('from "'):
        prefix,names=line.split(' import ')
        group=imports.setdefault(prefix,[])
        for name in names.split(','):
            if name.strip() not in group:
                group.append(name.strip())
# The vendored TOML modules certify no_alloc across text and number, which
# a separate module cannot. Stage one joined base module for all of them.
BASE = [Path('../vendor/base', n) for n in ('fields.lsrk','number.lsrk','text.lsrk')] + \
       [Path('../vendor/toml', n+'.lsrk') for n in ('reader','position','diagnostic','render','projection','map')]
joined_names = []
for prefix in list(imports):
    module = prefix[len('from "'):-1]
    if module in {b.name for b in BASE}:
        joined_names += [n for n in imports.pop(prefix) if n not in joined_names]
if joined_names:
    imports['from "base.lsrk"'] = joined_names
source=''.join(prefix+' import '+', '.join(names)+'\n' for prefix,names in imports.items())
source+=''.join(line for line in lines if not line.startswith('from "'))
base_source=''.join(line for b in BASE for line in b.read_text().splitlines(keepends=True)
                    if not line.startswith('from "'))
shared = Path('../vendor/base/text.lsrk')
filters = ['units::table_checks::'+case for case in (
    'game_scope_failures_reach_discovery_and_only_a_missing_workspace_is_absent',
    'blocking_policy_refuses_each_invariant', 'blocking_trigger_paths::',
    'blocking_selection_margin_refuses_a_seeded_overlap_and_deduplicates_commands')]
filters.extend(['units::table_checks::reader_tests::','units::table_checks::census_tests::'])
filters.append('tests::an_hourly_path_selects_only_its_declaring_row')
filters.append('tests::selection_follows_paths_and_widens_on_what_is_unknown')
filters.extend(['tests::budgets::measurements_bound_selections_and_explicit_rows_refuse_missing_readings', 'hourly::pool_tests::pooled_limits_refuse_zero_and_default_to_their_settings'])
filters.extend(['hourly::pool_tests::the_early_target_pool_name_is_reserved', 'hourly::platform_tests::a_hostless_row_runs_on_macos_and_linux_refuses_apple_rows_and_unbudgeted_timing', 'hourly::platform_tests::a_linux_row_needs_its_own_processor_budget'])
filters.append("hourly::schedule::checks::resource_tests::")
# Unit::missing_requirements through the output table, unmodified.
filters.append('tests::followup::requirements_resolve_the_configured_executable_in_the_working_tree')
cargo = ['cargo','test','--offline','--locked','-p','exact-loop','--lib','--']


def run(args, cwd=root, env=None, reject=False):
    p = subprocess.run(args,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if bool(p.returncode) != reject:
        print(p.stdout[-3000:],flush=True)
        raise RuntimeError(f'unexpected status {p.returncode} for {args}')
    return p.stdout


def build(path):
    (path/'base.lsrk').write_text(base_source)
    # Fault builds compile single module sources that import these by name.
    for module in ['text.lsrk','number.lsrk','fields.lsrk']:
        shutil.copy(shared.with_name(module),path)
    shutil.copy('../types.lsrk',path)
    shutil.copy('../shared/unit_catalog.lsrk',path)
    shutil.copy('../shared/unit_load.lsrk',path)
    shutil.copy('../shared/unit_owner.lsrk',path)
    shutil.copy('../shared/process_output.lsrk',path)
    shutil.copy('../schedule/admission.lsrk',path/'schedule.lsrk')
    policy=Path('../process/policy.lsrk').read_text().splitlines(keepends=True)
    assert policy[0].startswith('from "text.lsrk" import ')
    (path/'process.lsrk').write_text(''.join(policy[1:]))
    (path/'units.lsrk').write_text(source)
    builds = {}
    for kind,args in [('native',['--static-lib','libunits.a','--emit-abi','abi']),
                      ('wasm32',['--target=wasm32','-o','units.wasm'])]:
        cmd = [laser,'build','units.lsrk','--release','--lean',*args,'--json']
        result = json.loads(run(cmd,cwd=path))
        assert result['ok'] and result['verification_mode']=='lean4'
        builds[kind] = dict(command='laser '+' '.join(cmd[1:]),approved=result['lean_approved'],
                            residual=result['lean_total']-result['lean_approved'])
    return builds


def observe():
    dest = work/'harvest'
    fixture.overlay(tree,dest)
    budget.instrument(dest)
    rank.instrument(dest)
    graph.instrument(dest)
    triggers.instrument(dest)
    resources.instrument(dest)
    flags.instrument(dest)
    lookup.instrument(dest)
    wide.instrument(dest)
    command.instrument(tree,dest)
    margin.instrument(tree,dest)
    scope.instrument(tree,dest)
    review.instrument(tree,dest)
    route.instrument(tree,dest)
    covered.instrument(tree,dest)
    chain.instrument(tree,dest)
    membership.instrument(tree,dest)
    index.instrument(dest)
    endpoints.instrument(dest)
    settings.instrument(dest)
    obs_settings=work/'settings.jsonl'
    obs_settings.write_text('')
    projection.instrument(dest)
    obs_projection=work/'projection.jsonl'
    obs_projection.write_text('')
    pool_limits.instrument(dest)
    obs_limits=work/'limits.jsonl'
    obs_limits.write_text('')
    definition.instrument(tree,dest)
    obs_definition=work/'definition.jsonl'
    obs_definition.write_text('')
    selection.instrument(tree,dest)
    obs_selection=work/'selection.jsonl'
    obs_selection.write_text('')
    declared.instrument(dest)
    decode.instrument(dest)
    obs_decode.write_text('')
    obs_declared=work/'declared.jsonl'
    obs_declared.write_text('')
    timing.instrument(dest)
    obs_timing=work/'timing.jsonl'
    obs_timing.write_text('')
    workspaces.instrument(tree,dest)
    obs_workspaces=work/'workspaces.jsonl'
    obs_workspaces.write_text('')
    warning_order.instrument(dest)
    obs_warning_order=work/'warning_order.jsonl'
    obs_warning_order.write_text('')
    copies.instrument(dest)
    report.instrument(dest)
    obs_report.write_text('')
    copied=work/'copies.jsonl'
    copied.write_text('')
    points=work/'endpoints.jsonl'
    points.write_text('')
    prefixes=work/'index.jsonl'
    prefixes.write_text('')
    cargo_rows=work/'membership.jsonl'
    cargo_rows.write_text('')
    chains=work/'chain.jsonl'
    chains.write_text('')
    coverage=work/'covered.jsonl'
    coverage.write_text('')
    routed=work/'route.jsonl'
    routed.write_text('')
    decisions=work/'review.jsonl'
    decisions.write_text('')
    domain=work/'scope.jsonl'
    domain.write_text('')
    limits=work/'margin.jsonl'
    limits.write_text('')
    grammar=work/'command.jsonl'
    grammar.write_text('')
    costs=work/'wide.jsonl'
    costs.write_text('')
    queries=work/'lookup.jsonl'
    queries.write_text('')
    options=work/'flags.tsv'
    options.write_text('')
    products=work/'resources.jsonl'
    products.write_text('')
    cases = work/'triggers.jsonl'
    cases.write_text('')
    graphs = work/'graph.jsonl'
    graphs.write_text('')
    ranks = work/'rank.tsv'
    ranks.write_text('')
    events = work/'events.jsonl'
    events.write_text('')
    live = work/'live.jsonl'
    live.write_text('')
    cmd = cargo+['units::budget::lo_report_cases','units::lo_decode_cases','units::lo_settings_cases','units::budget::lo_projection_cases','units::lo_limits_cases','units::lo_definition_cases','units::lo_selection_cases','units::lo_declared_cases','units::lo_time_cases','units::game_scope::lo_workspace_cases','units::budget::lo_warning_cases','units::budget::lo_copy_cases','units::budget::lo_event_cases','units::budget::lo_index_cases','units::game_scope::lo_membership_cases','units::blocking_policy::lo_chain_cases','units::blocking_policy::lo_covered_cases','units::blocking_policy::lo_route_cases','units::blocking_policy::lo_review_cases','units::game_scope::lo_scope_cases','units::budget::lo_margin_cases','units::blocking_policy::lo_command_cases','units::budget::lo_wide_cases','units::lo_lookup_cases','units::blocking_policy::lo_flag_cases','units::lo_resource_cases','units::lo_trigger_cases','units::lo_graph_cases','units::budget::lo_rank_cases','units::budget::lo_price_cases','units::lo_boundaries',*filters,'--test-threads=1']
    env = dict(os.environ,CARGO_TARGET_DIR=str(work/'harvest-target'),
               CARGO_PROFILE_TEST_DEBUG='0',LOOP_UNIT_OBSERVATIONS=str(live),
               LOOP_PRICE_OBSERVATIONS=str(events),LOOP_RANK_OBSERVATIONS=str(ranks),
               LOOP_GRAPH_OBSERVATIONS=str(graphs),LOOP_TRIGGER_OBSERVATIONS=str(cases),
               LOOP_PRODUCT_OBSERVATIONS=str(products),LOOP_FLAG_OBSERVATIONS=str(options),
               LOOP_LOOKUP_OBSERVATIONS=str(queries),LOOP_WIDE_OBSERVATIONS=str(costs),
               LOOP_COMMAND_OBSERVATIONS=str(grammar),LOOP_MARGIN_OBSERVATIONS=str(limits),
               LOOP_SCOPE_OBSERVATIONS=str(domain),
               LOOP_REVIEW_OBSERVATIONS=str(decisions),
               LOOP_ROUTE_OBSERVATIONS=str(routed),
               LOOP_COVERED_OBSERVATIONS=str(coverage),
               LOOP_CHAIN_OBSERVATIONS=str(chains),
               LOOP_COPIES_OBSERVATIONS=str(copied),
               LOOP_WARNING_OBSERVATIONS=str(obs_warning_order),
               LOOP_WORKSPACE_OBSERVATIONS=str(obs_workspaces),
               LOOP_TIMING_OBSERVATIONS=str(obs_timing),
               LOOP_DECLARED_OBSERVATIONS=str(obs_declared),
               LOOP_DECODE_OBSERVATIONS=str(obs_decode),
               LOOP_REPORT_OBSERVATIONS=str(obs_report),
               LOOP_SELECTION_OBSERVATIONS=str(obs_selection),
               LOOP_DEFINITION_OBSERVATIONS=str(obs_definition),
               LOOP_LIMITS_OBSERVATIONS=str(obs_limits),
               LOOP_PROJECTION_OBSERVATIONS=str(obs_projection),
               LOOP_SETTINGS_OBSERVATIONS=str(obs_settings),
               LOOP_ENDPOINTS_OBSERVATIONS=str(points),
               LOOP_INDEX_OBSERVATIONS=str(prefixes),
               LOOP_MEMBERSHIP_OBSERVATIONS=str(cargo_rows))
    output = run(cmd,cwd=dest,env=env)
    names = re.findall(r'^test ((?:units|hourly|tests)::\S+) \.\.\. ok$',output,re.M)
    assert 'units::lo_boundaries' in names and all(any(c.startswith(f) for c in names) for f in filters)
    assert 'units::budget::lo_price_cases' in names
    assert 'units::budget::lo_rank_cases' in names
    assert 'units::lo_graph_cases' in names
    assert 'units::lo_trigger_cases' in names
    assert 'units::lo_resource_cases' in names
    assert 'units::blocking_policy::lo_flag_cases' in names
    assert 'units::lo_lookup_cases' in names
    assert 'units::budget::lo_wide_cases' in names
    assert 'units::blocking_policy::lo_command_cases' in names
    assert 'units::budget::lo_margin_cases' in names
    assert 'units::game_scope::lo_scope_cases' in names
    assert 'units::blocking_policy::lo_review_cases' in names
    assert 'units::blocking_policy::lo_route_cases' in names
    assert 'units::blocking_policy::lo_covered_cases' in names
    assert 'units::blocking_policy::lo_chain_cases' in names
    assert 'units::game_scope::lo_membership_cases' in names
    assert 'units::budget::lo_index_cases' in names
    assert 'units::budget::lo_event_cases' in names
    assert 'units::budget::lo_copy_cases' in names
    assert 'units::budget::lo_warning_cases' in names
    assert 'units::game_scope::lo_workspace_cases' in names
    assert 'units::lo_time_cases' in names
    assert 'units::lo_declared_cases' in names
    assert 'units::lo_decode_cases' in names
    assert 'units::budget::lo_report_cases' in names
    assert 'units::lo_selection_cases' in names
    assert 'units::lo_definition_cases' in names
    assert 'units::lo_limits_cases' in names
    assert 'units::budget::lo_projection_cases' in names
    assert 'units::lo_settings_cases' in names
    return live,events,ranks,graphs,cases,products,options,queries,costs,grammar,limits,domain,decisions,routed,coverage,chains,cargo_rows,prefixes,points,obs_settings,obs_projection,obs_limits,obs_definition,obs_selection,obs_declared,obs_timing,obs_workspaces,obs_warning_order,copied,dict(command=' '.join(cmd),passed=len(names),cases=names,
                     recorded=len(live.read_text().splitlines()))


def compare(path, files, transcripts, rankings, graphs, cases, products, options, queries, costs, grammar, limits, domain, decisions, routed, coverage, chains, cargo_rows, prefixes, points, obs_settings, obs_projection, obs_limits, obs_definition, obs_selection, obs_declared, obs_timing, obs_workspaces, obs_warning_order, copied):
    count, tests = replay.tests(files)
    prices, additions = budget.events(transcripts)
    rank_count, rank_tests = rank.vectors(rankings)
    graph_count, graph_tests = graph.replay(graphs)
    trigger, trigger_tests = triggers.vectors(cases)
    product_count, product_tests = resources.vectors(products)
    option_count, option_tests = flags.vectors(options)
    query_count, query_tests = lookup.vectors(queries)
    wide_count, wide_tests = wide.vectors(costs)
    parsed, command_tests = command.vectors(grammar)
    limit_count, limit_tests = margin.vectors(limits)
    scope_count, scope_tests = scope.vectors(domain)
    review_count, review_tests = review.vectors(decisions)
    route_count, route_tests = route.vectors(routed)
    path_count, path_tests = covered.vectors(coverage)
    chain_cases, chain_tests = chain.vectors(chains)
    membership_cases, membership_tests = membership.vectors(cargo_rows)
    prefix_count, prefix_tests = index.vectors(prefixes)
    point_count, point_tests = endpoints.vectors(points)
    settings_count, settings_tests = settings.vectors(obs_settings)
    projection_count, projection_tests = projection.vectors(obs_projection)
    limits_count, limits_tests = pool_limits.vectors(obs_limits)
    definition_count, definition_tests = definition.vectors(obs_definition)
    selection_count, selection_tests = selection.vectors(obs_selection)
    declared_count, declared_tests = declared.vectors(obs_declared)
    decode_count, decode_tests, decode_k = decode.vectors([Path('oracle/decode.jsonl'), obs_decode])
    timing_count, timing_tests = timing.vectors(obs_timing)
    workspaces_count, workspaces_tests = workspaces.vectors(obs_workspaces)
    warning_order_count, warning_order_tests = warning_order.vectors(obs_warning_order)
    copied_count, copied_tests = copies.vectors(copied)
    report_count, report_tests = report.vectors([Path('oracle/report.jsonl')])
    tests += (additions + rank_tests + graph_tests + trigger_tests + product_tests +
              option_tests + query_tests + wide_tests + command_tests + limit_tests + scope_tests + review_tests + route_tests + path_tests + chain_tests + membership_tests + prefix_tests + point_tests + settings_tests + projection_tests + limits_tests + definition_tests + selection_tests + declared_tests + timing_tests + workspaces_tests + warning_order_tests + copied_tests + decode_tests + report_tests)
    (path/'replay.lsrk').write_text(source+'\n'+tests)
    out = json.loads(run([laser,'test','replay.lsrk','--json'],cwd=path))
    assert out['ok'] and out['passed'] and len(out['arms'])==3
    # Update 7: an entry error leaves failed at 0. Require the one entry complete.
    assert out['entry_errors']==0 and [e['path'].rsplit('/',1)[-1] for e in out['entries']]==['replay.lsrk'] and out['entries'][0]['status']=='complete', out['entries']
    assert len(out['entries'][0]['tests'])==out['passed'] and all(t['status']=='passed' for t in out['entries'][0]['tests'])
    observations = int(run(['node','oracle/wasm.js',path/'units.wasm',*files]))
    assert observations==sum(len(f.read_text().splitlines()) for f in files)
    prices['wasm_events'] = int(run(['node','oracle/budget.js',path/'units.wasm',*transcripts]))
    prices['wasm_command'] = 'node oracle/budget.js units.wasm oracle/events.jsonl events.jsonl'
    prices['distinct_rankings'] = rank_count
    prices['wasm_rankings'] = int(run(['node','oracle/rank.js',path/'units.wasm',*rankings]))
    prices['rank_command'] = 'node oracle/rank.js units.wasm oracle/rank.tsv rank.tsv'
    closures = dict(distinct=graph_count,
                    wasm=int(run(['node','oracle/graph.js',path/'units.wasm',*graphs])),
                    command='node oracle/graph.js units.wasm oracle/graph.jsonl graph.jsonl')
    trigger['wasm'] = int(run(['node','oracle/triggers.js',path/'units.wasm','both',*cases]))
    trigger['command'] = 'node oracle/triggers.js units.wasm both oracle/triggers.jsonl triggers.jsonl'
    resource = dict(distinct=product_count,
                    wasm=int(run(['node','oracle/resources.js',path/'units.wasm',*products])),
                    command='node oracle/resources.js units.wasm oracle/resources.jsonl resources.jsonl')
    policies = dict(distinct=option_count,
                    wasm=int(run(['node','oracle/flags.js',path/'units.wasm',*options])),
                    command='node oracle/flags.js units.wasm oracle/flags.tsv flags.tsv')
    lookups = dict(distinct=query_count,
                   wasm=int(run(['node','oracle/lookup.js',path/'units.wasm',*queries])),
                   command='node oracle/lookup.js units.wasm oracle/lookup.jsonl lookup.jsonl')
    assert lookups['wasm']==sum(len(f.read_text().splitlines()) for f in queries)
    commands = dict(distinct=wide_count,
                    wasm=int(run(['node','oracle/wide.js',path/'units.wasm',*costs])),
                    command='node oracle/wide.js units.wasm oracle/wide.jsonl wide.jsonl')
    parsed['wasm'] = int(run(['node','oracle/command.js',path/'units.wasm',*grammar]))
    parsed['command'] = 'node oracle/command.js units.wasm oracle/command.jsonl command.jsonl'
    amounts = dict(distinct=limit_count,
                   wasm=int(run(['node','oracle/margin.js',path/'units.wasm',*limits])),
                   command='node oracle/margin.js units.wasm oracle/margin.jsonl margin.jsonl')
    steps = dict(distinct=scope_count,
                 wasm=int(run(['node','oracle/scope.js',path/'units.wasm',*domain])),
                 command='node oracle/scope.js units.wasm oracle/scope.jsonl scope.jsonl')
    rows = dict(distinct=review_count,
                wasm=int(run(['node','oracle/review.js',path/'units.wasm',*decisions])),
                command='node oracle/review.js units.wasm oracle/review.jsonl review.jsonl')
    filters = dict(distinct=route_count,
                wasm=int(run(['node','oracle/route.js',path/'units.wasm',*routed])),
                command='node oracle/route.js units.wasm oracle/route.jsonl route.jsonl')
    covered_paths = dict(distinct=path_count,
                wasm=int(run(['node','oracle/covered.js',path/'units.wasm',*coverage])),
                command='node oracle/covered.js units.wasm oracle/covered.jsonl covered.jsonl')
    chain_count = dict(distinct=chain_cases,
                wasm=int(run(['node','oracle/chain.js',path/'units.wasm',*chains])),
                command='node oracle/chain.js units.wasm oracle/chain.jsonl chain.jsonl')
    members = dict(distinct=membership_cases,
                wasm=int(run(['node','oracle/membership.js',path/'units.wasm',*cargo_rows])),
                command='node oracle/membership.js units.wasm oracle/membership.jsonl membership.jsonl')
    ranges = dict(distinct=prefix_count,
                wasm=int(run(['node','oracle/index.js',path/'units.wasm',*prefixes])),
                command='node oracle/index.js units.wasm oracle/index.jsonl index.jsonl')
    buckets = dict(distinct=point_count,
                wasm=int(run(['node','oracle/endpoints.js',path/'units.wasm',*points])),
                command='node oracle/endpoints.js units.wasm oracle/endpoints.jsonl endpoints.jsonl')
    found_report = dict(k_tests=report_count,
                wasm=run(['node','oracle/report.js',path/'units.wasm',Path('oracle/report.jsonl'),obs_report]).split(),
                command='node oracle/report.js units.wasm oracle/report.jsonl report.jsonl')
    found_report['wasm'], found_report['short_loans'] = map(int, found_report['wasm'])
    assert found_report['wasm'] >= len(Path('oracle/report.jsonl').read_text().splitlines())
    amounts_copied = dict(distinct=copied_count,
                wasm=int(run(['node','oracle/copies.js',path/'units.wasm',*copied])),
                command='node oracle/copies.js units.wasm oracle/copies.jsonl copies.jsonl')
    found_warning_order=dict(distinct=warning_order_count,
        wasm=int(run(['node','oracle/warning_order.js',path/'units.wasm',*obs_warning_order])),
        command='node oracle/warning_order.js units.wasm oracle/warning_order.jsonl warning_order.jsonl')
    found_workspaces=dict(distinct=workspaces_count,
        wasm=int(run(['node','oracle/workspaces.js',path/'units.wasm',*obs_workspaces])),
        command='node oracle/workspaces.js units.wasm oracle/workspaces.jsonl workspaces.jsonl')
    found_timing=dict(distinct=timing_count,
        wasm=int(run(['node','oracle/timing.js',path/'units.wasm',*obs_timing])),
        command='node oracle/timing.js units.wasm oracle/timing.jsonl timing.jsonl')
    decoded=run(['node','oracle/decode.js',path/'units.wasm','oracle/decode.jsonl',obs_decode]).split('\n')
    calls,retries,least,numbers,deferred,dense,tight,floors=map(int,decoded[0].split())
    found_decode=dict(distinct=decode_count, k_cases=decode_k, wasm=calls, short_loans=retries, least_loans=least, dense_loans=dense,
        tight_least_loans=tight, least_loans_at_a_documented_floor=floors,
        numbers=dict(rows=numbers, differ=deferred, sources=json.loads(decoded[1]), blocker='BLOCKERS.md#vendored-toml-converts-scalars-while-reading'),
        command='node oracle/decode.js units.wasm oracle/decode.jsonl decode.jsonl')
    found_declared=dict(distinct=declared_count,
        wasm=int(run(['node','oracle/declared.js',path/'units.wasm',*obs_declared])),
        command='node oracle/declared.js units.wasm oracle/declared.jsonl declared.jsonl')
    found_selection=dict(distinct=selection_count,
        wasm=int(run(['node','oracle/selection.js',path/'units.wasm',*obs_selection])),
        command='node oracle/selection.js units.wasm oracle/selection.jsonl selection.jsonl')
    found_definition=dict(distinct=definition_count,
        wasm=int(run(['node','oracle/definition.js',path/'units.wasm',*obs_definition])),
        command='node oracle/definition.js units.wasm oracle/definition.jsonl definition.jsonl')
    found_limits=dict(distinct=limits_count,
        wasm=int(run(['node','oracle/limits.js',path/'units.wasm',*obs_limits])),
        command='node oracle/limits.js units.wasm oracle/limits.jsonl limits.jsonl')
    found_projection=dict(distinct=projection_count,
        wasm=int(run(['node','oracle/projection.js',path/'units.wasm',*obs_projection])),
        command='node oracle/projection.js units.wasm oracle/projection.jsonl projection.jsonl')
    found_settings=dict(distinct=settings_count,
        wasm=int(run(['node','oracle/settings.js',path/'units.wasm',*obs_settings])),
        command='node oracle/settings.js units.wasm oracle/settings.jsonl settings.jsonl')
    return dict(report=found_report,decode=found_decode,settings=found_settings,projection=found_projection,limits=found_limits,definition=found_definition,selection=found_selection,declared=found_declared,timing=found_timing,workspaces=found_workspaces,warning_order=found_warning_order,copies=amounts_copied,endpoints=buckets,index=ranges,membership=members,chain=chain_count,covered=covered_paths,route=filters,review=rows,scope=steps,margins=amounts,grammar=parsed,wide=commands,lookups=lookups,arguments=policies,resources=resource,triggers=trigger,closures=closures,command='laser test replay.lsrk --json',passed=out['passed'],arms=out['arms'],
                budget=prices,
                distinct=count,wasm=observations,wasm_command='node oracle/wasm.js units.wasm '+
                ' '.join(f.name for f in files))


def main():
    if not __debug__:
        raise RuntimeError('Assertions required')
    assert sys.argv[1:] in ([],["bench"],["stock"])
    work.mkdir(parents=True,exist_ok=True)
    if sys.argv[1:]==['stock']:
        return driver.stock(tree,work)
    if sys.argv[1:]==['bench']:
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            path=Path(tmp)
            build(path)
            return driver.driver(run,tree,work,path,'bench')
    pin = os.environ.get('EXACT3_PIN')
    if (tree/'.git').exists():
        pin = run(['git','rev-parse','HEAD'],cwd=tree).strip()
    compiler = os.environ.get('K_PIN') or os.environ['LASER_PIN']
    assert pin and compiler
    evidence = dict(passed=False,host=platform.platform(),laser=compiler,
                    exact3=pin,rustc=run(['rustc','--version']).strip(),
                    source_sha256=hashlib.sha256(source.encode()).hexdigest(),
                    base_text_sha256=hashlib.sha256(shared.read_bytes()).hexdigest(),
                    base_number_sha256=hashlib.sha256(shared.with_name('number.lsrk').read_bytes()).hexdigest(),
                    base_fields_sha256=hashlib.sha256(shared.with_name('fields.lsrk').read_bytes()).hexdigest(),
                    copies_sha256=hashlib.sha256(Path('oracle/copies.jsonl').read_bytes()).hexdigest(),
                    warning_order_sha256=hashlib.sha256(Path('oracle/warning_order.jsonl').read_bytes()).hexdigest(),
                    workspaces_sha256=hashlib.sha256(Path('oracle/workspaces.jsonl').read_bytes()).hexdigest(),
                    schedule_sha256=hashlib.sha256(Path('../schedule/admission.lsrk').read_bytes()).hexdigest(),
                    types_sha256=hashlib.sha256(Path('../types.lsrk').read_bytes()).hexdigest(),
                    unit_catalog_sha256=hashlib.sha256(Path('../shared/unit_catalog.lsrk').read_bytes()).hexdigest(),
                    unit_load_sha256=hashlib.sha256(Path('../shared/unit_load.lsrk').read_bytes()).hexdigest(),
                    unit_owner_sha256=hashlib.sha256(Path('../shared/unit_owner.lsrk').read_bytes()).hexdigest(),
                    process_output_sha256=hashlib.sha256(Path('../shared/process_output.lsrk').read_bytes()).hexdigest(),
                    report_sha256=hashlib.sha256(Path('oracle/report.jsonl').read_bytes()).hexdigest(),
                    process_policy_sha256=hashlib.sha256(Path('../process/policy.lsrk').read_bytes()).hexdigest(),
                    timing_sha256=hashlib.sha256(Path('oracle/timing.jsonl').read_bytes()).hexdigest(),
                    declared_sha256=hashlib.sha256(Path('oracle/declared.jsonl').read_bytes()).hexdigest(),
                    selection_sha256=hashlib.sha256(Path('oracle/selection.jsonl').read_bytes()).hexdigest(),
                    definition_sha256=hashlib.sha256(Path('oracle/definition.jsonl').read_bytes()).hexdigest(),
                    limits_sha256=hashlib.sha256(Path('oracle/limits.jsonl').read_bytes()).hexdigest(),
                    projection_sha256=hashlib.sha256(Path('oracle/projection.jsonl').read_bytes()).hexdigest(),
                    settings_sha256=hashlib.sha256(Path('oracle/settings.jsonl').read_bytes()).hexdigest(),
                    endpoints_sha256=hashlib.sha256(Path('oracle/endpoints.jsonl').read_bytes()).hexdigest(),
                    index_sha256=hashlib.sha256(Path('oracle/index.jsonl').read_bytes()).hexdigest(),
                    membership_sha256=hashlib.sha256(Path('oracle/membership.jsonl').read_bytes()).hexdigest(),
                    chain_sha256=hashlib.sha256(Path('oracle/chain.jsonl').read_bytes()).hexdigest(),
                    covered_sha256=hashlib.sha256(Path('oracle/covered.jsonl').read_bytes()).hexdigest(),
                    route_sha256=hashlib.sha256(Path('oracle/route.jsonl').read_bytes()).hexdigest(),
                    review_sha256=hashlib.sha256(Path('oracle/review.jsonl').read_bytes()).hexdigest(),
                    scope_sha256=hashlib.sha256(Path('oracle/scope.jsonl').read_bytes()).hexdigest(),
                    margin_sha256=hashlib.sha256(Path('oracle/margin.jsonl').read_bytes()).hexdigest(),
                    command_sha256=hashlib.sha256(Path('oracle/command.jsonl').read_bytes()).hexdigest(),
                    wide_sha256=hashlib.sha256(Path('oracle/wide.jsonl').read_bytes()).hexdigest(),
                    lookup_sha256=hashlib.sha256(Path('oracle/lookup.jsonl').read_bytes()).hexdigest(),
                    flags_sha256=hashlib.sha256(Path('oracle/flags.tsv').read_bytes()).hexdigest(),
                    products_sha256=hashlib.sha256(Path('oracle/resources.jsonl').read_bytes()).hexdigest(),
                    trigger_sha256=hashlib.sha256(Path('oracle/triggers.jsonl').read_bytes()).hexdigest(),
                    graph_sha256=hashlib.sha256(Path('oracle/graph.jsonl').read_bytes()).hexdigest(),
                    rank_sha256=hashlib.sha256(Path('oracle/rank.tsv').read_bytes()).hexdigest(),
                    events_sha256=hashlib.sha256(Path('oracle/events.jsonl').read_bytes()).hexdigest(),
                    vectors_sha256=hashlib.sha256(vectors.read_bytes()).hexdigest())
    try:
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            path = Path(tmp)
            evidence['rung1'] = build(path)
            evidence['unicode'] = triggers.escape_table(run,path)
            live,events,ranks,graphs,cases,products,options,queries,costs,grammar,limits,domain,decisions,routed,coverage,chains,cargo_rows,prefixes,points,obs_settings,obs_projection,obs_limits,obs_definition,obs_selection,obs_declared,obs_timing,obs_workspaces,obs_warning_order,copied,evidence['oracle'] = observe()
            evidence['comparison'] = compare(path,[vectors,live],[Path('oracle/events.jsonl'),events],[Path('oracle/rank.tsv'),ranks],
                                             [Path('oracle/graph.jsonl'),graphs],
                                             [Path('oracle/triggers.jsonl'),cases],
                                             [Path('oracle/resources.jsonl'),products],
                                             [Path('oracle/flags.tsv'),options],
                                             [Path('oracle/lookup.jsonl'),queries],
                                             [Path('oracle/wide.jsonl'),costs],
                                             [Path('oracle/command.jsonl'),grammar],
                                             [Path('oracle/margin.jsonl'),limits],
                                             [Path('oracle/scope.jsonl'),domain],
                                             [Path('oracle/review.jsonl'),decisions],
                                             [Path('oracle/route.jsonl'),routed],
                                             [Path('oracle/covered.jsonl'),coverage],
                                             [Path('oracle/chain.jsonl'),chains],
                                             [Path('oracle/membership.jsonl'),cargo_rows],
                                             [Path('oracle/index.jsonl'),prefixes],
                                             [Path('oracle/endpoints.jsonl'),points],
                                             [Path('oracle/settings.jsonl'),obs_settings],
                                             [Path('oracle/projection.jsonl'),obs_projection],
                                             [Path('oracle/limits.jsonl'),obs_limits],
                                             [Path('oracle/definition.jsonl'),obs_definition],
                                             [Path('oracle/selection.jsonl'),obs_selection],
                                             [Path('oracle/declared.jsonl'),obs_declared],
                                             [Path('oracle/timing.jsonl'),obs_timing],
                                             [Path('oracle/workspaces.jsonl'),obs_workspaces],
                                             [Path('oracle/warning_order.jsonl'),obs_warning_order],
                                             [Path('oracle/copies.jsonl'),copied])
            print(evidence['comparison'],flush=True)
            assert paths[3:6]==[Path('budget.lsrk'),Path('rank.lsrk'),Path('closure.lsrk')]
            for stem in ('files','command','command_lines'):
                evidence[stem+'_sweep'] = faults.ledger([Path(stem+'.lsrk')],'command',stem+'-')
            for stem in ('index_order','index_ranges'):
                evidence[stem+'_sweep'] = faults.ledger([Path(stem+'.lsrk')],'index',stem+'-')
            for stem in ('copy_keys','copies'):
                evidence[stem+'_sweep'] = faults.ledger([Path(stem+'.lsrk')],'copies',stem+'-')
            evidence['copies_faults'] = copies.faults(run,laser,path)
            evidence['warning_order_sweep'] = faults.ledger([Path('warning_order.lsrk')],'warning_order','warning_order-')
            evidence['warning_order_faults'] = warning_order.faults(run,laser,path)
            evidence['workspaces_sweep'] = faults.ledger([Path('workspaces.lsrk')],'workspaces','workspaces-')
            evidence['workspaces_faults'] = workspaces.faults(run,laser,path)
            evidence['timing_paths_sweep'] = faults.ledger([Path('timing_paths.lsrk')],'timing','timing_paths-')
            evidence['timing_words_sweep'] = faults.ledger([Path('timing_words.lsrk')],'timing','timing_words-')
            evidence['timing_faults'] = timing.faults(run,laser,path)
            evidence['declared_sweep'] = faults.ledger([Path('declared.lsrk')],'declared','declared-')
            evidence['declared_faults'] = declared.faults(run,laser,path)
            evidence['decode_sweep'] = faults.ledger([Path('decode.lsrk')],'decode','decode-')
            evidence['decode_faults'] = decode.faults(run,laser,path)
            evidence['report_sweep'] = faults.ledger([Path('report.lsrk')],'report','report-')
            evidence['report_faults'] = report.faults(run,laser,path,[Path('oracle/report.jsonl')])
            evidence['select_widen_sweep'] = faults.ledger([Path('select_widen.lsrk')],'selection','select_widen-')
            evidence['select_sweep'] = faults.ledger([Path('select.lsrk')],'selection','select-')
            evidence['select_reason_sweep'] = faults.ledger([Path('select_reason.lsrk')],'selection','select_reason-')
            evidence['selection_faults'] = selection.faults(run,laser,path)
            evidence['definition_paths_sweep'] = faults.ledger([Path('definition_paths.lsrk')],'definition','definition_paths-')
            evidence['definition_sweep'] = faults.ledger([Path('definition.lsrk')],'definition','definition-')
            evidence['definition_message_sweep'] = faults.ledger([Path('definition_message.lsrk')],'definition','definition_message-')
            evidence['definition_faults'] = definition.faults(run,laser,path)
            evidence['limits_sweep'] = faults.ledger([Path('limits.lsrk')],'limits','limits-')
            evidence['limits_faults'] = pool_limits.faults(run,laser,path)
            evidence['projection_sweep'] = faults.ledger([Path('projection.lsrk')],'projection','projection-')
            evidence['projection_faults'] = projection.faults(run,laser,path)
            evidence['settings_match_sweep'] = faults.ledger([Path('settings_match.lsrk')],'settings','settings_match-')
            evidence['settings_sweep'] = faults.ledger([Path('settings.lsrk')],'settings','settings-')
            evidence['settings_message_sweep'] = faults.ledger([Path('settings_message.lsrk')],'settings','settings_message-')
            evidence['settings_faults'] = settings.faults(run,laser,path)
            evidence['endpoints_sweep'] = faults.ledger([Path('endpoints.lsrk')],'endpoints','endpoints-')
            evidence['endpoints_faults'] = endpoints.faults(run,laser,path)
            evidence['index_faults'] = index.faults(run,laser,path)
            evidence['membership_sweep'] = faults.ledger([Path('membership.lsrk')],'membership','membership-')
            evidence['membership_faults'] = membership.faults(run,laser,path)
            evidence['chain_sweep'] = faults.ledger([Path('chain.lsrk')],'chain','chain-')
            evidence['chain_faults'] = chain.faults(run,laser,path)
            evidence['covered_sweep'] = faults.ledger([Path('covered.lsrk')],'covered','covered-')
            evidence['covered_faults'] = covered.faults(run,laser,path)
            evidence['route_sweep'] = faults.ledger([Path('route.lsrk')],'route','route-')
            evidence['route_faults'] = route.faults(run,laser,path)
            evidence['review_sweep'] = faults.ledger([Path('review.lsrk')],'review','review-')
            evidence['review_faults'] = review.faults(run,laser,path)
            evidence['scope_sweep'] = faults.ledger([Path('scope.lsrk')],'scope','scope-')
            evidence['scope_faults'] = scope.faults(run,laser,path)
            evidence['margin_sweep'] = faults.ledger([Path('margin.lsrk')],'margin','margin-')
            evidence['margin_faults'] = margin.faults(run,laser,path)
            evidence['command_faults'] = command.faults(run,laser,path)
            evidence['wide_sweep'] = faults.ledger([Path('wide.lsrk')],'wide','wide-')
            evidence['wide_faults'] = wide.faults(run,laser,path)
            evidence['lookup_sweep'] = faults.ledger([Path('lookup.lsrk')],'lookup','lookup-')
            evidence['lookup_faults'] = lookup.faults(run,laser,path)
            evidence['argument_sweep'] = faults.ledger([Path('flags.lsrk')],'flags','flags-')
            evidence['argument_faults'] = flags.faults(run,laser,path)
            evidence['resource_sweep'] = faults.ledger([Path('resources.lsrk')],'resources','resources-')
            evidence['reason_sweep'] = faults.ledger([Path('resource_lines.lsrk')],'resources','resource_lines-')
            evidence['product_faults'] = resources.faults(run,laser,path)
            evidence['trigger_sweep'] = faults.ledger(paths[6:7],'step','triggers-')
            evidence['diagnostic_sweep'] = faults.ledger(paths[7:8],'message','diagnostic-')
            evidence['trigger_faults'] = triggers.faults(run,laser,path)
            evidence['prior_sweep'] = faults.ledger(paths[:3])
            evidence['price_sweep'] = faults.ledger(paths[3:4],'price-fault','budget-')
            evidence['rank_sweep'] = faults.ledger(paths[4:5],'rank-fault','rank-')
            evidence['graph_sweep'] = faults.ledger(paths[5:6],'graph-fault','graph-')
            evidence['graph_faults'] = graph.faults(run,laser,path,paths[5].read_text())
            budget_source = paths[0].read_text()+paths[3].read_text()
            rank_source = paths[3].read_text().split('fn lo_units_command_cmp')[0]+paths[4].read_text()
            evidence['budget_faults'] = budget.faults(run,laser,path,budget_source)
            evidence['rank_faults'] = rank.faults(run,laser,path,rank_source)
            projections = ''.join(p.read_text() for p in paths[:3])
            evidence['mutations'] = faults.refusals(run,laser,path,projections,vectors)
            print('Named mutations refused',len(evidence['mutations']['refused']),flush=True)
            evidence['generated'] = driver.driver(run,tree,work,path,'compare')
            print('Generated',evidence['generated']['iterations'],flush=True)
            evidence['adapter'] = driver.adapter(run,tree,work,path,cargo,filters)
            evidence['stock_diagnostic'] = dict(command='bash check.sh stock',
                                               prior_log='oracle/stock-failures.log',
                                               passed=False, rerun=False)
            evidence['passed'] = True
    except Exception as exc:
        evidence['failure'] = str(exc)
        raise
    finally:
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')


if __name__ == '__main__':
    main()
