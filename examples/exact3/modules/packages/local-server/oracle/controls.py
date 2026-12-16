"""Test each decision in isolation, after the real binding has completed."""
c_case='ffi_tests::the_c_abi_binds_closes_and_frees_one_session_through_its_slot'
tie='wake::tests::a_pending_wake_wins_over_a_ready_listener'
unix_pair='wake::unix_pair_sets_nonblocking'
tcp_byte='wake::tcp_pair_delivers_wake_byte'
port_scope='crate::k::in_entry("nativeListenerPort")'
# Suffixes distinguish call sites, branches and out parameters. In particular
# no port fault affects a bind or close in the same original JNI test.
wrong_answers={
    'ls_ffi.port': (jni_case, 'op == 2', 'out_ret = 4'),
    'ls_id_ok.port': (jni_case, port_scope, 'out_ret = false'),
    'ls_status.port': (jni_case, port_scope, 'out_ret = 4'),
    'ls_jni.port': (jni_case, port_scope, 'out_ret = 0'),
    'ls_lookup.port': (jni_case, port_scope, 'out_ret = 0'),
    'ls_id_ok.close': (jni_case, 'crate::k::in_entry("nativeCloseListener")', 'out_ret = false'),
    'ls_status.close': (jni_case, 'crate::k::in_entry("nativeCloseListener")', 'out_ret = 4'),
    'ls_jni.bind': (jni_case, 'crate::k::in_entry("nativeBindLoopback")', 'out_ret = 0'),
    'ls_ffi.bind': (c_case, 'op == 1', 'out_ret = 3'),
    'ls_ffi.close': (c_case, 'op == 3', 'out_ret = 4'),
    'ls_ffi.destroy': (c_case, 'op == 4 && live', 'out_ret = 0'),
    'ls_guard.poison': ('ffi::recovers_poisoned_session', 'poisoned', 'out_ret = command'),
    'ls_publish.status': (c_case, 'ok', 'out_ret = 3'),
    'ls_publish.id': (c_case, 'ok', 'record_words[0] = 0'),
    'ls_publish.port': (c_case, 'ok', 'record_words[1] = 0'),
    'ls_publish.family': (c_case, 'ok', 'record_words[2] = 0'),
    'ls_family.record': (c_case, 'crate::k::after_insert()', 'out_ret = 6'),
    'ls_backend.unix': (unix_pair, 'unix', 'out_ret = 0'),
    'ls_pair.unix': (unix_pair, '!tcp && phase == 1', 'out_ret = 0'),
    'ls_peer.connected': (tcp_byte, 'out_ret', 'out_ret = false'),
    'ls_signal.byte': (tcp_byte, 'phase == 0 && byte', 'out_ret = 2'),
    'ls_poll.tie': (tie, 'wake && listener', 'out_ret = 1'),
    'ls_wake_arg.timeout': (tie, 'op == 0', 'out_ret = 0'),
    'ls_wake_arg.byte': (tcp_byte, 'op == 1', 'out_ret = 2'),
    'ls_wake_arg.port': (tcp_byte, 'op == 2', 'out_ret = 1'),
    'ls_unavailable.reason': ('wake::unsupported_pair_reports_reason', 'true', 'out_ret = 0'),
}

# A5. Change only a refusal. Returning a different status avoids ever
# asking the C shim to dereference an invalid pointer.
for case,condition in {
    'null_handle': '!live',
    'null_record': 'live && !record_ok',
    'host_low': 'host < 0',
    'host_high': 'host > 255',
    'port_low': 'port < 0',
    'port_high': 'port > 65535',
    'host_code': 'host == 3',
    'jni_code': 'host == 255',
}.items():
    wrong_answers['ls_ffi.'+case]=('ffi::bind_refusals', 'op == 1 && '+condition, 'out_ret = 4')

