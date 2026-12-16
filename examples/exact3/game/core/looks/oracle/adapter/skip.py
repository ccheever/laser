"""Skip each generated binding in isolation, using the original Rust assertions."""
import os, re, subprocess, json

# Cargo target and test filter. The observer, work seed and name counts
# have private callers, so these checks use the corresponding unit binaries.
reader=('suite','publications::seeded_reader_reports_the_publication_and_both_shapes')
work=('exact_game_session','publications::tests::cumulative_work_crosses_u32_max_through_the_reader')
hints=('suite','hints::')
handoffs=('exact_game_core','handoffs_use_the_completed_set_in_both_orders')
# Fault both sides of each transfer against the original game trace.
loans = {
    'gc_looks_'+name:'Default::default()' for name in
    'capture page finish release order compare paged_ordinal finite typed_sample splice mix sample_request retarget_check'.split()
}
loans.update(gc_looks_catalog='GcPublicationDirectory {sealed:true,..Default::default()}',
             gc_looks_register='u32::MAX',gc_looks_freeze='false',gc_looks_registered='u32::MAX',
             gc_looks_rebind='u32::MAX',gc_looks_reader='9',gc_looks_sidecar='u32::MAX')
loans.update(gc_looks_retarget_check='1',gc_looks_splice='9')
queries={
    'gc_looks_encode':reader,
    'gc_looks_decode':reader,
    'gc_looks_until':('suite','track_deadline::a_declared_look_ends_at_its_last_track_and_an_unending_one_stays_awake'),
    'gc_looks_diagnostic':reader,
    'gc_looks_refusal_path':('exact_game_core','publish::limit_tests::a_variant_reports_the_failing_field_after_its_siblings'),
    'gc_looks_shape_equal':('suite','publications::equality_checks_shape_without_changing_debug_output'),
    'gc_looks_touch':handoffs,
    'gc_looks_claimed':handoffs,
    'gc_looks_arrive':('exact_game_core','duplicate_ownership_abandons_the_dense_arrival_before_the_swap'),
    'gc_looks_commit':hints,
    'gc_looks_buffer':('exact_game_core','a_retried_present_releases_what_the_aborted_preparation_cloned'),
    'gc_looks_restart_step':('exact_game_core','restarts::tests::a_load_between_restores_keeps_another_history'),
    'gc_publish_names_work':work,
    'gc_looks_seed_publication_name_work':work,
    'gc_looks_directory_reserve':reader,
    'gc_looks_directory_step':reader,
    'gc_looks_directory_project':reader,
    'gc_publish_limit':('exact_game_core','publish::limit_tests::integer_limits_name_the_field_before_transfer'),
    'gc_owner_ordered_ordinal':('suite','present_fixes::ordered_look_recognizes_its_channel_among_arbitrary_instance_keys'),
    'gc_looks_cursor':hints,
    'gc_looks_log_probe':hints,
    'gc_looks_advance':hints,
    'gc_looks_hint':('present_cost','a_warm_declaration_uses_one_index_step'),
    'gc_looks_birth':('present_cost','a_warm_declaration_uses_one_index_step'),
    'gc_looks_can_remove':hints,
    'gc_looks_declaration':hints,
    'gc_looks_before_visible':('suite','render::a_row_is_read_with_its_value_before_for_an_entity_and_for_an_instance'),
    'gc_sampling_exact_track_ease':('suite','track_phase::ease_has_the_pinned_native_table'),
    'gc_looks_deadline':('suite','track_deadline::track_deadline_and_ends_account_for_nonzero_phase_and_overflow'),
}

answers={
    'gc_looks_encode':'dst.fill(0);',
    'gc_looks_decode':'dst.fill(0);',
    'gc_looks_until':'return Ok(Default::default());',
}

# Fault the generated session binding itself. Check each arm against
# the unmodified game's bytes, including independent clones.
methods='apply attach begin bind change find next prepare range record reserve restore route seal snapshot'.split()

def owner(work):
    abi=(work/'projection/abi/session.rs').read_text()
    assert sorted(re.findall(r'pub fn r#(\w+)\(',abi))==methods
    for name in methods:
        method=abi.index('pub fn r#'+name+'(')
        start=abi.index('{',method)+1
        end=abi.index('\n    }',start)
        bad=dict(route='1',reserve='u64::MAX',next='3',bind='3',change='5',find='u32::MAX').get(name,'false')
        skip=dict(reserve='0',prepare='true',apply='false',record='true',begin='false',seal='true',
                  snapshot='true',restore='true',range='true').get(name,bad)
        call=abi[start:end]
        before=f'\n        if crate::gc::looks_skip("projection_{name}") {{ return Ok({skip}); }}'
        after=f'\n        if crate::gc::looks_skip("projection_{name}_answer") {{ return Ok({bad}); }}'
        pos=call.rindex('\n        ')
        abi=abi[:start]+before+call[:pos]+after+call[pos:]+abi[end:]
    path=work/'instrumented-session.rs'
    path.write_text(abi)
    return str(path)

