from collections import defaultdict
exec((root/'oracle/entries.py').read_text())
exec((root/'oracle/controls.py').read_text())

exec((root/'oracle/ffi_batch.py').read_text())

def integrate():
    dest=mirror()
    rel=Path('modules/packages/local-server')
    base=dest/rel
    ref=tree/rel
    calls=defaultdict(set)
    def install():
        # Observe completed calls in the generated binding. The test
        # harness captures these writes, including those on child threads.
        abi=(work/'abi/local.rs').read_text()
        def mark(m):
            name=m[1]
            event='\n    eprintln!("K_CALL '+name+'");'
            if name=='ls_wake_arg':
                event+='\n    eprintln!("K_WAKE {op}");'
            op='Some(op)' if name=='ls_ffi' else 'None'
            return m[0]+event+'\n    crate::k::completed("'+name+'", '+op+');'
        traced=re.sub(r'pub fn (ls_\w+)\([^{}]*\) -> Result<[^{}]*\{(?:.*?LaserError::from_status\(st\)\?;)',mark,abi,flags=re.S)
        assert traced.count('K_CALL ')==abi.count('pub fn ls_')
        (work/'traced.rs').write_text(traced+'\n'+(root/'oracle/entry_trace.rs').read_text())
        shutil.copyfile(root/'oracle/stream.rs',base/'src/stream.inc')
        for src in sorted((root/'oracle/adapter').glob('*.rs')):
            contents=src.read_text()
            if src.name=='ffi.rs':
                contents=trace_entries(contents)
            if src.name=='wake.rs':
                original=(ref/'src/wake.rs').read_text()
                contents+='\n'+original[original.index('#[cfg(all(test,'):]
            (base/'src'/src.name).write_text(contents)
        (base/'build.rs').write_text(f'''fn main(){{
        println!("cargo:rustc-link-search=native={work}");
        println!("cargo:rustc-link-lib=static=local");
        println!("cargo:rustc-env=K_BINDINGS={work}/traced.rs");
        println!("cargo:rerun-if-changed={work}/liblocal.a");
        }}''')
    def exhaustion_children(log):
        import resource
        def limit():
            resource.setrlimit(resource.RLIMIT_NOFILE,(256,256))
        binary=re.search(r'Running tests/no_descriptor_left.rs \((.+)\)',log)[1]
        binary=dest/binary
        for name in ('a_tcp_pair_wake_stops_with_no_descriptor_left','idle_shutdown_returns_with_no_descriptor_left'):
            commands.append('EXACT_LOCAL_SERVER_EXHAUSTED_CHILD=1 (RLIMIT_NOFILE 256) no_descriptor_left '+name+' --exact --nocapture --test-threads=1')
            r=subprocess.run([binary,name,'--exact','--nocapture','--test-threads=1'],
                env=dict(env,EXACT_LOCAL_SERVER_EXHAUSTED_CHILD='1'),cwd=base,
                preexec_fn=limit,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=8)
            assert r.returncode==0 and 'stopped in' in r.stdout,r.stdout[-1000:]
            captured=set(re.findall(r'K_CALL (ls_\w+)',r.stdout))
            assert {'ls_pair','ls_signal','ls_poll'}<=captured,captured
            calls[pkg+' '+name].update(captured)

    def tests(package):
        log=run('cargo','test','--offline','--locked','-p',package,'--','--test-threads=1','--show-output',cwd=dest)
        (work/(package+'.log')).write_text(log)
        counts=re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',log)
        assert counts and int(counts[0][0])>0
        passed=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
        for name in passed:
            calls[package+' '+name]
        current=None
        for line in log.splitlines():
            if line.startswith('---- ') and line.endswith(' stdout ----'):
                current=package+' '+line.split()[1]
            elif current and line.startswith('K_CALL '):
                calls[current].add(line.split()[1])
        if package==pkg:
            attribution=check_entries(log)
        if package==pkg and os.name=='posix':
            exhaustion_children(log)
        # These tests deliberately execute only the broken alternative.
        controls={
            'callback_tests::seeded_any_host_accepted_fails_the_host_check',
            'callback_tests::seeded_last_value_wins_fails_the_duplicate_check',
            'callback_tests::seeded_per_read_timeout_lets_a_trickling_client_hold_the_reader',
            'callback_tests::seeded_polling_accept_loop_fails_the_cost_law',
            'seeded_connecting_wake_hangs_with_no_descriptor_left',
        }
        for name in passed:
            seen=calls[package+' '+name]
            if package==pkg and name not in controls:
                assert seen,'no K call in '+name
            if package!=pkg and name.startswith('tests::loopback_'):
                assert {'ls_bind','ls_read','ls_head','ls_response'}<=seen,(name,seen)
        result=dict(passed=sum(int(x) for x,y in counts),ignored=sum(int(y) for x,y in counts))
        result['with_captured_calls']=sum(bool(calls[package+' '+name]) for name in passed)
        assert len(passed)==result['passed'] and result['with_captured_calls']>0
        print(package,result,flush=True)
        if package==pkg:
            result.update(attribution)
        return result
    try:
        stats=reference_batch(base,dest,ref)
        wrapped=limits(False)
        install()
        generated=adapter_batch(base,dest,stats)
        install()
        for p in list((ref/'src').glob('*tests.rs'))+list((ref/'tests').glob('*.rs')):
            assert p.read_bytes()==(base/p.relative_to(ref)).read_bytes()
        results={name:tests(name) for name in [pkg,'exact-pkg-auth-session']}
        results['generated_abi']=generated
        (work/'cases.tsv').write_text('package\ttest\tcompleted_calls\n'+''.join(
            name.replace(' ','\t')+'\t'+(' '.join(sorted(ops)) or '-')+'\n' for name,ops in sorted(calls.items())))
        # The unsupported host branch and door failure text are private
        # replays. ls_header is also called internally and in the generator.
        exports=set(re.findall(r'pub fn (ls_\w+)',(work/'abi/local.rs').read_text()))
        seen=set().union(*(v for k,v in calls.items() if k.startswith(pkg+' ')))
        other={'ls_unavailable','ls_refusal','ls_header'}
        missing=exports-seen
        assert missing<=other,('unobserved K bindings',sorted(missing-other))
        results['bindings']=dict(observed=sorted(seen),unobserved=sorted(missing))
        boundary=limits()
        assert (root/'oracle/vectors.txt').read_text().endswith(boundary)
        results['reducer_limit_cases']=len(boundary.splitlines())
        assert limits(False)==wrapped
        assert len(wrapped.splitlines())==len(boundary.splitlines())
        results['wrapping_limit_cases']=len(wrapped.splitlines())
        results['wrapping_limits']=wrapped.splitlines()
        results['rust_only_port_refused']=port_bypass(base)
        # A bypass at one K binding per source module. Execute the five
        # original tests in a second build of the disposable mirror only.
        faults={
            'ls_authority':('false','callback_tests::the_host_header_must_name_this_loopback_listener'),
            'ls_pipe':('0','tests::seeded_non_loopback_bind_and_bad_pipe_names_are_refused'),
            'ls_jni':('0','ffi_tests::the_jni_entry_points_take_and_return_only_primitives'),
            'ls_poll':('1','wake::tests::a_pending_wake_wins_over_a_ready_listener'),
            'ls_admit':('true','host_tests::a_queued_bind_runs_only_when_the_holder_releases_its_lease'),
        }
        clean=(work/'traced.rs').read_text()
        traced=clean
        tests=[]
        for binding,(value,name) in faults.items():
            assert binding in calls[pkg+' '+name],(binding,name)
            pattern=r'(pub fn '+binding+r'\([^{}]*\) -> Result<[^{}]*\{).*?\n}'
            traced,n=re.subn(pattern,lambda m:m[1]+'\n    Ok('+value+')\n}',traced,flags=re.S)
            assert n==1,binding
            tests.append(name)
        (work/'traced.rs').write_text(traced)
        # Force Cargo to rebuild even if its input timestamps are coarse.
        with (base/'src/lib.rs').open('a') as f:
            f.write('\n// K binding bypass test.\n')
        log=run('cargo','test','--offline','--locked','-p',pkg,'--lib','--','--exact',
                '--test-threads=1',*tests,cwd=dest,fail=True)
        (work/'bypass.log').write_text(log)
        failed=re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M)
        assert sorted(failed)==sorted(tests) and 'refused' in log,log[-2000:]
        results['skipped_call_refused']={fn:name for fn,(_,name) in faults.items()}
        (work/'traced.rs').write_text(clean)
        results['wrong_answers_refused'],results['branch_substitutions']=result_controls(base,dest)
        return results
    finally:
        (base/'src/stream.inc').unlink(missing_ok=True)
        for p in (root/'oracle/adapter').glob('*.rs'):
            shutil.copyfile(ref/'src'/p.name,base/'src'/p.name)
        (base/'build.rs').unlink(missing_ok=True)