# A6. Exercise each transition on the successful TCP path, including a
# mismatched peer and its retry. Phase 8 must finish instead of reaccepting.
tcp_retry='wake::tcp_retries_foreign_peer'
for phase in (0,2,3,4,5,6,7,8,10):
    condition=f'tcp && !failed && phase == {phase}'
    if phase==6:
        condition+=' && same'
    wrong_answers[f'ls_pair.tcp_{phase}']=(tcp_retry,condition,'out_ret = 6' if phase==8 else 'out_ret = 0')
wrong_answers['ls_pair.foreign']=(tcp_retry,'tcp && phase == 6 && !failed && !same','out_ret = 7')
wrong_answers['ls_pair.bind_error']=('wake::tcp_propagates_bind_error','tcp && phase == 2 && failed','out_ret = 2')

# A7. A ready wake descriptor bounds the retry after an injected EINTR.
for case,condition in [('eintr','interrupted'),('error','!interrupted')]:
    wrong_answers['ls_poll.'+case]=('wake::poll_retries_only_interruption','failed && '+condition,'out_ret = 1')

def control_source(traced):
    # Keep these probes out of the positive original suites. One process
    # gets exactly one fault selector, with the same binary for its baseline.
    required={'ls_lookup'}  # nativeListenerPort via session.listener_addr
    for module in ('ffi','wake'):
        required.update(re.findall(r'^pub fn (ls_\w+)',(root/(module+'.lsrk')).read_text(),re.M))
        required.update(re.findall(r'\b(ls_\w+)\(',(root/f'oracle/adapter/{module}.rs').read_text()))
    targets={key.split('.')[0] for key in wrong_answers}
    assert required==targets,required^targets
    for binding in sorted(targets):
        start=traced.index('pub fn '+binding+'(')
        end=traced.index('    Ok(out_ret)',start)
        assert '\n}' not in traced[start:end]
        code=''
        for key,(_,condition,change) in wrong_answers.items():
            if key.split('.')[0]==binding:
                code+=f'''    if std::env::var("LS_FAULT").as_deref() == Ok("{key}") && ({condition}) {{
        eprintln!("K_FAULT {key}");
        {change};
    }}
'''
        traced=traced[:end]+code+traced[end:]
    return traced+'''
fn in_entry(name: &str) -> bool {
    ENTRIES.with_borrow(|stack| stack.iter().any(|(entry, _)| *entry == name))
}
fn after_insert() -> bool {
    ENTRIES.with_borrow(|stack| stack.iter().any(|(_, events)| events.iter().any(|e| e == "ls_table")))
}
'''

exec((root/'oracle/branches.py').read_text())