def check_owner(game,env,work):
    import sys
    from pathlib import Path
    sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
    import link
    build=['cargo','build','--offline','--locked','-p','exact-game-core','--message-format=json']
    lines=subprocess.check_output(build,cwd=game,env=env,text=True)
    files=[Path(p) for item in map(json.loads,lines.splitlines()) if item['reason']=='compiler-artifact' for p in item['filenames']]
    deps=sorted({f'-Ldependency={p.parent}' for p in files})
    rlib,=[p for p in files if p.name.startswith('libexact_game_core') and p.suffix=='.rlib']
    expected=(work/'trace-original.txt').read_bytes()
    assert link.trace(game,work,rlib,deps,'adapter',env)==expected
    result={}
    for method in methods+list(loans):
        for suffix in ('','_answer'):
            name=('' if method in loans else 'projection_')+method+suffix
            p=subprocess.run([work/'trace-adapter'],cwd=game,env=dict(env,LOOKS_SKIP=name),
                stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=60)
            assert f'skipped binding {name}'.encode() in p.stderr,name
            assert p.returncode==101 or p.returncode==0 and p.stdout!=expected,name
            (work/(name+'.skip.log')).write_bytes(p.stderr)
            result[name]=['trace-adapter','oracle/projection.rs']
            print('refused bypass',name,flush=True)
    return result

def instrument(work,src):
    calls=set()
    for name in ('looks.rs','publish.rs','restarts.rs'):
        calls.update(re.findall(r'gc::(gc_\w+)',(src/name).read_text()))
    assert calls==set(queries)|set(loans),calls^(set(queries)|set(loans))
    abi=(work/'abi/looks.rs').read_text()
    for name in [*queries,*loans]:
        pos=abi.index('{',abi.index('pub fn '+name+'('))+1
        value='1' if name=='gc_looks_cursor' else 'Default::default()'
        if name in ('gc_looks_encode','gc_looks_shape_equal'): value='true'
        if name in loans: value=loans[name]
        if name=='gc_looks_claimed': value='GcLooksStamp { present:1, space:0, ..Default::default() }'
        abi=abi[:pos]+f'''
    if super::looks_skip("{name}") {{ return Ok({value}); }}
'''+abi[pos:]
    for name,value in loans.items():
        pos=abi.index('Ok(out_ret)',abi.index('pub fn '+name+'('))
        fault=f'return Ok({value});'
        if name=='gc_looks_mix': fault='a.fill(0.0); x.fill(0);'
        abi=abi[:pos]+f'if super::looks_skip("{name}_answer") {{ {fault} }}\n    '+abi[pos:]
    for name,fault in answers.items():
        pos=abi.index('Ok(out_ret)',abi.index('pub fn '+name+'('))
        abi=abi[:pos]+f'if super::looks_skip("{name}_answer") {{ {fault} }}\n    '+abi[pos:]
    # Challenge only a live observer query after K has updated the state.
    # An adapter returning a shadow Rust answer would pass the test here.
    pos=abi.index('Ok(out_ret)',abi.index('pub fn gc_looks_restart_step('))
    abi=abi[:pos]+'''if op==3 && super::looks_skip("observer_since_answer") { return Ok(0); }
    '''+abi[pos:]
    abi+='''
pub(crate) fn looks_skip(name:&str)->bool {
    static SKIP:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    if SKIP.get_or_init(||std::env::var("LOOKS_SKIP").unwrap_or_default())!=name {return false;}
    static REPORTED:std::sync::Once=std::sync::Once::new();
    REPORTED.call_once(||eprintln!("skipped binding {name}"));
    true
}
'''
    path=work/'instrumented.rs'
    path.write_text(abi)
    return str(path)

def check(package,game,env,work):
    args=['cargo','test','--offline','--locked','-p',package,'--no-run','--message-format=json','--lib']
    if package=='exact-game-core': args.extend(['--test','suite','--test','present_cost'])
    builds=subprocess.check_output(args,cwd=game,env=env,text=True)
    bins={item['target']['name']:item['executable'] for item in map(json.loads,builds.splitlines())
          if item.get('executable') and item['profile']['test']}
    result={}
    controls=dict(queries,observer_since_answer=('exact_game_core','restarts::tests::an_unused_observer_holds_no_history'))
    controls.update({name+'_answer':queries[name] for name in answers})
    for name,(target,query) in controls.items():
        if (target=='exact_game_session')!=(package=='exact-game-session'): continue
        def invoke(skip):
            return subprocess.run([bins[target],query,'--test-threads=1','--nocapture'],cwd=game/('session' if target=='exact_game_session' else 'core'),
                env=dict(env,LOOKS_SKIP=skip),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        normal=invoke('')
        assert normal.returncode==0 and re.search(r'test result: ok. [1-9]\d* passed',normal.stdout),normal.stdout[-1200:]
        fault=invoke(name)
        (work/(name+'.skip.log')).write_text(fault.stdout)
        if fault.returncode!=101 or 'test result: FAILED' not in fault.stdout or f'skipped binding {name}' not in fault.stdout:
            raise RuntimeError(f'{name} bypass did not fail its test: {fault.stdout[-1000:]}')
        result[name]=[target,query]
        print('refused bypass',name,flush=True)
    return result
