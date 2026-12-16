"""Require use of successful results, independently of error propagation."""
from pathlib import Path
import os
import re
import subprocess

# Inside the test binding only, just after the real K call succeeds.
# Keep the status successful. Bound sizes so faults cannot request a
# huge allocation or accidentally turn a host loop into a busy wait.
changes = {
    'rc_assets_route':'u64::MAX',
    'rc_assets_catalog':'u64::MAX',
    'rc_assets_lookup':'u32::MAX',
    'rc_assets_fill':'false',
    'rc_attribute':'0',
    'rc_vertex_count':'0',
    'rc_index_plan':'5',
    'rc_index_size':'0',
    'rc_index_dirty':'u64::MAX',
    'rc_geometry_reach':'u64::MAX',
    'rc_geometry_write':'false',
    'rc_sampler':'5',
    'rc_assets_cache':'u32::MAX',
    'rc_assets_invalidate':'1',
    'rc_assets_arrival':'u64::MAX',
    'rc_assets_saved':'u64::from(u32::MAX)',
    'rc_assets_world':'false',
    'rc_assets_scope':'u64::MAX',
    'rc_assets_draw':'u32::MAX',
    'rc_assets_tracking':'u32::MAX',
    'rc_layer_widest':'0',
    'rc_layer_accept':'false',
    'rc_layer_bound':'false',
    'rc_layers_write':'false',
    'rc_assets_minimum':'u32::MAX',
    'rc_assets_window':'Default::default()',
    'rc_assets_begin':'3',
    'rc_assets_publish':'false',
    'rc_assets_close':'RcAssetsClose{ count:u32::MAX,epoch:0 }',
    'rc_assets_store':'RcAssetsClose{ count:0,epoch:0 }',
    'rc_assets_name':'!out_ret',
    'rc_assets_pending':'!out_ret',
    'rc_assets_hooks':'3',
    'rc_assets_rebuild':'u64::MAX',
}

def install(root):
    import bypass
    entries=set()
    import adopt
    for file in set((root/'assets/sources.order').read_text().split()).union(adopt.units):
        entries.update(re.findall(r'@export_abi\npub fn (\w+)',(root/'assets'/file).read_text()))
    assert entries==changes.keys(), entries.symmetric_difference(changes)
    bypass.replacements.update({k:'out_ret='+v+';' for k,v in changes.items()})
    return entries

def verify(work,game,exe,unit,routes,witnesses):
    detected={}
    for entry,first in sorted(witnesses.items()):
        choices=[first]+[case for _,case in sorted(routes.get(entry,[])) if case!=first]
        # Most tests only create a session. Prefer the case that starts
        # tracking with two seated views, then try all remaining routes.
        if entry=='rc_assets_tracking':
            choices.sort(key=lambda name: not name.startswith('schedule2::a_multisampled_frame_examines_'))
        for case in dict.fromkeys(choices):
            single=entry=='rc_assets_cache'
            probe=[exe,'--exact',case,'--test-threads=1']
            if single: probe=[unit,case]
            if case=='pool.rs': probe=[work/'pool-joined']
            result=subprocess.run(probe,cwd=game/'render-core',env=dict(os.environ,RC_CHECK_CALL='replace_'+entry),
                                  stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=120)
            if 'REPLACED '+entry not in result.stdout: continue
            if result.returncode and ('test result: FAILED' in result.stdout or case=='pool.rs'):
                (work/('return-'+entry+'.log')).write_text(result.stdout)
                detected[entry]=case
                break
        print('Observed result',entry,detected.get(entry,'MISSING'),flush=True)
    assert detected.keys()==changes.keys(),changes.keys()-detected.keys()
    return detected

def stock_tests(run,rust):
    log=run('cargo','test','--offline','--locked','--no-run','-p','exact-game-render-core',
            '--lib','--test','suite',cwd=rust/'game',label='stock-tests.log')
    return [Path(re.search(r'Executable (?:unittests )?'+name+r' \((.*)\)',log)[1])
            for name in ('src/lib.rs','tests/suite.rs')]

def substitute(work,rust,programs,observed):
    # Test-level observations are comparable even where a private K
    # helper has no standalone Rust signature. Replay the exact same
    # case against stock. A correct answer substituted after the K
    # fault must fail the requirement that the fault reach the caller.
    results={}
    refused={}
    for entry,case in observed.items():
        if case not in results:
            probe=[programs[1],'--exact',case,'--test-threads=1']
            if entry=='rc_assets_cache': probe=[programs[0],case]
            if case=='pool.rs': probe=[work/'pool-stock']
            p=subprocess.run(probe,cwd=rust/'game/render-core',
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=120)
            assert p.returncode==0 and ('test result: ok. 1 passed' in p.stdout or case=='pool.rs'),p.stdout[-800:]
            results[case]=p
        altered=(work/('return-'+entry+'.log')).read_text()
        def propagated(answer):
            return 'REPLACED '+entry in altered and ('test result: FAILED' in answer or
                (case=='pool.rs' and 'panicked' in answer))
        assert propagated(altered) and not propagated(results[case].stdout),entry
        refused[entry]=case
    print('Stock result substitutions refused',len(refused),flush=True)
    return refused
