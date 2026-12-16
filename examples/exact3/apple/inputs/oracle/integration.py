"""Compile a scratch input module against the very dependencies Cargo resolved.

The new Cargo directory layout puts dependencies in distinct -L directories.
Use the artifact list for both original and mixed builds. The selected dependent
has a unit suite in images/src/lib.rs, compiled by the vectors package.
"""
from pathlib import Path
import os, re, sys, tempfile
from adapter.install import install
from linked import libraries
from worker_link import compile_worker, counted_library, observer

def extern(libs, names):
    result=[]
    for name in names.split():
        parts=name.split('=')
        result.extend(['--extern',parts[0]+'='+libs[parts[-1]]])
    return result

def totals(output):
    results=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',output)
    assert results,output[-500:]
    tests=re.findall(r'^test (.+?) \.\.\. (ok|ignored)',output,re.M)
    return dict(passed=sum(int(n) for n,_ in results),ignored=sum(int(n) for _,n in results),tests=tests)

def baseline(run,tree,pkg):
    result=totals(run('cargo','test','--offline','--locked','-p',pkg,cwd=tree))
    assert result['passed']>0
    return result

def calls(directory):
    hits={}
    for path in Path(directory).iterdir():
        thread,names=path.read_text().splitlines()
        hits.setdefault(thread,set()).update(names.split())
    return {key:sorted(value) for key,value in sorted(hits.items())}

def compare_tokens(run,root,flags,libs,library):
    # The worker may coalesce the tap and timer. Compare the public Rust
    # and mixed ABI directly as well, in a trace separate from libtest.
    with tempfile.TemporaryDirectory(dir=root) as log:
        for path in (libs['exact_apple_inputs'],str(library)):
            exe=root/'identity'
            run('rustc','--edition=2021','oracle/same.rs',*flags,'-L',root,
                '--extern','exact_apple_inputs='+path,'--extern','exact_engine_api='+libs['exact_engine_api'],
                '-o',exe)
            if path!=str(library):
                expected=run(exe).splitlines()
            else:
                previous=os.environ.get('INPUTS_CALL_LOG')
                os.environ['INPUTS_CALL_LOG']=log
                try: actual=run(exe).splitlines()
                finally:
                    if previous is None: del os.environ['INPUTS_CALL_LOG']
                    else: os.environ['INPUTS_CALL_LOG']=previous
        assert expected==actual and set(expected)=={'true','false'},(expected,actual)
        observed=calls(log)
        assert any('ai_same_arm' in f for f in observed.values()),observed
        return dict(results=actual,calls=observed)

def check_calls(pkg,tests,hits,identity):
    active={t.removesuffix(' - should panic') for t,status in tests if status=='ok'}
    direct=active.intersection(hits)
    if pkg=='exact-apple-inputs':
        # These two tests construct Loaded directly. Neither calls this crate.
        bypass={'tests::suspension_carrier::'+prefix+'_keeps_a_suspended_reply_until_resume'
                for prefix in ('transport','captured_carrier')}
        assert active-direct==active.intersection(bypass),sorted(active-direct)
        required=set(Path('oracle/required-calls').read_text().split())
        seen={fn for names in hits.values() for fn in names}
        if any('ai_same_arm' in f for f in identity['calls'].values()):
            seen.add('ai_same_arm')
        assert not required-seen,sorted(required-seen)
        url='worker::worker_tests::carrier_open_kept_strips_per_app_url_scheme'
        assert 'ai_location' in hits[url],hits[url]
    else:
        assert direct,'no dependent test called the input library'
        assert any('ai_session' in names for names in hits.values()),hits
    return len(direct)

