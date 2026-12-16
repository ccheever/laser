"""Replace successful K results one at a time in the live Rust adapter.

Keep the K call. A caller that discards the answer should survive this test.
Run these controls separately so the joined Cargo artifacts stay intact.
"""
import json
import arithmetic
import os
from pathlib import Path
import re
import shutil
import subprocess

# Select errors or missing results, never fabricate a live pointer, an
# initialized row, a writable loan or a permission to use shared memory.
reuse = 'the_lowest_free_index_is_reused_first'
owned = 'rows_that_own_are_cloned_by_a_page_copy_and_dropped_once'
bound = 'a_derived_or_owning_source_can_be_bound'
query = 'a_query_joins_filters_and_takes_options_in_entity_order_at_both_page_sizes'
sparse = 'sparse_scans_probe_only_the_required_suffix'
choices = {
    'column_find': (query,'out_ret = false;'),
    'column_ready': (owned,'out_ret = u32::MAX;'),
    'shared_event': (owned,'out_ret = false;'),
    'side_event': (owned,'out_ret = false;'),
    'allocator_request': (reuse, 'out_ret = u32::MAX;'),
    'allocator_spawn': (reuse, 'out_ret = u32::MAX;'),
    'allocator_despawn': (reuse, 'out_ret = generation;'),
    'allocator_matches': (reuse, 'out_ret = false;'),
    'column_absent': (reuse, 'out_ret = u32::MAX as u64;'),
    'change': (owned, 'if event == 3 { out_ret = 1; }'),
    'advance': (reuse, 'out_ret = 0;'),
    'store_accepts': (query, 'out_ret = false;'),
    'store_len': (query, 'out_ret = 0;'),
    'store_route': (bound, 'out_ret = 0;'),
    'store_writable': (query, 'out_ret = false;'),
    'column_first': (sparse, 'out_ret = 0;'),
    'column_settle': (owned, 'out_ret = false;'),
    'column_erase': ('mask', 'out_ret = 0;'),
    'column_prepare': ('a_loop_that_writes_every_row_prepares_each_page_once_at_two_sizes', 'out_ret = true;'),
    'column_detach': ('unique', 'out_ret = present;'),
}


