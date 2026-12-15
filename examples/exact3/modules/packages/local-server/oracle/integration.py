from collections import defaultdict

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
            return m[0]+'\n    eprintln!("K_CALL '+m[1]+'");'
        traced=re.sub(r'pub fn (ls_\w+)\([^{}]*\) -> Result<[^{}]*\{(?:.*?LaserError::from_status\(st\)\?;)',mark,abi,flags=re.S)
        assert traced.count('K_CALL ')==abi.count('pub fn ls_')
        (work/'traced.rs').write_text(traced)
        for src in sorted((root/'oracle/adapter').glob('*.rs')):
            contents=src.read_text()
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
        log=run('cargo','test','--offline','--locked','-p',package,'--','--test-threads=2','--show-output',cwd=dest)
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
        return result
    try:
        install()
        for p in list((ref/'src').glob('*tests.rs'))+list((ref/'tests').glob('*.rs')):
            assert p.read_bytes()==(base/p.relative_to(ref)).read_bytes()
        results={name:tests(name) for name in [pkg,'exact-pkg-auth-session']}
        (root/'oracle/cases.tsv').write_text('package\ttest\tcompleted_calls\n'+''.join(
            name.replace(' ','\t')+'\t'+(' '.join(sorted(ops)) or '-')+'\n' for name,ops in sorted(calls.items())))
        # Negative control in the mirror only. Require an assertion
        # failure in this exact test, not a failed compilation.
        src=base/'src/callback.rs'
        original=src.read_text()
        needle='ls_authority(value.as_bytes(), port.into()).unwrap()'
        assert original.count(needle)==1
        src.write_text(original.replace(needle,'false'))
        name='callback_tests::the_host_header_must_name_this_loopback_listener'
        log=run('cargo','test','--offline','--locked','-p',pkg,'--lib',name,'--','--exact',cwd=dest,fail=True)
        assert name+' ... FAILED' in log and '1 failed' in log and 'refused' in log,log[-2000:]
        results['skipped_call_refused']=name
        return results
    finally:
        for p in (root/'oracle/adapter').glob('*.rs'):
            shutil.copyfile(ref/'src'/p.name,base/'src'/p.name)
        (base/'build.rs').unlink(missing_ok=True)