def integrated(run,tree,root):
    src=install(tree,root)
    env=os.environ
    env['RUST_TEST_THREADS']='2'
    stock={}
    mixed={}
    hits={}
    fail_case='the_leeway_is_a_tenth_of_the_wait_or_the_declared_tolerance'
    inputs='exact-apple-inputs'
    vectors='exact-apple-vectors'
    direct='exact_apple_session exact_engine_api exact_engine_worker exact_loader exact_scene serde_json'
    dev='contract exact_core_engine exact_plan'
    for pkg in [inputs,vectors]:
        stock[pkg]=baseline(run,tree,pkg)
        flags,libs=libraries(run,tree,pkg)
        log=tempfile.TemporaryDirectory(dir=root)
        env['INPUTS_CALL_LOG']=log.name
        args=['rustc','--edition=2021','--crate-name','exact_apple_inputs','--cfg','feature="captured-carrier"',
              *flags,'-L',root,'-l','static=inputs','-l','static=fixture',*extern(libs,direct),src/'lib.rs']
        env['CARGO_MANIFEST_DIR']=str(tree/'apple/inputs')
        if pkg==inputs:
            mac=' exact_engine_cost libc' if sys.platform=='darwin' else ''
            command=[*args,'--test',*extern(libs,dev+mac),'-o',root/'input_tests']
            run(*command)
            mixed[pkg]=totals(run(root/'input_tests',cwd=tree/'apple/inputs'))
            assert any('ai_arm' in v for v in calls(log.name).values())
            env['INPUTS_FAIL_ARM']='1'
            del env['INPUTS_CALL_LOG']
            try:
                run(root/'input_tests',fail_case,cwd=tree/'apple/inputs',expect_failure=fail_case+' ... FAILED')
            finally:
                del env['INPUTS_FAIL_ARM']
                env['INPUTS_CALL_LOG']=log.name
            worker=compile_worker(run,tree,root,flags,libs)
            both=[('exact_engine_worker='+worker if str(v).startswith('exact_engine_worker=') else v)
                  for v in command]
            counted_library(root,run)
            both[both.index('static=fixture')]='static=observed'
            both[-1]=root/'worker_input_tests'
            run(*both)
            with tempfile.TemporaryDirectory(dir=root) as ops:
                env['EW_CALLS']=ops
                del env['INPUTS_CALL_LOG']
                try:
                    combined=totals(run(both[-1],cwd=tree/'apple/inputs'))
                finally:
                    del env['EW_CALLS']
                    env['INPUTS_CALL_LOG']=log.name
                opcodes=observer().read(root,Path(ops).name)
            assert {0,18,37,38,40}<=set(opcodes),opcodes
            assert sorted(combined.pop('tests'))==sorted(mixed[pkg]['tests'])
            assert combined['passed']==mixed[pkg]['passed'] and combined['ignored']==mixed[pkg]['ignored']
            library=root/'libexact_apple_inputs.rlib'
            run(*args,'--crate-type=rlib','-o',library)
            identity=compare_tokens(run,root,flags,libs,library)
            if mac:
                libs['exact_apple_inputs']=str(library)
                run('rustc','--edition=2021','--test',src/'tests/scroll_window_cost.rs',
                    *flags,*extern(libs,direct+mac+' exact_apple_inputs contract exact_plan exact_core_engine'),
                    '-o',root/'scroll_cost')
                more=totals(run(root/'scroll_cost',cwd=tree/'apple/inputs'))
                for key,value in more.items(): mixed[pkg][key]+=value
        else:
            library=root/'libexact_apple_inputs.rlib'
            run(*args,'--crate-type=rlib','-o',library)
            libs['exact_apple_inputs']=str(library)
            env['CARGO_MANIFEST_DIR']=str(tree/'apple/vectors')
            target=tree/'apple/images/src/lib.rs'
            deps='exact_image_api exact_apple_session exact_apple_inputs exact_engine_api exact_scene=exact_scene_images exact_core_scene=exact_scene serde_json contract exact_core_engine'
            run('rustc','--edition=2021','--test','--crate-name','exact_apple_vectors',
                target,*flags,*extern(libs,deps),'-o',root/'vector_tests')
            mixed[pkg]=totals(run(root/'vector_tests',cwd=tree/'apple/vectors'))
        hits[pkg]=calls(log.name)
        del env['INPUTS_CALL_LOG']
        log.cleanup()
        a,b=sorted(stock[pkg].pop('tests')),sorted(mixed[pkg].pop('tests'))
        assert len(a)==sum(stock[pkg].values()) and a==b,(set(a)^set(b),stock,mixed)
        count=check_calls(pkg,a,hits[pkg],identity)
        print(pkg,stock[pkg],count,'test threads called K',flush=True)
        assert stock[pkg]==mixed[pkg] and hits[pkg],(stock,mixed,hits)
    os.environ['CARGO_MANIFEST_DIR']=str(tree/'apple/inputs')
    extras=['--features','clipboard-writer,worker-haptics']
    reference=totals(run('cargo','test','--offline','--locked','-p',inputs,*extras,cwd=tree))
    flags,libs=libraries(run,tree,inputs,*extras)
    binary=root/'feature_tests'
    run('rustc','--test','--edition=2021','--crate-name','exact_apple_inputs',
        '--cfg','feature="captured-carrier"','--cfg','feature="clipboard-writer"',
        '--cfg','feature="worker-haptics"',*flags,'-L',root,'-l','static=inputs',
        '-l','static=fixture',*extern(libs,direct+' '+dev+mac),src/'lib.rs','-o',binary)
    bothlib=root/'libfeature_inputs.rlib'
    run('rustc','--crate-type=rlib','--edition=2021','--crate-name','exact_apple_inputs',
        '--cfg','feature="captured-carrier"','--cfg','feature="clipboard-writer"',
        '--cfg','feature="worker-haptics"',*flags,'-L',root,'-l','static=inputs',
        '-l','static=fixture',*extern(libs,direct),src/'lib.rs','-o',bothlib)
    feature_identity=compare_tokens(run,root,flags,libs,bothlib)
    with tempfile.TemporaryDirectory(dir=root) as logs:
        env['INPUTS_CALL_LOG']=logs
        try:
            feature=totals(run(binary,cwd=tree/'apple/inputs'))
        finally:
            del env['INPUTS_CALL_LOG']
        # cargo also runs the standalone, ignored instruction counter on macOS.
        expected=[t for t in reference.pop('tests') if t!=('scroll_window_cost','ignored')]
        actual=feature.pop('tests')
        assert sorted(expected)==sorted(actual),(expected,actual)
        feature['direct']=check_calls(inputs,actual,calls(logs),feature_identity)
    print('feature unit tests',feature,flush=True)
    producer=producer_traces(run,tree,root)
    seen=set().union(*(set(names) for group in [*hits.values(),identity['calls']]
                       for names in group.values()))
    entries={p.name:sorted(re.findall(r'^pub fn (ai_\w+)',p.read_text(),re.M))
             for p in sorted([*Path('.').glob('*.lsrk'),*Path('state').glob('*.lsrk')])}
    observed={name:sorted(seen.intersection(names)) for name,names in entries.items()}
    outside={name:sorted(set(names)-seen) for name,names in entries.items()}
    for file in ['worker_commands.lsrk','worker_haptics.lsrk','worker_lock.lsrk']:
        assert observed[file] and not outside[file],outside
    cost='ignored by Rust' if mac else 'not run (requires macOS)'
    return dict(runtime_exports=observed,outside_integration=outside,scroll_window_cost=cost,
                identity=identity,feature_identity=feature_identity,producer=producer,features=feature,feature_cargo=reference,stock=stock,mixed=mixed,dependent=vectors,called=hits,forced_refusal=fail_case,
                with_worker_k=combined,worker_ops=opcodes,scope='partial body replacement only')

