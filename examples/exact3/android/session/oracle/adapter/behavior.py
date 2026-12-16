"""Exercise changed K answers through the real test binaries, after linking."""
import json,os
from pathlib import Path

UNIT='exact_android_session'
CHART='seeded_android_chart_scrub_is_logarithmic_with_zero_engine_wakes'
# Source, test target, unmodified Rust assertion, replacement after the K return.
FAULTS={
    'and_boot':('boot.rs',UNIT,'session::tests::binary_back_returns_to_the_previous_route','out_ret=false;'),
    'and_pair':('delivery.rs','delivery_ibex','android_delivery_swaps_app_ibc_on_ota_and_reopens_embedded_on_rollback','out_ret=1;'),
    'and_haptic':('gestures.rs',UNIT,'gestures::tests::seeded_android_hybrid_slop_scroll_and_haptics','out_ret=99;'),
    'and_handle':('handles.rs',UNIT,'jni::tests::shell_checks_kind_and_keeps_a_closed_address','out_ret=false;'),
    'and_signed':('jni/delivery_entries.rs',UNIT,'jni::tests::delivery_shell_enforces_kind_and_close_isolation','out_ret=false;'),
    'and_range':('ranges.rs',UNIT,'session::tests::every_generated_side_table_exposes_its_native_byte_length',
                 'if array==9 { out_ret+=count; }'),
    'and_draw':('runtime_vector.rs','runtime_vector',CHART,'out_ret=0;'),
    'and_nearer':('runtime_vector.rs','runtime_vector',CHART,'out_ret=0;'),
    'and_targets':('runtime_vector.rs','runtime_vector',CHART,'out_ret=0;'),
    'and_control_head':('session.rs',UNIT,'jni::tests::packed_control_record_carries_optional_ticket_and_ordered_notices',
                        'if !dst.is_empty() { dst[0]^=1; }'),
}
KEY='ANDROID_SESSION_TEST_FAULT'

def inject(name):
    if name not in FAULTS:return ''
    return f'''
    if std::env::var("{KEY}").as_deref()==Ok("{name}") {{
        println!("changed K result {name}");
        {FAULTS[name][-1]}
    }}'''

def check(run,tree):
    assert {'src/'+f[0] for f in FAULTS.values()}==set(json.loads(Path('oracle/runtime.json').read_text()))
    data=run('cargo','test','--offline','--locked','-p','exact-android-session','--all-features',
             '--no-run','--message-format=json',cwd=tree)
    targets={r['target']['name']:r['executable'] for r in map(json.loads,data.splitlines())
             if r.get('executable') and r.get('profile',{}).get('test')}
    refused={}
    for name,(path,target,case,_) in FAULTS.items():
        def test():
            return run(targets[target],'--exact',case,'--nocapture','--test-threads=1',
                       cwd=tree/'android/session',suite_run=True)
        control=test()
        assert 'test result: ok. 1 passed' in control and 'changed K result' not in control,(name,control)
        os.environ[KEY]=name
        try:
            output=test()
        finally:
            os.environ.pop(KEY)
        assert 'changed K result '+name in output and 'test result: FAILED. 0 passed; 1 failed' in output,(name,output)
        refused[name]=dict(source=path,test=case)
    return refused
