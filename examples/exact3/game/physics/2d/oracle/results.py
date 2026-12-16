"""Account for every binary, preserve actual failed assertions on either side."""
import re

def counts(log):
    results=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
    failed=re.findall(r'^test (.*?) \.\.\. FAILED$',log,re.M)
    totals=list(map(sum,zip(*(map(int,row) for row in results))))
    return dict(binaries=len(results),counts=totals,failures=failed)

def failures(log):
    # --show-output also prints successful tests under "successes:".
    # Preserve their reports separately, without treating timing as a panic.
    failed={name.removesuffix(' - should panic') for name in counts(log)['failures']}
    blocks=re.finditer(r'(?ms)^---- ([^\n]+?) stdout ----\n.*?(?=^---- [^\n]+ stdout ----|^failures:|^successes:|\Z)',log)
    details=[block[0] for block in blocks if block[1] in failed]
    return re.sub(r'\(\d+\) panicked','panicked','\n'.join(details))

def stock_logs(log):
    chunks=re.split(r'(?m)^ +(?=Running |Doc-tests )',log)[1:]
    by={'physics-2d':'','wharf':''}
    for part in chunks:
        head,rest=part.split('\n',1)
        if 'exact-game-physics-2d/' in head or 'exact_game_physics_2d' in head: crate='physics-2d'
        elif 'exact-game-wharf/' in head or 'exact_game_wharf' in head: crate='wharf'
        else: raise ValueError(head)
        by[crate]+=rest
    return by

def summary(original,adapted):
    import hashlib
    def case_list(text):
        return sorted(re.findall(r'^test (.+?) \.\.\. (ok|FAILED|ignored)',text,re.M))
    def assertion(text):
        return re.sub(r'at /[^\n]*/physics/2d/', 'at physics/2d/', failures(text)).strip()
    stock=counts(original)
    adapter=counts(adapted)
    assert stock['binaries'] and adapter['binaries'],(stock,adapter)
    assert sum(stock['counts'])==len(case_list(original)),stock
    assert sum(adapter['counts'])==len(case_list(adapted)),adapter
    result=dict(stock=stock,adapter=adapter,
        same_cases_and_results=case_list(original)==case_list(adapted),
        same_assertions=assertion(original)==assertion(adapted),
        cases_sha256=hashlib.sha256(str(case_list(original)).encode()).hexdigest())
    if assertion(original): result['stock_output']=assertion(original)
    if not result['same_assertions']: result['adapter_output']=assertion(adapted)
    return result

from sampling import samples

def trace_parity(observed,baseline,extra):
    # Match suite and case. A shared panic is still a failed test and
    # prevents rung 3, but does not distinguish the adapter from Rust.
    names={}
    chunks=re.split(r'(?m)^ +Running ',baseline)
    for part in chunks[1:]:
        line=part.splitlines()[0]
        if 'exact-game-physics-2d/' not in line and 'exact_game_physics_2d' not in line:continue
        if line.startswith('unittests '):key='unit'
        elif line.startswith('tests/'):key=line.split('/')[1].split('.')[0]
        else:continue
        names[key]=part
    names['extra_unit']=(extra/'exact_game_physics_2d.log').read_text()
    for name in ('durable_save','save_layout','source_ground','sweep','swept_rest'):
        names[name]+=(extra/(name+'.log')).read_text()
    expected=[]
    for suite,cases in observed['cases'].items():
        rs=dict(re.findall(r'^test (.+?) \.\.\. (ok|FAILED|ignored)',names[suite],re.M))
        for name,(status,_) in cases.items():
            assert name in rs and rs[name]==status,(suite,name,status,rs.get(name))
            if rs[name]=='FAILED':expected.append([suite,name])
    return expected

