"""Trace successful ABI calls, then suppress them independently in fresh test processes."""
from pathlib import Path
import os
import re
import subprocess

# Leave the status successful and substitute a valid but wrong result.
# The original positive test must notice the effect, including stale state.
replacements = {
    'rc_pipe_requests': 'out_ret=0;',
    'rc_prepare_layout': 'out_ret=0x54321;',
    'rc_present_level': 'out_ret.pitch+=4;',
    'rc_present_depth': 'out_ret.view=0;',
    'rc_prepare_pose': 'out_ret.bytes=4;',
    'rc_prepare_mirror': 'out_ret.bytes=4;',
    'rc_lazy_take': 'out_ret.tag=0;',
    'rc_device_policy': 'out_ret=1;',
    'rc_hint_order': 'if out_ret!=0 { out_ret=0x12; }',
    'rc_lazy_hint': 'out_ret=false;',
    'rc_pipe_select': 'out_ret=4;',
    'rc_name_find': 'out_ret+=1u64<<40;',
    'rc_sampling_equal': 'out_ret=false;',
    'rc_sampling_release': 'out_ret=0;',
    'rc_msaa_action': 'out_ret=0;',
    'rc_msaa_seen': 'out_ret+=512;',
    'rc_msaa_target': 'out_ret+=1u64<<40;',
    'rc_view_cached': 'out_ret=0;',
    'rc_view_begin': 'out_ret.key=1;',
    'rc_view_pair': 'out_ret=3;',
    'rc_view_motion': 'out_ret=false;',
    'rc_emit_batch': 'out_ret.bind=0;',
    'rc_emit_pull': 'out_ret=u64::MAX;',
    'rc_emit_request': 'out_ret&=3;',
    'rc_zero_lookup': 'out_ret=0;',
    'rc_zero_publish': 'bindings[4].offset|=1;',
    'rc_zero_begin': 'out_ret&=0xffffffff;',
    'rc_zero_enable': 'state.enabled=0;',
    'rc_device_retarget': 'out_ret=2;',
    'rc_slot_find': 'out_ret=1u64<<32;',
    'rc_payload_issue': 'out_ret=out_ret.wrapping_add(1);',
    'rc_payload_retire': 'out_ret=false;',
    'rc_payload_vacant': 'out_ret.generation=u32::MAX;',
    'rc_deadline_resume': 'out_ret=0;',
    'rc_deadline_first': 'out_ret=0;',
    'rc_deadline_admit': 'list.first=0;',
    'rc_hook_install': 'calls.until=0;',
    'rc_registration_set': 'if field==0 { row.flags=0; }',
    'rc_registration_has': 'if field==0 { out_ret=false; }',
    'rc_uniform_publish': 'state.mode=0; out_ret=base;',
    'rc_displayed_tick': 'dst[base.len()..].fill(0);',
    'rc_splice_time': 'dst[..src.len()].copy_from_slice(src); out_ret=src.len() as u64;',
}


def instrument(work,binding):
    # Only the test rlib is instrumented. The K archive, benchmarks and
    # delivery rlib remain byte-identical to the compiler's output.
    def hooks(m):
        # A generated parameter (notably mode: &mut RcSampleMode)
        # must never be shadowed before its address is passed to the ABI.
        assert not re.search(r'\b(?:__rc_probe_mode|__RC_PROBE_MODE)\b',m[0])
        name=m[2]
        replace=''
        if name in replacements:
            replace='    if __rc_probe_mode==3 { eprintln!("REPLACED '+name+'"); '+replacements[name]+' }\n'
        return m[1]+'''
    static __RC_PROBE_MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    let __rc_probe_mode=*__RC_PROBE_MODE.get_or_init(||match std::env::var("RC_CHECK_CALL").as_deref(){
        Ok("trace")=>1,Ok("NAME")=>2,Ok("replace_NAME")=>3,_=>0
    });
    if __rc_probe_mode==2 {
        eprintln!("BYPASSED NAME");
        return Err(LaserError::Fail(0x5243));
    }
'''.replace('NAME',name)+m[3]+replace+'''
    if __rc_probe_mode==1 {
        std::thread_local!(static SEEN:std::cell::Cell<bool>=const{std::cell::Cell::new(false)});
        if !SEEN.replace(true){eprintln!("ENTERED NAME");}
    }
'''.replace('NAME',name)
    path=work/'witness.rs'
    text,n=re.subn(r'^(pub fn ((?:rc_|gmsh_)\w+)\([^\n]+\{\n)((?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;\n)',hooks,
                   binding.read_text(),flags=re.M)
    assert n and n==len(re.findall(r'^pub fn (?:rc_|gmsh_)',text,re.M))
    path.write_text(text)
    return path