def check(here, rust, work, rounds=4096):
    project = work/'answers'
    build = work/'store-joined-check'
    crate = project/'store'
    project.mkdir(exist_ok=True)
    if crate.exists(): shutil.rmtree(crate)
    overlay = work/'store-overlay/game/store'
    shutil.copytree(overlay/'src',crate/'src')
    shutil.copyfile(overlay/'build.rs',crate/'build.rs')
    data = rust/'game/data'
    manifest=(here.parent/'oracle/Cargo.toml').read_text().split('[[bin]]')[0]
    manifest=manifest.replace('../../../../../../rust/game/store','store').replace('../../../../../../rust/game/data',str(data))
    (project/'Cargo.toml').write_text(manifest)
    (crate/'Cargo.toml').write_text('[package]\nname="exact-game-store"\nversion="0.1.0"\nedition="2021"\n[dependencies]\nexact-game-data={path="'+str(data)+'"}\n')
    shutil.copyfile(here.parent/'oracle/Cargo.lock',project/'Cargo.lock')
    tests=project/'tests'
    tests.mkdir(exist_ok=True)
    for name in ['store.rs','fallback_contract.rs']:
        shutil.copyfile(rust/'game/store/tests'/name,tests/name)
    fixture=(tests/'store.rs').read_text().split('#[test]')[0]
    (tests/'effects.rs').write_text(fixture+(here/'oracle/effects.rs').read_text())
    (tests/'history.rs').write_text(fixture+(here/'oracle/history_cases.rs').read_text())
    source=(build/'probes/store.rs').read_text()
    exports={n for p in here.glob('*.lsrk') for n in re.findall(r'^pub fn gs_(\w+)\(',p.read_text(),re.M)}
    # The graph now calls gs_bind inside the owner. Discover all external
    # calls from the generated consumer in addition to scanning the exports.
    consumers = {n for p in (crate/'src').rglob('*.rs')
                 for n in re.findall(r'\bgs_(\w+)\s*\(', p.read_text())}
    assert exports==choices.keys() | {'bind','column_turn','column_mark','column_publish'}
    assert exports & consumers == choices.keys(), (exports & consumers) ^ choices.keys()
    (tests/'graph.rs').write_text((tests/'fallback_contract.rs').read_text().split('#[test]')[0]
                                  +(here/'oracle/graph.rs').read_text())
    for fn, (_, replacement) in choices.items():
        start=source.index('pub fn gs_'+fn+'(')
        end=source.index('\n}',start)
        i=source.index('    Ok(out_ret)',start,end)
        source=source[:i]+f'''
    if crate::store_probe() == "wrong:{fn}" && !std::thread::panicking() {{
        static SEEN: std::sync::Once = std::sync::Once::new();
        SEEN.call_once(|| eprintln!("REPLACED gs_{fn}"));
        {replacement}
    }}
'''+source[i:]
    (project/'binding.rs').write_text(source)
    env=dict(os.environ, CARGO_TARGET_DIR=str(project/'target'), STORE_BUILD=str(build),
             STORE_BINDINGS=str(project/'binding.rs'), RUST_BACKTRACE='0', CARGO_BUILD_JOBS='1')
    for key,name in [('SLAB','slab'),('SLOT','directory'),('HOLD','holds'),('TIE','ties')]:
        env[key+'_BINDINGS']=str(build/'probes'/(name+'.rs'))
    cmd=['cargo','test','--locked','--offline','--tests','--no-run','--message-format=json']
    def compile_tests(folder):
        result=subprocess.check_output(cmd,cwd=folder,env=dict(env,CARGO_TARGET_DIR=str(folder/'target')),text=True)
        return {d['target']['name']:d['executable'] for d in map(json.loads,result.splitlines())
                if d.get('executable') and 'test' in d['target']['kind']}
    programs=compile_tests(project)
    original=work/'answers-stock'
    original.mkdir(exist_ok=True)
    shutil.copytree(tests,original/'tests',dirs_exist_ok=True)
    stock_manifest=(here.parent/'oracle/Cargo.toml').read_text().split('[[bin]]')[0]
    stock_manifest=stock_manifest.replace('../../../../../../rust/game',str(rust/'game'))
    (original/'Cargo.toml').write_text(stock_manifest)
    shutil.copyfile(project/'Cargo.lock',original/'Cargo.lock')
    stock=compile_tests(original)
    def generated(app,kind='graph'):
        output=subprocess.check_output([app[kind],kind+'_transitions','--exact','--nocapture'],
            env=dict(env,GRAPH_CASES=str(rounds),STORE_TEST_PROBE=''), text=True)
        return [line for line in output.splitlines() if line.startswith('CHECK ')]
    expected,actual=generated(stock),generated(programs)
    assert expected and len(expected)==len(actual), (len(expected),len(actual))
    for left,right in zip(expected,actual):
        assert left==right,(left,right)
    print(len(actual),'generated fallback transitions matched',flush=True)

    left_rows,right_rows=generated(stock,'history'),generated(programs,'history')
    assert left_rows and len(left_rows)==len(right_rows)
    for left,right in zip(left_rows,right_rows):
        assert left==right,(left,right)
    print(len(left_rows),'generated page history transitions matched',flush=True)

    # The stock executable supplies a correct public result without K.
    # The identical test must satisfy the call witness only on the adapter.
    traces={}
    refused_stock={}
    def witness(entry, binary, case):
        key=binary,case
        if key not in traces:
            traces[key]=[]
            for apps in [stock,programs]:
                data=subprocess.check_output([apps[binary],case,'--exact','--nocapture'],
                    env=dict(env,STORE_TEST_PROBE='trace'), text=True,stderr=subprocess.STDOUT)
                assert '1 passed;' in data
                traces[key].append(set(re.findall(r'K_REACHED ([\w.]+)',data)))
        baseline,live=traces[key]
        assert entry in live and entry not in baseline,(entry,key)
        refused_stock[entry]=binary+'::'+case
    rejected={}
    controls=set()
    for fn,(case,_) in choices.items():
        name='effects' if case in ('mask','unique','window') else 'fallback_contract' if case==bound else 'store'
        witness('store.gs_'+fn,name,case)
        args=[programs[name],case,'--exact','--nocapture']
        def run(key):
            return subprocess.run(args, cwd=project, env=dict(env,STORE_TEST_PROBE=key),
                                  stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=120)
        if case not in controls:
            good=run('')
            assert good.returncode==0 and '1 passed;' in good.stdout,good.stdout[-500:]
            controls.add(case)
        bad=run('wrong:'+fn)
        if bad.returncode and 'REPLACED gs_'+fn in bad.stdout and 'test result: FAILED' in bad.stdout:
            rejected['gs_'+fn]=name+'::'+case
        else:
            print('SURVIVED',fn,bad.returncode,bad.stdout[-350:],flush=True)
    print(len(controls),'controls,',len(rejected),'wrong answers refused',flush=True)
    assert len(rejected)==len(choices)
    schema_entries=set(re.findall(r'^\s*fn (gs_schema_\w+)\(', (here/'schema_owner.lsrk').read_text(),re.M))
    assert schema_entries
    for name in sorted(schema_entries):
        binary,case=('fallback_contract',bound) if name in ('gs_schema_bind','gs_schema_edge') else ('store',query)
        witness('schema.'+name,binary,case)
        args=[programs[binary],case,'--exact','--nocapture']
        for mode,label in [('skip','SKIPPED'),('wrong','REPLACED')]:
            bad=run(mode+':'+name)
            assert bad.returncode and label+' '+name in bad.stdout and 'test result: FAILED' in bad.stdout,(name, mode, bad.stdout[-500:])
    print(len(schema_entries),'schema entries refused both bypass and wrong value')
    history_entries=set(re.findall(r'^\s*fn (gs_history_\w+)\(', (here/'history_owner.lsrk').read_text(),re.M))
    assert history_entries
    for name in sorted(history_entries):
        case={'gs_history_announce':'derive_marked_preserves_hashes_restores_and_last_word_presence',
              'gs_history_read':'a_changed_page_is_given_with_the_span_of_its_marked_rows',
              'gs_history_publish':sparse, 'gs_history_turn':'window'}.get(name,owned)
        binary='effects' if case=='window' else 'store'
        witness('history.'+name,binary,case)
        args=[programs[binary],case,'--exact','--nocapture']
        for mode,label in [('skip','SKIPPED'),('wrong','REPLACED')]:
            bad=run(mode+':'+name)
            assert bad.returncode and label+' '+name in bad.stdout and 'test result: FAILED' in bad.stdout,(name, mode, bad.stdout[-500:])
    print(len(history_entries),'history entries refused both bypass and wrong value')
    report=dict(arithmetic=arithmetic.check(here,work,env), generated_history=dict(seed=0x67736565, transitions=len(left_rows),rounds=rounds),
                history_controls=sorted(history_entries),stock_substitutions=refused_stock,
                generated_graph=dict(seed=0xc759113a, rounds=rounds, transitions=len(actual),
                    refused=sum(not line.endswith(' ""') for line in actual)),
                schema_controls=sorted(schema_entries), commands=[' '.join(cmd),'STORE_TEST_PROBE=wrong:ENTRY TEST CASE --exact --nocapture'],
                controls=len(controls),rejected=rejected)
    (here/'answers.json').write_text(json.dumps(report,indent=2)+'\n')
    return report


if __name__=='__main__':
    check(Path.cwd(), Path(os.environ['RUST_TREE']), Path(os.environ['CARGO_TARGET_DIR']).parent/'store_group/scratch')