def report(e,stock,full,contact,scheduled,admitted,sample_folder,extras=None,trace=None,selected=None,release=None):
    from pathlib import Path
    from join import join
    import hashlib,json
    latest=(full/'p2.lsrk').read_text()==join(plan=True,admit=True)
    assert latest or (full/'p2.lsrk').read_text()==join(False)
    assert (contact/'p2.lsrk').read_text()==join()
    assert (scheduled/'p2.lsrk').read_text()==join(plan=True)
    assert (admitted/'p2.lsrk').read_text()==join(plan=True,admit=True)
    assert hashlib.sha256(join(plan=True,admit=True).encode()).hexdigest()==e['source_sha256']
    assert hashlib.sha256(Path('oracle/vectors.jsonl').read_bytes()).hexdigest()==e['vectors_sha256']
    assert hashlib.sha256(Path('oracle/minimum.jsonl').read_bytes()).hexdigest()==e['minimum']['fixture_sha256']
    e['kmutate']=samples(sample_folder)
    baseline=stock_logs(stock.read_text())
    commands=['cargo test --offline --locked --no-fail-fast -p exact-game-physics-2d -p exact-game-wharf -- --test-threads=2',
              './check.sh latest' if latest else './check.sh integrate',
              './check.sh contacts','./check.sh schedule-tests','./check.sh body-tests']
    comparison={key:summary(log,(full/(key+'.log')).read_text()) for key,log in baseline.items()}
    comparison['with_ignored']=summary((contact/'contact_reference.log').read_text(),(contact/'contact_expanded.log').read_text())
    comparison['scheduled_with_ignored']=summary((contact/'contact_reference.log').read_text(),(scheduled/'contact_expanded.log').read_text())
    more=['earlier_rows','authoring','compounds','durable_save','kinematic','queries','topology']
    blocks=re.split(r'(?m)^ +(?=Running |Doc-tests )',stock.read_text())[1:]
    original=''.join(next(part for part in blocks if part.startswith('Running tests/'+name+'.rs ')) for name in more)
    comparison['admitted']=summary(original,''.join((admitted/(name+'.log')).read_text() for name in more))
    if extras is not None:
        commands.append('python3 oracle/ignored.py TARGET GAME OUT (stock and adapted)')
        for name in ['durable_save','save_layout','source_ground','sweep','swept_rest','exact_game_physics_2d','drawn']:
            comparison['ignored_'+name]=summary(*[(extras/arm/(name+'.log')).read_text() for arm in ('reference','adapter')])
    if selected is not None:
        from sweeps import compare
        e['sweep_families']=swept=compare(selected)
        commands.append(swept['command'])
        comparison['selected_sweeps']=swept.pop('runs')
    if release is not None:
        commands.extend(['python3 oracle/release.py GAME LATEST OUT',
                         'python3 oracle/release.py GAME LATEST OUT --profile',
                         'python3 oracle/wide.py GAME LATEST OUT ARM (reference and adapter)'])
        for name in ['release','profile','drawn-wide']:
            texts=[(release/arm/(name+'.log')).read_text() for arm in ('reference','adapter')]
            comparison[name]=summary(*texts)
            if name=='drawn-wide':
                import difflib
                counts_seen=[list(map(int,re.findall(r'drawn: (\d+) scenes in ',x))) for x in texts]
                def draw_report(text):
                    lines=text.split('---- drawn::wide stdout ----\n',1)[-1]
                    lines=re.split(r'(?m)^(?:successes|failures):',lines)[0]
                    return re.sub(r'(?m)^(drawn: \d+ (?:scenes in|reduced by)) [0-9.]+(?:s|ms|µs|ns)$',r'\1 <elapsed>',lines)
                left,right=map(draw_report,texts)
                diff=list(difflib.unified_diff(left.splitlines(),right.splitlines(),n=1,lineterm=''))
                e['drawn']={'seeds':'physics/awaited.toml [drawn] within and outside',
                            'threads':1,'stock':counts_seen[0],'adapter':counts_seen[1],
                            'summaries':[re.findall('(?m)^(?:== planar|awaited:|-- Slow ).*',t) for t in texts],
                            'reference_sha256':hashlib.sha256(left.encode()).hexdigest(),
                            'adapter_sha256':hashlib.sha256(right.encode()).hexdigest(),
                            'report_diff_excluding_elapsed':diff}
    if trace is not None:
        observed=json.loads((trace/'calls.json').read_text())
        assert observed['source_sha256']==e['source_sha256']
        from calls import check_direct
        check_direct(observed['bindings'],observed['cases'])
        from installed import verify
        entries=verify(full/'integrated/game/physics/2d/src')
        assert entries==verify(trace/'instrumented/game/physics/2d/src')
        assert set(entries)<=set(e['adapter_controls']['operations'])
        e['adapter_controls']['installed_entries']=entries
        e['adapter_controls']['installed_sha256']=hashlib.sha256(Path('oracle/installed.json').read_bytes()).hexdigest()
        commands.append(observed['command'])
        rows=[]
        direct=set()
        # A call proves only that K saw some input for this case.
        # Keep the ordinary Cargo records independent of the instrumentation.
        for suite,cases in observed['cases'].items():
            for name,(status,ops) in cases.items():
                abi=observed['bindings'][suite][name]
                assert set(abi)<=set(ops)<=set(e['operations'])
                direct.update(abi)
                rows.append([suite,name,status,ops])
        calls=Path('oracle/calls.jsonl')
        calls.write_text(''.join(json.dumps(row,separators=(',',':'))+'\n' for row in rows))
        traced=set(op for *_,ops in rows for op in ops)
        assert direct and traced==set(e['operations']),sorted(set(e['operations'])-traced)
        e['trace']=dict(direct_checks=json.loads(Path('oracle/direct.json').read_text()),direct_abi=sorted(direct),only_via_k=sorted(traced-direct),
            command=observed['command'],cases=len(rows),
            reached=sum(bool(row[-1]) for row in rows),operations=len(traced),
            unseen=sorted(set(e['operations'])-traced),
            failures=[row[:2] for row in rows if row[2]=='FAILED'],
            path=str(calls),sha256=hashlib.sha256(calls.read_bytes()).hexdigest())
        e['trace']['stock_failures']=trace_parity(observed,stock.read_text(),
            extras/'reference')
    e["test_profile"]={"opt_level":int(__import__("os").environ["CARGO_PROFILE_TEST_OPT_LEVEL"]),"debug_assertions":True}
    parity=all(r['same_cases_and_results'] and r['same_assertions'] for r in comparison.values())
    if trace is not None:
        parity=parity and e['trace']['failures']==e['trace']['stock_failures']
    if selected is not None:
        parity=parity and not swept['different_logs'] and all(v['same'] for v in swept['captures'].values())
    if release is not None:
        # Slow-scene classifications depend on elapsed wall time. Keep
        # the entire diff, and require equal non-timing results too.
        def physics(text):
            text=re.sub(r'(?ms)^-- Slow .*?(?=^-- |^== |^drawn: |^awaited:|\Z)','',text)
            return re.sub(r'(?m)^(== planar.*?, )\d+ scenes break a law$',r'\1<count> scenes break a law',text)
        def non_slow(summary):
            totals=[int(n) for n in re.findall(r'(?m)^== planar.*?, (\d+) scenes break a law',summary)]
            slow=sum(map(int,re.findall(r'(?m)^-- Slow \((\d+) scenes',summary)))
            return sum(totals)-slow
        e['drawn']['same_physics_report']=physics(left)==physics(right) and non_slow(left)==non_slow(right)
        parity=parity and e['drawn']['same_physics_report']
    claim=parity and all(r['adapter']['counts'][1]==0 for r in comparison.values())
    claim=claim and not e.get('trace',{}).get('failures') and not e.get('drawn',{}).get('report_diff_excluding_elapsed')
    e['integration']=dict(passed=claim,stock_parity=parity,commands=commands,counts_order=['passed','failed','ignored'],
        library_sha256=hashlib.sha256((full/'p2.lsrk').read_bytes()).hexdigest(),
        adapter_sha256=json.loads((full/'integrated.json').read_text())['adapter_sha256'],
        contact_library_sha256=hashlib.sha256(join().encode()).hexdigest(),
        scheduled_library_sha256=hashlib.sha256(join(plan=True).encode()).hexdigest(),
        admitted_library_sha256=e['source_sha256'],admitted_files=more,
        contact_filters=['geometry_corpus::','relaxation_tests::','closed_form::','solver::lanes::tests::'],
        results=comparison)
    bench=Path('oracle/bench.txt')
    pairs=len(re.findall(r'(?m)^\d+ \d+ \d+$',bench.read_text()))
    assert pairs and 'combined maxrss' in bench.read_text()
    e['timing']={'command':'./check.sh bench','samples':str(bench),'pairs':pairs,
        'sha256':hashlib.sha256(bench.read_bytes()).hexdigest(),'workload':'200000 topology square validations'}
    e['evidence_rungs']={'1':['native64','wasm32'],'2':['three_arm','wasm_passed','operations','mutations','kmutate'],'3':['integration']}
    Path('evidence.json').write_text(json.dumps(e,indent=2)+'\n')
    print('Stock parity',parity)
    print('Rung 3 passed',claim)
    for name,x in comparison.items():
        print(name,x['stock'],x['adapter'],x['same_cases_and_results'],x['same_assertions'])
    with Path('mutation-survivors.tsv').open() as f:
        import csv
        accepted=[[r['file'],int(r['line']),r['was'],r['became']] for r in csv.DictReader(f,delimiter='\t')]
    if e['kmutate']['survivors']!=accepted:
        raise SystemExit('Review mutation findings in evidence.json')
    if not parity: raise SystemExit(1)