def check(work,overlay,log,cache_exe,cache_case):
    witnesses={}
    observed=set()
    traces=[]
    # These are the original test binaries. No edits to the tests, even to
    # choose cases. Avoid a panic-expected witness for an early return.
    for filename in re.findall(r'Running (?:unittests src/lib.rs|tests/suite.rs|tests/screen_hud.rs) \((.*)\)',log):
        exe=Path(filename)
        if not exe.name.startswith(('exact_game_render_core-','suite-','screen_hud-')):continue
        cwd=overlay/'game'/('2d' if exe.name.startswith('screen_hud-') else 'render-core')
        def probe(tag,*args):
            p=subprocess.run([exe,*args,'--test-threads=1','--show-output'],cwd=cwd,
                env=dict(os.environ,RC_CHECK_CALL=tag),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            return p.returncode,p.stdout
        rc,trace=probe('trace')
        traces.append(trace)
        (work/'witness.log').write_text('\n'.join(traces))
        assert rc==0,trace[-1400:]
        if not exe.name.startswith('screen_hud-'):
            for name in replacements:
                if name=='rc_view_cached': continue
                if name.startswith(('rc_payload_', 'rc_slot_')) != exe.name.startswith('exact_game_render_core-'):
                    continue
                if name.startswith(('rc_payload_', 'rc_slot_')):
                    case='records::payload_run_tests::payload_runs_use_the_lowest_contiguous_space_and_free_whole'
                elif name.startswith(('rc_zero_', 'rc_emit_')):
                    case='zero_base::zero_base_rewrites_nonzero_instance_spans_with_256_byte_alignment'
                elif name in ('rc_view_begin','rc_view_pair','rc_view_motion'):
                    case='frame_buffers::synthetic_frame_contract'
                elif name=='rc_pipe_requests':
                    case='gpu::a_recorded_frame_replays_on_a_fresh_device_to_the_same_bytes'
                elif name=='rc_prepare_layout':
                    case='schedule2::three_passes_keep_each_named_targets_depth'
                elif name=='rc_present_level':
                    case='gpu::a_recorded_frame_replays_on_a_fresh_device_to_the_same_bytes'
                elif name=='rc_present_depth':
                    case='round3::retiring_one_views_target_visits_only_that_seat_and_keeps_shared_depth'
                elif name in ('rc_prepare_pose','rc_prepare_mirror'):
                    case='schedule2::three_passes_keep_each_named_targets_depth'
                elif name=='rc_lazy_take':
                    case='lazy_pipelines::a_drawn_lazy_pipeline_is_found_in_one_lookup_beside_unused_ones'
                elif name in ('rc_lazy_hint','rc_hint_order','rc_device_policy'):
                    case='lazy_pipelines::hints_are_ordered_and_leave_unused_handles_pending'
                elif name=='rc_pipe_select':
                    case='passes::pixel_clear_multisampled_color_only_pass_allocates_no_depth'
                elif name=='rc_sampling_release':
                    case='schedule2::retiring_a_view_destroys_its_named_sampler_inputs_and_msaa_attachments'
                elif name in ('rc_name_find','rc_sampling_equal'):
                    case='schedule2::redrawing_one_named_target_does_not_visit_its_peers'
                elif name=='rc_msaa_action':
                    case='schedule2::final_retirement_releases_a_multisampled_format_only_the_view_used'
                elif name in ('rc_msaa_seen','rc_msaa_target'):
                    case='schedule2::a_multisampled_frame_examines_its_own_acquisitions_whatever_the_views'
                elif name=='rc_device_retarget':
                    case='passes::the_first_pipeline_fixes_the_default_format'
                elif name.startswith('rc_deadline_') or name=='rc_hook_install':
                    case='producer_time::ticks_and_deadlines_reach_the_producer_and_report'
                else:
                    case='displayed_tick::displayed_tick_reaches_the_uniform_once_and_survives_rebuild'
                rc,fault=probe('replace_'+name,'--exact',case)
                (work/('replace-'+name+'.log')).write_text(fault)
                assert rc and 'REPLACED '+name in fault and 'test result: FAILED' in fault,name
        passed=set(re.findall(r'^test ([\w:]+) \.\.\. ok$',trace,re.M))
        cases={}
        for case,body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|\Z)',trace,re.M|re.S):
            if case not in passed:continue
            for entry in set(re.findall(r'ENTERED ((?:rc_|gmsh_)\w+)',body)):
                observed.add(entry)
                cases.setdefault(entry,[]).append(('ADAPTER:' in body,case))
        for name in sorted(cases):
            if name in witnesses:continue
            for _,case in sorted(cases[name]):
                rc,fault=probe(name,'--exact',case)
                if rc and 'BYPASSED '+name in fault and 'test result: FAILED' in fault:
                    witnesses[name]=case
                    (work/('skip-'+name+'.log')).write_text(fault)
                    break
    for name,mode,tag in [('trace','trace','ENTERED'),('skip','rc_view_cached','BYPASSED'),
                          ('replace','replace_rc_view_cached','REPLACED')]:
        p=subprocess.run([cache_exe,'--exact',cache_case,'--test-threads=1','--show-output'],
            cwd=overlay/'game/3d',env=dict(os.environ,RC_CHECK_CALL=mode),
            stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/(name+'-rc_view_cached.log')).write_text(p.stdout)
        assert tag+' rc_view_cached' in p.stdout and 'running 1 test' in p.stdout
        if name=='trace':
            assert p.returncode==0 and '1 passed' in p.stdout
        else:
            assert p.returncode and 'test result: FAILED' in p.stdout
    witnesses['rc_view_cached']=cache_case
    # Each code path below was once missed by an otherwise green suite.
    if (Path(__file__).parents[2]/'producer/oracle/prepare.py').is_file():
        assert 'rc_receipt_part' in witnesses and 'gmsh_limit' in witnesses, sorted(witnesses)
    expected=Path(__file__).with_name('required.tsv')
    if expected.exists():
        required={line.split()[0] for line in expected.read_text().splitlines()}
        assert not required-witnesses.keys(),sorted(required-witnesses.keys())
    assert replacements.keys() <= witnesses.keys()
    assert observed and not observed-witnesses.keys(),sorted(observed-witnesses.keys())
    (work/'witness.tsv').write_text(''.join(f'{name}\t{case}\n' for name,case in sorted(witnesses.items())))
    print('Rejected early returns through',len(witnesses),'K entries',flush=True)
    return witnesses
