"""Check that changing a successful K result changes an installed adapter outcome."""
import os, re, subprocess, tempfile

# Use the actual entry and fixture for each challenge. Numbers are deliberately
# wrong replies to a successful call. Never change a raw pointer or its length.
TIMER='presentation::timer_tests::'
PRESS=TIMER+'a_press_arriving_after_a_due_timer_runs_after_it'
TEXT=TIMER+'a_refused_press_keeps_the_text_posted_behind_it'
RANGE=TIMER+'a_launch_clock_past_the_clock_range_refuses_the_open'
STALE='startup_tests::a_stale_registry_refuses_before_leasing_the_notebook_partition'
OPEN='presentation::ao_samples_deadline'
HOST='attempt::ao_samples_host'
PRODUCT='ao_samples_product'
WALL='clock::ao_samples_wall'
VIEW='presentation::ao_samples_view'
STORE='directory::ao_samples_directory'
ATTEMPT='attempt::ao_samples_attempt'

# For an output slice, corrupt the payload after the successful fill.
PROBES={
 'ao_remaining':('attempt::ao_samples_remaining','out_ret ^= 1'),
 'ao_message':(ATTEMPT,'if dst.len()>1 {dst[0]=33}'),
 'ao_retry':(ATTEMPT,'out_ret=(out_ret+1)%3'),
 'ao_window':('attempt::ao_samples_path','if !src.is_empty() {out_ret=0}'),
 'ao_path':('attempt::ao_samples_path','if !dst.is_empty() {dst[0]=33}'),
 'ao_signal':(HOST,'if release {out_ret=99}'),
 'ao_attempt':(HOST,'out_ret=99'),
 'ao_access':(HOST,'out_ret=99'),
 'ao_begin':(HOST,'out_ret=99'),
 'ao_directory':(STORE,'out_ret=99'),
 'ao_directory_result':(STORE,'out_ret=99'),
 'ao_collection':('collection::ao_samples_collection','out_ret=99'),
 'ao_entry':(OPEN,'out_ret=0'),
 'ao_partition':(PRODUCT,'out_ret ^= 1'),
 'ao_diagnostic':('clock::ao_samples_errors','if !dst.is_empty() {dst[0]=33}'),
 'ao_boot':('clock::ao_samples','out_ret=0'),
 'ao_bracket':(WALL,'out_ret=false'),
 'ao_time':(WALL,'out_ret=3'),
 'ao_zone':(WALL,'out_ret+=1.0'),
 'ao_wall':(WALL,'out_ret+=1.0'),
 'ao_live':('clock::ao_samples_errors','out_ret=42.0'),
 'ao_offset':(RANGE,'out_ret=0.0'),
 'ao_open':(RANGE,'out_ret=0'),
 'ao_lend':(OPEN,'out_ret=99'),
 'ao_bind':('ao_samples_binding','out_ret ^= 1'),
 'ao_account':('startup_tests::apple_admits_account_envelopes_with_the_generated_reader_and_order_links','out_ret=99'),
 'ao_product':('ao_samples_binding','out_ret=99'),
 'ao_register':(PRODUCT,'fields[2] ^= 1'),
 'ao_scan':(STALE,'out_ret=0'),
 'ao_check_links':(STALE,'out_ret=0'),
 'ao_start':(PRODUCT,'out_ret=false'),
 'ao_style':(OPEN,'out_ret=99'),
 'ao_draw':(TEXT,'out_ret=false'),
 'ao_accept':(PRESS,'out_ret=false'),
 'ao_session':('presentation::identifier_tests::the_certified_session_reads_identifiers_at_the_viewport_it_opens_with','out_ret=0'),
 'ao_read':(VIEW,'if !bytes.is_empty() {out_ret=0}'),
 'ao_scheme':(VIEW,'out_ret=false'),
 'ao_base':(OPEN,'out_ret+=1234.0'),
 'ao_elapsed':(PRESS,'out_ret=1000000.0'),
 'ao_leeway':(OPEN,'out_ret+=1234.0'),
 'ao_deadline':(OPEN,'out_ret+=1234.0'),
 'ao_route':(OPEN,'out_ret=0'),
 'ao_arrive':(PRESS,'out_ret=3'),
 'ao_due':(PRESS,'out_ret=false'),
 'ao_drain':(PRESS,'out_ret=5'),
 'ao_view':(OPEN,'out_ret=3'),
 'ea_location_of':(VIEW,'out_ret=0'),
 'ea_scroll':(VIEW,'header[6] ^= 1'),

 'apple_links_diagnostic':(STALE,'dst.fill(33)'),
 'queue_note':(RANGE,'return Ok(false)'),
 'queue_checkpoint':(TEXT,'return Ok(false)'),
 'queue_error_size':(RANGE,'return Ok(0)'),
 'queue_read_error':(RANGE,'return Ok(false)'),
 'queue_base':(OPEN,'return Ok(0)'),
 'queue_calibrate':(OPEN,'return Ok(false)'),
 'queue_push':(OPEN,'return Ok(false)'),
 'queue_pop':(PRESS,'return Ok(false)'),
 'queue_held':(TEXT,'return Ok(false)'),
 'queue_size':(TEXT,'return Ok(0)'),
 'queue_count':(OPEN,'return Ok(0)'),
 'queue_cancel':(TEXT,'return Ok(false)'),
}
NATIVE={
 'ao_dialog':('presentation::dialog_delivery','out_ret=0'),
 'ao_native':(OPEN,'out_ret=false'),
 'ao_image':(OPEN,'out_ret=false'),
 'ao_images':(OPEN,'out_ret=2'),
}

