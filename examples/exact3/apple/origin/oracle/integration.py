"""Run intact test sources and identify successful K calls on each test thread."""
import os,re,controls
from pathlib import Path

def trace(work,out):
    # Instrument the generated host binding after it has checked K's status.
    sites=controls.clock_sites((out/'src/clock.rs').read_text())
    binding=work/'abi/ao.rs'
    observed=work/'observed.rs'
    lines=[]
    for line in binding.read_text().splitlines():
        if line.startswith('pub fn '):
            symbol=line.split('(')[0].split()[-1]
            if symbol in ('ao_live','ao_open','ao_offset'):
                lines.append('#[track_caller]')
        lines.append(line)
        if line.startswith('pub fn ao_boot('):
            lines.append('#[cfg(test)] if std::env::var_os("AO_SKIP_BOOT").is_some() { return Ok(0) }')
        if 'LaserError::from_status(st)?;' in line:
            lines.append(f'#[cfg(test)] crate::observed("{symbol}");')
            lines.append(controls.inject(symbol))
            lines.extend(controls.site_injections(symbol,sites))
    observed.write_text('\n'.join(lines)+'\n')
    original=work/'qabi/queue.rs'
    traced=work/'observed_queue.rs'
    lines=[]
    for line in original.read_text().splitlines():
        if 'pub fn r#' in line:
            method=line.split('r#')[1].split('(')[0]
        lines.append(line)
        if line.strip().startswith('status(') and line.endswith('?;'):
            lines.append(f'#[cfg(test)] crate::observed("queue_{method}");')
            lines.append(controls.inject('queue_'+method))
    traced.write_text('\n'.join(lines)+'\n')
    lib=out/'src/lib.rs'
    lib.write_text(lib.read_text().replace(str(binding),str(observed)).replace(str(original),str(traced))+'''
#[cfg(test)]
fn observed(symbol:&str) {
    use std::io::Write;
    if let Some(path)=std::env::var_os("AO_OBSERVE") {
        let mut log=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        let row=format!("{} {}\\n",std::thread::current().name().unwrap_or("-"),symbol);
        log.write_all(row.as_bytes()).unwrap();
    }
}
'''+controls.HOOK)

def docs(work,args,run,env):
    lib=work/'libexact_apple_origin.rlib'
    main=args.index('-o')
    build=[*args[:main],'-o',lib,*args[main+2:]]
    build[1]='--crate-type=rlib'
    run(build,env=env)
    tail=[a for a in build[main+2:] if not str(a).startswith("-lstatic")]
    result=run(['rustdoc','--test','--edition=2021',work/'overlay/src/lib.rs',
                '--extern','exact_apple_origin='+str(lib),*tail],env=env)
    return int(re.search(r'ok\. (\d+) passed',result).group(1))

def run_matrix(tree, work, run, overlay, report, compact=False):
    results=report['integration']={}
    cases=[]
    if not compact:
        reverse=run(['cargo','tree','--offline','--locked','--workspace','-i','exact-apple-origin','--depth','1'],tree)
        report['dependent_tree']=reverse.replace(str(tree),'$RUST_TREE').splitlines()
        assert len(report['dependent_tree'])==1,'A dependent is available. Add its integration suite.'
        report['rung3']='Unavailable. No dependent in the pinned workspace.'
    matrix=[[],['projected-order','timer'],['notebook-write-stamps'],
            ['startup-probe','timer','notebook-write-stamps']]
    for features in matrix:
        key=','.join(features) or 'default'
        cmd=['cargo','test','--locked','--offline','-p','exact-apple-origin']
        if features: cmd+=['--features',key]
        stock=run(cmd+['--','--test-threads=2'],tree)
        expected=set(re.findall(r'^test (\S+) \.\.\. ok$',stock,re.M))
        assert expected and 'FAILED' not in stock
        extras={}
        if not features:
            common=Path('oracle/product.rs').read_text()
            extras={'lib.rs':common,
                    'clock.rs':Path('oracle/clock.rs').read_text(),
                    'collection.rs':Path('oracle/collection.rs').read_text(),
                    'directory.rs':Path('oracle/directory.rs').read_text(),
                    'presentation.rs':Path('oracle/view.rs').read_text(),
                    'attempt.rs':Path('oracle/attempt.rs').read_text()+Path('oracle/host.rs').read_text()}
        exe=overlay(tree,features,extras,True)
        log=work/'calls'
        log.write_text('')
        actual=run([exe,'--test-threads=2','--exact',*sorted(expected)],tree,env=dict(os.environ,AO_OBSERVE=str(log)))
        passed=set(re.findall(r'^test (\S+) \.\.\. ok$',actual,re.M))
        assert expected==passed,(expected-passed,passed-expected)
        if not features:
            probes=work/'probe_calls'
            probes.write_text('')
            sample=run([exe,'ao_samples','--nocapture','--test-threads=1'],tree,2,env=dict(os.environ,TZ='UTC-2',AO_OBSERVE=str(probes)))
            bindings={line.rsplit(' ',1)[1] for line in probes.read_text().splitlines()}
            required=set('''ao_begin ao_path ao_attempt ao_access ao_signal ao_remaining ao_retry
                ao_message ao_directory ao_directory_result ao_diagnostic ao_bind ao_start
                ao_partition ao_collection ao_bracket ao_boot ao_read ao_scheme ea_scroll'''.split())
            assert required<=bindings,required-bindings
            report['probe_bindings']=sorted(bindings)
            reference=Path('oracle/vectors.txt').read_text().splitlines()
            assert re.findall(r'AO (.+)',sample)==reference
            report['adapter_probe_vectors']=len(reference)
            report['adapter_probes']=int(re.search(r'ok\. (\d+) passed',sample).group(1))
            case='presentation::timer_tests::a_launch_clock_past_the_clock_range_refuses_the_open'
            bypass=run([exe,'--exact',case],tree,env=dict(os.environ,AO_SKIP_BOOT='1'),negative=True)
            assert case+' ... FAILED' in bypass and '1 failed' in bypass
            report['adapter_bypass_refused']=case
            controls.exercise(tree,work,exe,report)
        calls={}
        for line in log.read_text().splitlines():
            thread,func=line.rsplit(' ',1)
            calls.setdefault(thread,set()).add(func)
        assert not passed-set(calls), passed-set(calls)
        for name in sorted(passed):
            cases.append('\t'.join([key,name,' '.join(sorted(calls[name]))]))
        results[key]=dict(stock=len(expected),through_adapter=len(passed),with_K_calls=len(passed & set(calls)),
                          stock_doc=sum(map(int,re.findall(r'ok\. (\d+) passed',stock)))-len(expected))
    native(tree,work,run,overlay,report,cases)
    # A successful unrelated binding must not stand in for a missing subsystem.
    required=set("""ao_accept ao_arrive ao_base ao_bind ao_boot ao_bracket ao_collection
        ao_deadline ao_directory ao_directory_result ao_drain ao_due ao_elapsed
        ao_entry ao_leeway ao_lend ao_live ao_offset ao_open ao_partition ao_read
        ao_register ao_scan ao_check_links ao_route ao_scheme ao_session ao_start ao_style ao_time ao_view
        ao_wall ao_zone ea_location_of queue_base queue_calibrate queue_count queue_pop
        queue_push queue_size""".split())
    observed={symbol for row in cases for symbol in row.split('\t')[2].split()}
    assert required<=observed,required-observed
    active=observed|set(report['probe_bindings'])|set(report['native_probe']['bindings'])
    assert active<=set(report['answer_controls']),active-set(report['answer_controls'])
    report['clock_sites']=sorted(set(report['answer_controls']) & set(controls.SITES))
    assert set(report['clock_sites'])==set(controls.SITES)
    report['original_test_bindings']=sorted(observed)
    cases_path=work/'cases.tsv' if compact else Path('oracle/cases.tsv')
    cases_path.write_text('features\ttest\tobserved_K_calls\n'+'\n'.join(cases)+'\n')