def result_controls(base,dest):
    path=work/'traced.rs'
    path.write_text(branch_source(control_source(path.read_text())))
    for module in ('ffi','wake'):
        file=base/f'src/{module}.rs'
        source=file.read_text()
        if module=='ffi':
            # The isolated binary has Rust callers only. Catch a bad
            # command before an invalid drop or unwind across a C frame.
            source=source.replace('extern "C" ', '').replace('extern "system" ', '')
            source=source.replace('unsafe { drop(Box::from_raw(slot.replace(', 'assert!(live); unsafe { drop(Box::from_raw(slot.replace(')
            real='session.bind_loopback_at(LoopbackHost::from_code(h as u8).unwrap(), p as u16)'
            source=source.replace(real, """match BIND_COMPLETION.replace(0) {
                1 => Ok((19, "[::1]:9999".parse::<std::net::SocketAddr>().unwrap())),
                2 => Err(LocalServerError::NonLoopbackRefused("refused".into())),
                _ => """+real+""",
            }""")
            # Observe the entire record before JNI projects its ID.
            source=source.replace('    ls_jni(s as i32, r.listener_id', """
    if crate::k::decision_count()!=0 && s == Status::Ok {
        assert_ne!(r.port, 0);
        assert_eq!(r.family, if host == 1 { 6 } else { 4 });
    }
    ls_jni(s as i32, r.listener_id""")
        if module=='wake':
            # Compile the actual fallback under another name on Unix. Observe
            # arguments at the OS boundary even when poll would return at once.
            cfg='#[cfg(not(any(unix, windows)))]\npub fn pair('
            source=source.replace(cfg,'fn unsupported_pair(',1)
            source=source.replace('.accept().map(','.audit_accept().map(',1)
            source=source.replace('TcpListener::bind((', 'audit_bind((',1)
            source=source.replace('libc::poll(', 'audit_poll(',1)
            source=source.replace('io::Error::last_os_error()', 'audit_last_error()',1)
            source=source.replace('#[cfg(windows)]\npub fn pair(listener: &TcpListener) -> io::Result<(WakeSender, WakeReceiver)>',
                                  'fn windows_pair(listener: &TcpListener) -> io::Result<(WakeSender<TcpStream>, WakeReceiver<TcpStream>)>')
            source=source.replace('#[cfg(not(any(unix, windows)))]\nimpl<S> WakeReceiver<S>', 'impl<S> WakeReceiver<S>')
            source=source.replace('pub fn wait(&self, _listener:', 'fn unsupported_wait(&self, _listener:')
            # Fail a requested OS operation once, before it has any effects.
            source=source.replace('match phase {\n            1 => err =', '''match phase {
            1 | 8 if fail_phase(phase) => err = Some(io::ErrorKind::PermissionDenied.into()),
            1 => err =''',1)
            source=source.replace('err = match phase {', '''err = match phase {
            2..=8 if fail_phase(phase) => Err(io::ErrorKind::PermissionDenied.into()),''',1)
        file.write_text(source+'\n'+(root/f'oracle/{module}_controls.rs').read_text())

    build=run('cargo','test','--offline','--locked','-p',pkg,'--lib','--no-run',
              '--message-format=json',cwd=dest)
    binaries=[]
    for line in build.splitlines():
        if line.startswith('{'):
            row=json.loads(line)
            if row.get('reason')=='compiler-artifact' and row.get('executable') and row['profile']['test']:
                binaries.append(row['executable'])
    assert len(binaries)==1,build[-1400:]
    ignored=[]
    def exercise(name,key=None):
        tag=key or 'baseline-'+name.split('::')[-1]
        invocation=dict(env)
        invocation.pop('LS_FAULT',None)
        if key:
            invocation['LS_FAULT']=key
        args=[binaries[0],name,'--exact','--show-output','--test-threads=1']
        commands.append((f'LS_FAULT={key} ' if key else '')+'$CONTROL_BINARY '+' '.join(args[1:]))
        result=subprocess.run(args,cwd=base,env=invocation,stdin=subprocess.DEVNULL,
                              stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=60)
        log=result.stdout
        (work/(tag+'.log')).write_text(log)
        if key:
            assert f'K_FAULT {key}\n' in log,(key,'fault never reached',log[-700:])
            if result.returncode==0 and f'test {name} ... ok' in log:
                ignored.append((key,name))
            else:
                assert result.returncode==101 and f'test {name} ... FAILED' in log,(key,log[-700:])
        else:
            assert result.returncode==0 and f'test {name} ... ok' in log,(name,log[-700:])
        return log
    positives={test:exercise(test) for test in sorted({v[0] for v in wrong_answers.values()})}
    results={}
    for key,(name,_,_) in wrong_answers.items():
        assert 'K_CALL '+key.split('.')[0]+'\n' in positives[name],key
        exercise(name,key)
        results[key]=name
    assert not ignored,('wrong K answers ignored',ignored)
    branches={}
    for name in ['wake::wake_branches','wake::wake_failures','ffi::ffi_branches','ffi::ffi_completions']:
        log=exercise(name)
        events=re.findall(r'^K_BRANCH (.+)$',log,re.M)
        assert events and len(set(events))==len(events),name
        module,case=name.split('::')
        expected=json.loads((root/f'oracle/{module}_branches.json').read_text())
        assert events==expected[case],('adapter decision path changed',name,events)
        branches[name]=events
    print('Branch substitutions', {k:len(v) for k,v in branches.items()},flush=True)
    print('Rejected',len(results),'isolated result faults',flush=True)
    return results,branches