# Each clock consumer is perturbed separately, even when two sites share
# the same binding, function or test. Keep the original binding probes too.
WALL_LAUNCH='ao_samples_wall_launch'
FALLBACK='startup_tests::fallback_wall_sample_excludes_the_pause_since_elapsed_start'
SITES={
    'ao_live.open_wall':(WALL_LAUNCH,'out_ret+=17.0'),
    'ao_live.open_clocked':(FALLBACK,'out_ret+=17.0'),
    'ao_live.open_live':(FALLBACK,'out_ret+=17.0'),
    'ao_live.boot_clock':('clock::ao_samples_errors','out_ret=42.0'),
    'ao_open.open_wall.entry':(WALL_LAUNCH,'out_ret=0'),
    'ao_open.open_wall.sample':(WALL_LAUNCH,'out_ret=0'),
    'ao_open.open_clocked.sample':(FALLBACK,'out_ret=0'),
    'ao_open.open_live.entry':(FALLBACK,'out_ret=0'),
    'ao_offset.open_wall':(WALL_LAUNCH,'out_ret+=17.0'),
    'ao_offset.open_live':(RANGE,'out_ret=0.0'),
}

def clock_sites(source):
    found={}
    for number,line in enumerate(source.splitlines(),1):
        fn=re.match(r'^(?:pub\(super\) )?fn (\w+)',line)
        if fn: caller=fn[1]
        for symbol in re.findall(r'\b(ao_live|ao_open|ao_offset)\(',line):
            key=symbol+'.'+caller
            if symbol=='ao_open':
                key+='.entry' if 'engine.is_open()' in line else '.sample'
            assert key not in found,key
            found[key]=number
    assert set(found)==set(SITES),set(found)^set(SITES)
    return found

def site_injections(symbol,sites):
    for key,number in sites.items():
        if key.startswith(symbol+'.'):
            change=SITES[key][1]
            yield (f'#[cfg(test)] if std::panic::Location::caller().line()=={number} '
                   f'&& std::panic::Location::caller().file().ends_with("/clock.rs") '
                   f'&& crate::challenge("{key}") {{ {change}; }}')

def inject(symbol):
    case,change={**PROBES,**NATIVE}.get(symbol,(None,None))
    if not case: return ''
    return f'#[cfg(test)] if crate::challenge("{symbol}") {{ {change}; }}'

# Bound panics at the faulted child. In particular an assertion inside a C
# entry must never unwind through that entry or produce a machine crash log.
HOOK=r'''
#[cfg(test)]
fn challenge(symbol: &str) -> bool {
    if std::env::var("AO_FAULT").as_deref()!=Ok(symbol) {return false}
    static ONCE: std::sync::Once=std::sync::Once::new();
    ONCE.call_once(|| {
        eprintln!("perturbed {symbol}");
        std::panic::set_hook(Box::new(|info| {
            eprintln!("consumer rejected: {info}");
            std::process::exit(86);
        }));
    });
    true
}
'''

def exercise(tree,work,exe,report,native=False):
    outcomes=report.setdefault('answer_controls',{})
    cases=NATIVE if native else {**PROBES, **SITES}
    clean={}
    missed=[]
    for symbol,(case,_) in cases.items():
        if symbol=='ao_draw' and os.uname().sysname=='Linux':
            report['draw_control']='Linux stock fixture uses draw_key directly'
            continue
        args=[exe,'--exact',case,'--nocapture','--test-threads=1']
        def child(**extra):
            with tempfile.TemporaryDirectory(dir=work) as d:
                return subprocess.run(args,cwd=tree,capture_output=True,text=True,timeout=45,
                         env=dict(os.environ,TZ='UTC-2',TMPDIR=d,**extra))
        if case not in clean:
            baseline=child()
            assert baseline.returncode==0 and '1 passed' in baseline.stdout,(case,baseline.stderr[-500:])
            clean[case]=re.findall(r'AO (.+)',baseline.stdout)
        fault=child(AO_FAULT=symbol)
        if 'perturbed '+symbol not in fault.stderr:
            reason='not reached'
        elif fault.returncode==86 and 'consumer rejected:' in fault.stderr:
            reason='consumer rejected'
        elif fault.returncode==0 and re.findall(r'AO (.+)',fault.stdout)!=clean[case]:
            reason='observation changed'
        else:
            reason='unconfirmed'
        print(symbol,case,reason,flush=True)
        if reason in ('unconfirmed','not reached'):
            missed.append((symbol,reason,fault.returncode,fault.stderr[-300:]))
        outcomes[symbol]=dict(case=case,result=reason,exit=fault.returncode)
    assert not missed,missed
