"""Replace successful K results one at a time in the live Rust adapter.

Keep the K call. A caller that discards the answer should survive this test.
Run these controls separately so the joined Cargo artifacts stay intact.
"""
import json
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
    'bind': (bound, 'out_ret = 4;'),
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
    'column_turn': ('window', 'bits.fill(0); starts.fill(0);'),
    'column_mark': (reuse, 'out_ret = 0;'),
    'column_publish': (sparse, 'out_ret = 2;'),
}


def check(here, rust, work):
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
    source=(build/'probes/store.rs').read_text()
    exports={n for p in here.glob('*.lsrk') for n in re.findall(r'^pub fn gs_(\w+)\(',p.read_text(),re.M)}
    assert exports==choices.keys(), exports ^ choices.keys()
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
    result=subprocess.check_output(cmd,cwd=project,env=env,text=True)
    programs={d['target']['name']:d['executable'] for d in map(json.loads,result.splitlines())
              if d.get('executable') and 'test' in d['target']['kind']}
    rejected={}
    controls=set()
    for fn,(case,_) in choices.items():
        name='effects' if case in ('mask','unique','window') else 'fallback_contract' if case==bound else 'store'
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
    args=[programs['store'],query,'--exact','--nocapture']
    for name in sorted(schema_entries):
        for mode,label in [('skip','SKIPPED'),('wrong','REPLACED')]:
            bad=run(mode+':'+name)
            assert bad.returncode and label+' '+name in bad.stdout and 'test result: FAILED' in bad.stdout,(name, mode, bad.stdout[-500:])
    print(len(schema_entries),'schema entries refused both bypass and wrong value')
    report=dict(schema_controls=sorted(schema_entries), commands=[' '.join(cmd),'STORE_TEST_PROBE=wrong:ENTRY TEST CASE --exact --nocapture'],
                controls=len(controls),rejected=rejected)
    (here/'answers.json').write_text(json.dumps(report,indent=2)+'\n')
    return report


if __name__=='__main__':
    check(Path.cwd(), Path(os.environ['RUST_TREE']), Path(os.environ['CARGO_TARGET_DIR']).parent/'store_group/scratch')