FLAGS='--cfg exact_typography --cfg exact_native --cfg exact_canvas_images'

def native(tree,work,run,overlay,report,cases):
    """Build the Apple tool's rust-native-images selection in isolation."""
    import unittest.mock
    target=Path(os.environ['CARGO_TARGET_DIR'])/'apple_origin_native'
    report['native_flags']=FLAGS
    with unittest.mock.patch.dict(os.environ,RUSTFLAGS=(os.environ.get('RUSTFLAGS','')+' '+FLAGS).strip(),CARGO_TARGET_DIR=str(target)):
        cmd=['cargo','test','--locked','--offline','-p','exact-apple-origin','--','--test-threads=2']
        stock=run(cmd,tree)
        expected=set(re.findall(r'^test (\S+) \.\.\. ok$',stock,re.M))
        assert expected and 'FAILED' not in stock
        for adapt in (False,True):
            lib=Path('oracle/product.rs').read_text()
            view=Path('oracle/view.rs').read_text()
            if not adapt: view='use exact_engine_api::scroll_observation as scroll;\n'+view
            exe=overlay(tree,[],{'lib.rs':lib[lib.index('fn hex('):],'presentation.rs':view},adapt,native=True)
            log=work/'native_calls'
            log.write_text('')
            env=dict(os.environ,AO_OBSERVE=str(log))
            output=run([exe,'ao_samples_deadline','--nocapture'],tree,2,env=env)
            rows=re.findall(r'AO (.+)',output)
            if not adapt:
                reference=rows
                continue
            assert rows==reference and rows[-1].startswith('optional ')
            observed={line.split()[-1] for line in log.read_text().splitlines()}
            assert {'ao_native','ao_image','ao_images'}<=observed
            delivery=run([exe,'--exact','presentation::dialog_delivery'],tree,2,env=env)
            assert '1 passed' in delivery and 'ao_dialog' in log.read_text()
            report['dialog_adapter_test']='presentation::dialog_delivery'
            controls.exercise(tree,work,exe,report,native=True)
            report['native_probe']={'answers':rows,'bindings':sorted(observed)}
            log.write_text('')
            actual=run([exe,'--test-threads=2','--exact',*sorted(expected)],tree,env=env)
            passed=set(re.findall(r'^test (\S+) \.\.\. ok$',actual,re.M))
            assert expected==passed
            calls={}
            for line in log.read_text().splitlines():
                thread,func=line.rsplit(' ',1)
                calls.setdefault(thread,set()).add(func)
            assert passed<=set(calls)
            key='rust-native-images'
            for name in sorted(passed):
                cases.append('\t'.join([key,name,' '.join(sorted(calls[name]))]))
            report.setdefault('integration',{})[key]=dict(stock=len(expected),through_adapter=len(passed),
                with_K_calls=len(passed & set(calls)),stock_doc=sum(map(int,re.findall(r'ok\. (\d+) passed',stock)))-len(expected))