def producer_traces(run,tree,root):
    import controls
    path=root/'commands.rs'
    path.write_bytes(Path('oracle/commands.rs').read_bytes())
    functions=[]
    for mixed in (False,True):
        args=[]
        for name in ('commands','haptics'):
            text=(tree/'apple/inputs'/('worker_'+name+'.rs')).read_text()
            if mixed:
                inc=Path('oracle/adapter/worker_'+name+'.inc')
                for fragment in inc.read_text().split('// @')[1:]:
                    fn,body=fragment.split('\n',1)
                    functions.append(fn)
                    default='false' if fn.startswith('publish_') else '()'
                    skip='if std::env::var("INPUTS_SKIP").as_deref()==Ok("'+fn+'") {return '+default+';}'
                    text=controls.inject(text,fn,skip+'\n'+body)
                if name=='commands':
                    access=Path('oracle/adapter/lock.rs').read_text()
                    bypass='if std::env::var("INPUTS_SKIP").as_deref()==Ok("access") { return (result.unwrap_or_else(std::sync::PoisonError::into_inner),0) }'
                    assert access.count('let (closed,count)')==1
                    text+=access.replace('let (closed,count)',bypass+'\n    let (closed,count)')
            (root/(name+'.inc')).write_text(text)
        if mixed: args=['--cfg','mixed','-L',root,'-lstatic=inputs']
        exe=root/('commands_k' if mixed else 'commands_stock')
        compiler=['rustc','--edition=2021','--cfg','exact_mac_modules','--cfg','exact_core_product',
            '--cfg','exact_host_appkit','--cfg','feature="worker-haptics"','--cfg','feature="clipboard-writer"',
            *args,path]
        run(*compiler,'-o',exe)
        trace=run(exe).splitlines()
        poison=run(exe,'poison').splitlines()
        if not mixed:
            reference=trace
            failures=sum('PoisonError' in row for row in poison)
            assert 0<failures<len(poison),poison
            stock_poison=poison
        else:
            assert stock_poison==poison,(stock_poison,poison)
            assert len(reference)==len(trace)>0
            for before,after in zip(reference,trace): assert before==after,(before,after)
    for fn in functions:
        os.environ['INPUTS_SKIP']=fn
        try:
            assert run(exe).splitlines()!=reference,fn
        finally:
            del os.environ['INPUTS_SKIP']
    os.environ['INPUTS_SKIP']='access'
    try:
        assert run(exe,'poison').splitlines()!=stock_poison
    finally:
        del os.environ['INPUTS_SKIP']
    return dict(traces=len(reference),bypass_detected=functions,
                rust_substitution=controls.verify(run,exe,functions,reference,compiler),
                poison_traces=len(poison),poison_panics=failures,poison_bypass_detected=True)
