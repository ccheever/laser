# Generate a substitution point after every direct adapter call to K.
# Keep all earlier per-result tests independent. Only sweep() activates
# these alternatives. Bindings used internally in other modules are excluded.
def branch_source(traced):
    edits={
        'ls_ffi': ('op,live,record_ok,id_ok,out_ret', 'if op==4 && !live {-5} else if out_ret==5 {3} else {5}'),
        'ls_guard': ('command,poisoned', 'if poisoned {command} else {-6}'),
        'ls_id_ok': ('out_ret','!out_ret'),
        'ls_status': ('ok', '3'),
        'ls_jni': ('status','0'),
        'ls_family': ('code','0'),
        'ls_publish': ('ok,refused','4'),
        'ls_backend': ('unix,windows', '0'),
        'ls_pair': ('phase,tcp,failed,same', 'if out_ret==9 {0} else {9}'),
        'ls_peer': ('out_ret', '!out_ret'),
        'ls_wake_arg': ('op', 'out_ret+1'),
        'ls_signal': ('phase,byte', 'if out_ret==0 {2} else {0}'),
        'ls_poll': ('failed,interrupted,windows,listener,wake','if out_ret==1 {2} else {1}'),
        'ls_unavailable': ('out_ret', '0'),
    }
    direct=set()
    for module in ('wake','ffi'):
        direct.update(re.findall(r'\b(ls_\w+)\(',(root/f'oracle/adapter/{module}.rs').read_text()))
    assert direct==edits.keys(),direct^edits.keys()
    for fn,(args,change) in edits.items():
        start=traced.index('pub fn '+fn+'(')
        end=traced.index('    Ok(out_ret)',start)
        label=fn+':'+','.join('{'+x+'}' for x in args.split(','))
        code=f'''    let file=std::panic::Location::caller().file();
    if (file.ends_with("/wake.rs") || file.ends_with("/ffi.rs")) && crate::k::replace_decision(format!("{label}")) {{
        out_ret={change};
    }}
'''
        if fn=='ls_publish':
            code+='''    if file.ends_with("/ffi.rs") && ok {
        for i in 0..3 {
            if crate::k::replace_decision(format!("record:{i}")) { record_words[i]=0; }
        }
    }
'''
        traced=traced[:start]+'#[track_caller]\n'+traced[start:end]+code+traced[end:]
    return traced+(root/'oracle/branches.rs').read_text()
