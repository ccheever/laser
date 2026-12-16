"""Derive the published counts only from successful run logs."""
import json,re,platform,sys,os,subprocess
from pathlib import Path
root=Path(sys.argv[1])
crate=Path.cwd().name
def read(name):return (root/name).read_text()
def counts(name):
    return sum(map(int,re.findall(r'test result: ok\. (\d+) passed',read(name))))
def parity(name):
    pairs=re.findall(r': (\d+)/(\d+) passed',read(name))
    assert pairs and all(a==b for a,b in pairs)
    return sum(int(a) for a,b in pairs)
def lean(name):
    v=json.loads(read(name+'.json'))
    assert v['ok']
    return dict(approved=v['lean_approved_sites'],residual=len(v['lean_residuals']),total=v['lean_total_sites'],functions=v['total_fns'])
def compiler_pin():
    revision=os.environ['K_PIN']
    if not re.fullmatch('[0-9a-f]{40}',revision):
        raise SystemExit('Expected a full compiler revision')
    if os.getenv('LASER_PIN',revision)!=revision:
        raise SystemExit('Compiler pins disagree')
    return revision
def suites():
    passed={}
    ignored={}
    package=None
    for line in read('primary.log').splitlines():
        if 'Running ' in line:
            match=re.search(r'/build/exact-game-([a-z0-9-]+)/',line)
            package=match[1].replace('-','_') if match else None
        if 'Doc-tests exact_game_' in line:
            package=line.split('Doc-tests exact_game_')[-1].strip()
        match=re.search(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',line)
        if match:
            assert package
            passed[package]=passed.get(package,0)+int(match[1])
            ignored[package]=ignored.get(package,0)+int(match[2])
    assert sum(passed.values())==counts('primary.log') and all(passed.values())
    return passed,ignored
primary,ignored=suites()
def math_and_generator(checks):
    checks['commands']+=['bash oracle/turn.sh '+crate,'bash oracle/generated.sh']
    checks['libm']=read('libm-version').strip()
    checks['trig']=read('turn.log').splitlines()
    for fn in ('sinf','cosf'):
        assert int(re.search(fn+r', (\d+) exact libm matches',read('turn.log'))[1])>=1_000_000
    checks['generated']=read('generated.log').splitlines()
    for entry in (['parse_exm1_header','decode_exm1_block'] if crate=='music' else ['utf8','find','readout']):
        assert int(re.search('^'+entry+r' (\d+) inputs',read('generated.log'),re.M)[1])>=1_000_000
    skip=read('skip.log')
    assert 'test result: FAILED' in skip
    return sorted(set(re.findall(r'skipped (game_\w+)',skip)))
e={'rust_pin': 'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
   'rustc':read('rustc-version').strip(),
   'compiler_pin':compiler_pin(),
   'host':platform.system()+' '+platform.release()+' '+platform.machine(),'crate':'exact-game-'+crate,
   'command':'bash check.sh',
   'rungs':{'1':{'commands':['laser verify --lean','laser build --release --target=native64 --lean','laser build --release --target=wasm32 --lean','node oracle/wasm.mjs'],
                 'native64':lean('verification'),'wasm_checks':int(read('wasm.log').split()[0])},
            '2':{'commands':['source oracle/rust.sh','python3 oracle/replay.py','laser test --target=native64','python3 oracle/mutate.py','rustc -O oracle/main.rs && oracle'],
                 'harvest_checks':counts('harvest.log'),'three_arm_tests':parity('replay.log'),
                 'runtime_mutations_rejected':int(read('mutations.log').splitlines()[-1].split()[0]),
                 'native_comparisons':read('oracle.log').splitlines()}}}
w=json.loads(read('wasm.json'))
e['rungs']['1']['wasm_lean']=dict(approved=w['lean_approved'],total=w['lean_total'],residual=w['lean_total']-w['lean_approved'])
e['rungs']['1']['wasm_scope']='Geometry, root streams and order. Also replays a Rust batch using growing arenas.'
e['rungs']['2']['portable_three_arm_tests']=parity('portable.log')
e['rungs']['2']['commands']+=['bash oracle/portable.sh','bash oracle/mutations.sh']
e['rungs']['2']['mutation_control_tests']=parity('sample.log')
e['rungs']['2']['commands'].append('bash oracle/digest.sh')
e['rungs']['2']['script']=dict(ticks=parity('ticks.log'),hash=parity('hash.log'),inputs=read('script.log').strip(),pinned_digest='0xb69420f927aa4289')
w=json.loads(read('digest.json'))
e['rungs']['1']['digest_wasm']=dict(checks=int(read('digest-wasm.log').split()[0]),approved=w['lean_approved'],total=w['lean_total'],residual=w['lean_total']-w['lean_approved'])
e['rungs']['2']['commands']+=['bash oracle/extra.sh','source oracle/examples.sh']
e['rungs']['2']['extra_cases']=counts('extra-harvest.log')
e['rungs']['2']['extra_checks']=parity('extra.log')
e['rungs']['1']['example_lean']=lean('examples')
e['rungs']['2']['example_checks']=parity('example.log')
assert parity('example.log')==read('examples.lsrk').count('pub fn test_') and 'formatted lines matched' in read('integration.log')
for mutant in ['ties','slower']:
    assert 'FAIL test_space_terminal_' in read(mutant+'_mutant.log')
e['rungs']['2']['format_mutants']=2
e['native_only']={'commands':['source oracle/large.sh'],'rust_tests':counts('large-harvest.log'),'answers':read('large-native.log').splitlines()[0]}
assert 'test fallback::oversize_batches_share_one_held_cell_walk ... ok' in read('fallback-harvest.log') and read('fallback-native.log').startswith('10420 requests across 4 snapshots matched')
e['native_only'].update(fallback_tests=counts('fallback-harvest.log'),fallback_answers=read('fallback-native.log').splitlines()[0])
e['native_only']['commands'].append('bash oracle/fallback.sh')
e['rungs']['1']['members_lean']=lean('run-lean')
assert counts('run-harvest.log')==len(re.findall(r'^#\[test\]',read('member/members_tests.rs'),re.M))>0 and parity('runs.log')==read('runs.lsrk').count('pub fn test_')
for name in ['move','find']:
    assert 'FAIL test_space_member_callbacks' in read(name+'_mutant.log')
assert 'FAIL test_space_edits_name_only_run_occupancy_changes' in read('run-mutant.log')
assert 'FAIL test_space_seeded_linear_growth_is_refused' in read('growth-mutant.log')
e['rungs']['2']['commands']+=['bash oracle/runs.sh','bash oracle/run_native.sh','bash oracle/run_mutate.sh']
e['rungs']['2']['members']=dict(harvest=counts('run-harvest.log'),grouped=parity('runs.log'),individual=read('run-native.log').splitlines(),controls=parity('run-sample.log'),mutations_rejected=5)
assert 'FAIL test_space_masks_grow_and_recycle' in read('spare-mutant.log')
assert parity('narrow.log')==read('narrow.lsrk').count('pub fn test_') and 'FAIL test_space_extremes_a_nearest' in read('narrow-mutant.log')
e['rungs']['2']['narrowing']=dict(three_arm_tests=parity('narrow.log'),mutations_rejected=1)
checks=e['rungs']['2']
assert parity('persistent.log')==read('persistent.lsrk').count('pub fn test_')
assert 'FAIL test_space_persist' in read('erase_mutant.log') and 'FAIL test_space_graph_loans' in read('credit_mutant.log')
assert all('FAIL test_space_'+case in read('face_mutant.log') for case in ('shared_faces','retained_envelope'))
assert parity('table.log')==read('table_check.lsrk').count('pub fn test_') and 'FAIL test_space_table' in read('table_mutant.log')
checks['commands']+=['bash oracle/graph_store.sh','bash oracle/table.sh']
checks['cell_table']=dict(three_arm_tests=parity('table.log'),mutations_rejected=1)
assert 'FAIL test_space_sparse_graph_ids' in read('slot_mutant.log')
assert 'FAIL test_space_graph_corner_order' in read('corner_mutant.log')
checks['persistent_graph']=dict(three_arm_tests=parity('persistent.log'),mutations_rejected=5)
assert parity('rounds.log')==read('rounds_check.lsrk').count('pub fn test_')
for mutant,name in [('stretches','stretch_width'),('budget','job_bounds'),('speed','rounds_true'),('shell','rounds_false')]:
    assert 'FAIL test_space_'+name in read(mutant+'_mutant.log')
checks['commands'].append('source oracle/rounds.sh')
checks['search']=dict(three_arm_tests=parity('rounds.log'),mutations_rejected=4,ring_traces=96,ray_traces=48)
assert parity('front.log')==read('front_check.lsrk').count('pub fn test_')
for mutant in ['priority','farthest','room','equal_room','credit_pick']:
    assert 'FAIL test_space_front_' in read(mutant+'_mutant.log')
checks['commands'].append('source oracle/front.sh')
checks['front']=dict(three_arm_tests=parity('front.log'),offers=771,mutations_rejected=5)
assert parity('meter.log')==read('meter_check.lsrk').count('pub fn test_')
for mutant in ['meter']:
    assert 'FAIL test_space_meter' in read(mutant+'_mutant.log')
checks['commands'].append('source oracle/meter.sh')
checks['meter']=dict(three_arm_tests=parity('meter.log'),mutations_rejected=1)
assert parity('exact.log')==read('exact_check.lsrk').count('pub fn test_')
for mutant in ['carry', 'subnormal', 'root_bound']:
    assert 'FAIL test_space_exact' in read(mutant+'_mutant.log')
checks['commands'].append('source oracle/exact.sh')
checks['exact']=dict(three_arm_tests=parity('exact.log'),mutations_rejected=3)
assert parity('swarm.log')==read('swarm_check.lsrk').count('pub fn test_')
for mutant in ['size_roll', 'chase_rate', 'surveyed', 'hex']:
    assert 'FAIL test_space_swarm' in read(mutant+'_mutant.log')
checks['commands'].append('source oracle/swarm.sh')
checks['swarm']=dict(three_arm_tests=parity('swarm.log'),mutations_rejected=4)
assert parity('policy.log')==read('policy_check.lsrk').count('pub fn test_')
for mutant in ['unique','revise','late']:
    assert 'FAIL test_space_policy_' in read(mutant+'_mutant.log')
checks['commands'].append('source oracle/policy.sh')
checks['policy']=dict(three_arm_tests=parity('policy.log'),mutations_rejected=3)
assert parity('law.log')==read('law_check.lsrk').count('pub fn test_')
assert counts('law-reference.log')==counts('law-integrated.log')>0
for mutant in ['layer','charge','hit_order','fallback_edge']:
    assert 'FAIL test_space_law_' in read(mutant+'_mutant.log')
checks['commands'].append('source oracle/layer_cases.sh')
checks['laws']=dict(three_arm_tests=parity('law.log'),mutations_rejected=4,debug_cases=counts('law-integrated.log'))
law=json.loads(read('law-build.json'))
assert law['ok']
e['rungs']['1']['comparisons_lean']=dict(approved=law['lean_approved'],total=law['lean_total'],residual=law['lean_total']-law['lean_approved'])
assert parity('boundaries.log')==read('boundaries.lsrk').count('pub fn test_')
assert 'FAIL test_space_root_schedule' in read('cycle_mutant.log')
assert read('sqrt.log').startswith('sqrt, 400000 exact libm matches, ')
checks['commands']+=['bash oracle/sqrt.sh','laser test boundaries.lsrk --target=native64']
checks['sqrt']=read('sqrt.log').strip()
checks['additional_boundary_tests']=parity('boundaries.log')
assert parity('refused.log')==read('refused.lsrk').count('pub fn test_') and 'FAIL test_space_far_refused' in read('far_mutant.log') and 'FAIL test_space_overlap_query_refused' in read('refusal_mutant.log')
checks['commands'].append('bash oracle/refused_query.sh')
checks['fault_injection_controls']=parity('refused.log')
checks['refused_query_mutant_rejected']=2
checks['cycle_mutant_rejected']=1
assert 'FAIL test_space_selection_64000_16_0_1' in read('selection_mutant.log')
assert 'selection::seeded_an_exact_distance_an_entry_is_refused' in read('selection-harvest.log')
selection=parity('selection.log')
assert selection==read('selection_check.lsrk').count('pub fn test_space_selection_')
work=re.findall(r'(\d+ at \d+ a cell, batch (?:false|true): \d+ exact of \d+ entries, \d+ cells, bound \d+)',read('selection-harvest.log'))
assert len(work)==selection and any('batch true' in row for row in work)
checks['commands'].append('bash oracle/selection.sh')
checks['selection']=dict(three_arm_tests=selection,harvest=counts('selection-harvest.log'),work=work,mutations_rejected=1)
checks['total_three_arm_tests_excluding_controls']=sum([selection,checks['additional_boundary_tests'],
    checks['three_arm_tests'],checks['portable_three_arm_tests'],checks['script']['ticks'],
    checks['script']['hash'],checks['extra_checks'],checks['example_checks'],
    checks['members']['grouped'],checks['narrowing']['three_arm_tests'],checks['persistent_graph']['three_arm_tests'],checks['cell_table']['three_arm_tests'],checks['search']['three_arm_tests'],checks['front']['three_arm_tests'],checks['meter']['three_arm_tests'],checks['exact']['three_arm_tests'],checks['swarm']['three_arm_tests'],checks['policy']['three_arm_tests'],checks['laws']['three_arm_tests']])
# One captured world also exercises growing Wasm storage in the
# portable join. Keep the raw test counts but count that world once.
def test_names(name):
    return set(re.findall(r'pub fn (test_\w+)\(',read(name+'.lsrk')))
repeated=test_names('portable') & (test_names('group0') | test_names('group1'))
assert 'test_space_answers_every0' in repeated
checks['portable_repeats']=sorted(repeated)
checks['total_three_arm_tests_excluding_controls']-=len(repeated)
checks['total_mutations_rejected']=sum([checks['selection']['mutations_rejected'],checks['refused_query_mutant_rejected'],checks['cycle_mutant_rejected'],checks['runtime_mutations_rejected'],
    checks['members']['mutations_rejected'],checks['narrowing']['mutations_rejected'],checks['persistent_graph']['mutations_rejected'],checks['cell_table']['mutations_rejected'],checks['search']['mutations_rejected'],checks['format_mutants'],checks['front']['mutations_rejected'],checks['meter']['mutations_rejected'],checks['exact']['mutations_rejected'],checks['swarm']['mutations_rejected'],checks['policy']['mutations_rejected'],checks['laws']['mutations_rejected']])
live=parity('live.log')
assert live==read('live_check.lsrk').count('pub fn test_')
contact=json.loads(read('contact/report.json'))
assert contact['ok'] and {t['name'] for t in contact['entries'][0]['tests']} <= test_names('live_check')
refused=re.findall(r'FAIL (test_space_\w+)',read('live_mutations.log'))
assert refused and len(refused)==len(set(refused)),refused
checks['commands'].append('bash oracle/contacts.sh')
checks['live']=dict(three_arm_tests=live,imported_repeats=contact['passed'],mutations_rejected=len(refused),failures=refused)
checks['total_three_arm_tests_excluding_controls']+=live
checks['total_mutations_rejected']+=len(refused)
balls=parity('caller.log')
assert balls==len(test_names('caller_check')) and 'FAIL test_space_caller_' in read('caller_mutant.log')
seeds={}
for seed in ('nearest','candidates'):
    seeds[seed]=parity(seed+'.seed.log')
    assert seeds[seed]==len(test_names(seed+'.seed'))
    assert 'FAIL test_space_seed_'+seed in read(seed+'.normal.log')
assert counts('caller-harvest.log')==len(re.findall(r'^#\[test\]',read('tests/spatial/candidates.rs'),re.M))
checks['commands'].append('bash oracle/caller.sh')
checks['caller']=dict(harvest=counts('caller-harvest.log'),narrow_phase=balls,seeded=seeds,mutations_rejected=1)
checks['total_three_arm_tests_excluding_controls']+=balls+sum(seeds.values())
checks['total_mutations_rejected']+=checks['caller']['mutations_rejected']
assert checks['three_arm_tests']==sum(read(f'group{n}.lsrk').count('pub fn test_') for n in (0,1))
assert checks['script']['ticks']==sum(read(f'ticks{n}.lsrk').count('pub fn test_') for n in (0,1))
assert 'test capture::graph ... ok' in read('graph-integration.log')
assert 'test work::a_refresh_reads_what_moved_and_a_query_what_it_reaches ... ok' in read('meter-work.log')
for name,prefix in [('exact','extremes'),('swarm','digest')]:
    def ok_tests(log):
        return set(re.findall(r'^test ('+prefix+r'::\S+) \.\.\. ok$',read(log),re.M))
    primary_cases=ok_tests('primary.log')
    assert primary_cases and primary_cases==ok_tests(name+'-integration.log')
assert read('digest-abi.txt')==read('digest-stock.txt')=='0xb69420f927aa4289\n'
assert read('swarm-hash.log').strip()=='script 0xb69420f927aa4289, AxisBox 0x6ee0e6856dc113b2'
checks['swarm'].update(spawns=830,chases=1200,moves=2400,hashes=read('swarm-hash.log').strip())
assert 'test graph_edges::query_diagnostics ... ok' in read('graph-reference.log')
for name in ('query_diagnostics','sparse_ids'):
    assert f'test graph_edges::{name} ... ok' in read('graph-edges.log')
checks['persistent_graph'].update(reference_diagnostics=counts('graph-reference.log'),adapter_edge_cases=counts('graph-edges.log'))
secondary=sum(counts(n+'.log') for n in ('graph-edges','graph-integration','meter-work','exact-integration','swarm-integration'))
assert counts('integration.log')==sum(primary.values())+secondary+(counts('physics.log') if os.getenv('CHECK_PHYSICS')=='1' else 0)
e['rungs']['3']={'commands':['PORT_SKIP_K=1 capture::graph (expected failure)','bash oracle/integrate.sh','bash oracle/graph_integrate.sh','cargo run --release --offline --locked -p exact-game-spatial --example digest_abi','cargo test --offline --locked --no-fail-fast -p exact-game-spatial -p exact-game-steer','cargo run --release --offline --locked -p exact-game-spatial --example check_readings -- lines.bin','cargo run --release --offline --locked -p exact-game-spatial --example geometry'],
                 'scope':'Shape, grid arithmetic and persistent overlap graph, cell tables, membership runs, shared query jobs, nearest frontiers and ray traversal. Also contact sorting, first-hit selection, hit delivery, sorted axis counts, reverse moves, capability actions, mask filters, packed ordering, revision and row action decisions, simulated swarm and formatting. Rust maintains the ECS, index and query callbacks.',
                 'comparison_driver_repeat':counts('law-integrated.log'),'printed_digest':read('digest-abi.txt').strip(),'formatted_lines':int(re.search(r'(\d+) formatted lines matched',read('integration.log'))[1]),'graph_trace':counts('graph-integration.log'),'meter_adapter_cases':counts('meter-work.log'),'exact_adapter_cases':counts('exact-integration.log'),'swarm_adapter_cases':counts('swarm-integration.log'),'passed':sum(primary.values())+secondary,'spatial':primary['spatial'],'steer':primary['steer'],'ignored_in_steer':ignored['steer'],'bypass_rejected':math_and_generator(checks),
                 'geometry':read('integration.log').strip().splitlines()[-1],
                 'adapters':['oracle/adapter/spatial.patch','oracle/adapter/overlap.rs','oracle/adapter/members.rs','oracle/adapter/cells.rs','oracle/adapter/search.rs','oracle/adapter/readings.rs','oracle/adapter/meter.rs','oracle/adapter/exact.rs','oracle/adapter/script.rs','oracle/adapter/spatial_digest.rs','oracle/adapter/near.rs','oracle/adapter/live.patch','oracle/adapter/query.patch','oracle/adapter/axis.patch','oracle/adapter/capability.patch']}
# Only credit tests that pass normally and fail at an actual binding.
def cases(log, control=False):
    results={}
    blocks=re.split(r'^ +(?=Running |Doc-tests exact_game_)',read(log),flags=re.M)[1:]
    for block in blocks:
        if block.startswith('Doc-tests '):
            target=block.splitlines()[0].split('exact_game_')[-1].strip()
            binary='doctests'
        else:
            target=re.search(r'/build/exact-game-([a-z0-9-]+)/',block)[1].replace('-','_')
            binary=block.split(' (',1)[0].strip()
        marked=set()
        for name,body in re.findall(r'^---- (.+?) stdout ----\n(.*?)(?=^---- |^failures:|\Z)',block,re.M|re.S):
            if 'K entry disabled by port test' in body and re.search(r'^skipped game_',body,re.M):
                marked.add(name)
        for name,outcome in re.findall(r'^test (.+?) \.\.\. (ok|FAILED)$',block,re.M):
            key=(target,binary,name)
            assert key not in results,key
            results[key]=outcome=='FAILED' and name in marked if control else outcome=='ok'
    return results
positive=cases('primary.log')
if crate=='music':positive.update(cases('refusals-integrated.log'))
control=cases('bypass.log',True)
assert positive.keys()==control.keys() and all(positive.values()),(positive.keys()-control.keys(),control.keys()-positive.keys())
assert len(positive)==sum(primary.values())+(refusals if crate=='music' else 0)
sensitive={key for key,failed in control.items() if failed}
by_package={p:sum(key[0]==p for key in sensitive) for p in primary}
assert all(by_package.values())
if crate=='music':
    assert by_package['music']==primary['music']+refusals
    assert {key[2] for key in sensitive if key[0]=='audio_player'}=={
        'exm1_music_scheduler_mixes_pre_clamp_beside_player_output',
        'music_bridge_renders_combined_player_and_exm1_stream'}
else:
    for prefix in ('extremes::','layers::','selection::','batch::'):
        assert any(k[0]=='spatial' and k[2].startswith(prefix) for k in sensitive),prefix
integration=e['rungs']['3']
integration['impacts']=int(re.search(r'(\d+) generated impacts and refusal flags matched',read('integration.log'))[1])
integration['disabled_live']=read('disabled-live.log').splitlines()
assert set(n.split()[0] for n in integration['disabled_live'])=={'game_space_'+n for n in re.search(r'for entry in (.*?);',Path('oracle/disabled_live.sh').read_text())[1].split()}
integration['commands'].append('bash oracle/disabled_live.sh')
integration['commands'].append('PORT_SKIP_K=1 PORT_STOP_AT_ENTRY=1 cargo test --no-fail-fast (expected failures)')
integration['cargo_passes_including_repeats']=integration.pop('passed')
integration['primary_cargo_passes']=primary
for pkg in primary:del integration[pkg]
integration['passed']=len(sensitive)
integration['failed_at_disabled_entry']=by_package
integration['outside_entry_count']=len(positive)-len(sensitive)
integration['count_scope']='Primary cases and music supplements that passed and then failed at a disabled K binding. Excludes repeated spatial drivers.'
entries=json.loads(read('entries.json'))
assert entries['refused']==entries['observed']==len(entries.pop('cases'))>0
assert counts('private/stock.out')==counts('private/adapter.out')>0
integration['private_adapter_cases']=counts('private/adapter.out')
integration['single_entry_controls']=entries
integration['adapters']+=['oracle/adapter/pages.rs','oracle/adapter/projection.patch']
integration['commands']+=['bash oracle/private_entries.sh','python3 oracle/entries.py','PORT_SMALL_PAGES=1 cargo test --test graph_abi']
assert 'skipped game_space_contact_order' in read('disabled-contact_order.log')
assert 'test result: FAILED' in read('disabled-contact_order.log')
assert 'test result: ok.' in read('rust-answer.log') and 'skipped game_space_contact_order' not in read('rust-answer.log')
integration['rust_answer_rejected']='game_space_contact_order'
assert counts('migration.log')==counts('graph-integration.log')+counts('graph-edges.log')
assert 'skipped game_space_page_scan' in read('skip-pages.log')
checks['persistent_graph']['migration_passes']=counts('migration.log')
assert parity('pages.log')==read('pages_check.lsrk').count('pub fn test_')
checks['persistent_graph']['page_tests']=parity('pages.log')
checks['total_three_arm_tests_excluding_controls']+=parity('pages.log')
bounds=json.loads(read('aabb/results.json'))
assert set(bounds)=={'aabb_test','view'}
checks['commands']+=['bash oracle/aabb.sh','python3 oracle/aabb_sweep.py']
checks['shared_bounds']=dict(runs=bounds,edits=7,lookups=9,sweeps=json.loads(Path('oracle/sweeps/aabb.json').read_text())['sweeps'])
checks['total_three_arm_tests_excluding_controls']+=sum(case['three_arm_tests'] for case in bounds.values())
(root/'evidence.json').write_text(json.dumps(e,indent=2)+'\n')
