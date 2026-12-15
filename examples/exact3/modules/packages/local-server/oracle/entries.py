"""Attribute completed K decisions to individual exported calls in the overlay."""
from collections import Counter

jni_case='ffi_tests::the_jni_entry_points_take_and_return_only_primitives'
# The original JNI test looks up both a live and an unknown id. Both take
# the lock. Early refusals of bind and destroy only require dispatch.
entry_paths={
    'nativeCreateSession': ['ls_ffi:0'],
    'nativeBindLoopback': ['ls_ffi:1','ls_jni'],
    'nativeListenerPort': ['ls_id_ok','ls_ffi:2','ls_guard','ls_lookup','ls_status','ls_jni'],
    'nativeCloseListener': ['ls_id_ok','ls_ffi:3','ls_guard','ls_status'],
    'nativeDestroySession': ['ls_ffi:4'],
    'exact_local_server_session_create': ['ls_ffi:0'],
    'exact_local_server_bind_loopback': ['ls_ffi:1'],
    'exact_local_server_close_listener': ['ls_ffi:3'],
    'exact_local_server_session_destroy': ['ls_ffi:4'],
}
entry_decl=r'pub (?:unsafe )?extern "(?:C|system)" fn (?:Java_\w+_)?(\w+)\([^{}]*\)[^{}]*\{'

def trace_entries(source):
    names=[]
    def mark(m):
        names.append(m[1])
        return m[0]+'\n    let _entry = crate::k::enter("'+m[1]+'");'
    source=re.sub(entry_decl,mark,source)
    assert sorted(names)==sorted(entry_paths),names
    return source

def check_entry(name,events):
    expected=entry_paths[name]
    path=[e for e in events if e in expected or e.startswith('ls_ffi:')]
    assert path==expected, f'{name}: expected {expected}, observed {events}'

def check_entries(log):
    observed=defaultdict(Counter)
    test=None
    for line in log.splitlines():
        if line.startswith('---- ') and line.endswith(' stdout ----'):
            test=line.split()[1]
        if not line.startswith('K_ENTRY '):
            continue
        _,name,*events=line.split()
        if name.startswith('native'):
            assert test==jni_case,(test,name)
        check_entry(name,events)
        observed[name][' '.join(events)]+=1
    assert set(observed)==set(entry_paths),('unobserved entries',entry_paths.keys()-observed.keys())
    for name,paths in observed.items():
        # Require the live path too, even for entries exercised on null handles.
        if 'bind' in name.lower():
            assert any('ls_guard' in p and 'ls_publish' in p for p in paths),name
        if 'destroy' in name.lower() or 'close' in name.lower():
            assert any('ls_guard' in p for p in paths),name
    # All three wake arguments share a binding. Count the actual operations.
    wake=Counter(re.findall(r'^K_WAKE (\d+)$',log,re.M))
    assert set(wake)=={'0','1','2'},('wake argument calls',wake)
    return dict(entries=dict(sorted(observed.items())),wake_arguments=dict(sorted(wake.items())))

def port_bypass(base):
    # A1: return the correct port/status in Rust. listener_addr can itself
    # reach ls_lookup. That call is not a substitute for the JNI decisions.
    ffi=base/'src/ffi.rs'
    original=ffi.read_text()
    start=original.index('\n',original.index('crate::k::enter("nativeListenerPort")'))
    end=original.index('\n}',start)
    body='''
    let Some(handle) = (unsafe { (h as *const ExactLocalServerHandle).as_ref() }) else {
        return -1;
    };
    u64::try_from(id).ok()
        .and_then(|key| handle.session.lock().unwrap().listener_addr(key))
        .map_or(-4, |addr| i32::from(addr.port()))'''
    try:
        ffi.write_text(original[:start]+body+original[end:])
        log=run('cargo','test','--offline','--locked','-p',pkg,'--lib','--','--exact',
                jni_case,'--show-output',cwd=mirror())
        (work/'port-bypass.log').write_text(log)
        assert 'test '+jni_case+' ... ok' in log,log[-1000:]
        assert 'K_ENTRY nativeListenerPort ' in log
        try:
            check_entries(log)
        except AssertionError as error:
            assert str(error).startswith('nativeListenerPort: expected'),error
            print('Rejected A1',error,flush=True)
            return str(error)
        raise AssertionError('accepted Rust-only nativeListenerPort')
    finally:
        ffi.write_text(original)
