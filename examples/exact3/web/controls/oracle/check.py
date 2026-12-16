import os, sys, shutil, json, subprocess, statistics, platform, random, shlex, hashlib
import results, audit, test_report
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR']).resolve()
rust = Path(env.get('RUST_TREE',work/'no-rust')).resolve()
laser = env['LASER']
mode = (sys.argv[1:] or ['check'])[0]
ev = dict(rust_pin=env['EXACT3_PIN'], compiler_pin=env['K_PIN'], host=platform.platform())
stage = ev['rung1'] = dict(commands=[])

def run(*args, reject=False, **kwargs):
    label = shlex.join(list(map(str,args)))
    for path, name in [(laser,'LASER'),(work,'TMPDIR'),(rust,'RUST_TREE')]:
        label = label.replace(str(path),'$'+name)
    label=results.clean(label)
    if len(label)>450 and 'dependency=' in label:
        label='rustc --edition=2021 -O $TMPDIR/reports.rs '+('--cfg compare -lstatic=controls ' if '--cfg compare' in label else '')+'[Cargo serde and serde_json dependencies] -o $TMPDIR/reports'
    stage['commands'].append(label)
    p = subprocess.run(args, text=True, capture_output=True, **kwargs)
    if bool(p.returncode) != reject:
        raise RuntimeError(label+'\n'+p.stdout[-2500:]+p.stderr[-2500:])
    return p.stdout

def vectors(name, data):
    path = Path('oracle', name+'.tsv')
    assert path.read_text()==data, name
    return data.splitlines()

def reader():
    if mode=='k':
        return reader_tests(Path('oracle/reader.tsv').read_text().splitlines())
    src = (rust/'web/src/control/text.rs').read_text()
    (work/'reader.rs').write_text(src[src.index('#[derive'):src.index('impl Hooks')])
    env['CONTROL_READER'] = str(work/'reader.rs')
    env['BINDINGS'] = str(work/'controls.rs')
    import probes
    body=Path('oracle/adapter/text.rs').read_text()
    (work/'live_reader.rs').write_text(body[body.index('#[derive'):body.index('impl Hooks')])
    hooks=Path('oracle/adapter/hooks.rs').read_text()
    (work/'write_reader.rs').write_text('\n'.join(probes.routine(hooks,n) for n in ['grown','written']))
    flags=['--cfg','bench'] if mode=='bench' else []
    run('rustc','--edition=2021','-O','oracle/wide.rs','-L',work,'-lstatic=controls','-o',work/'wide',*flags,
        env=dict(env,CONTROL_ADAPTER=str(work/'live_reader.rs'),CONTROL_WRITTEN=str(work/'write_reader.rs')))
    if mode!='bench':
        stage['wide_reader_pairs']=int(run(work/'wide'))
    args = ['rustc','--edition=2021','-O','oracle/reader.rs','-o',work/'reader']
    if mode=='bench':
        run(*args,'--cfg','bench','-L',work,'-lstatic=controls')
        for name,binary in [('reader_join',work/'reader'),('reader_adapter',work/'wide'),('activation',probes.writers(work,rust,run))]:
            p=subprocess.run([binary],text=True,capture_output=True,check=True)
            rows=[list(map(int,r.split())) for r in p.stdout.splitlines()]
            rng=random.Random(1172)
            def paired(index):
                deltas=[100*(r[index]/r[0]-1) for r in rows]
                b=sorted(statistics.median(rng.choices(deltas,k=len(rows))) for _ in range(4000))
                return [statistics.median(deltas),b[99],b[3899]]
            ev[name]=dict(memory=p.stderr.strip(), rust_k_repeat_ns=rows,
                      k_percent_median_ci95=paired(1),rust_repeat_percent=paired(2))
        print(json.dumps(ev,indent=2))
        Path('baseline.json').write_text(json.dumps(ev,indent=2)+'\n')
        sys.exit()
    run(*args)
    rows = vectors('reader',run(work/'reader'))
    return reader_tests(rows)

def reader_tests(rows):
    stage['joins']=len(rows)
    tests=[]
    for i,line in enumerate(rows):
        a,b,c,s = line.split('\t')
        tests.append(f'pub fn test_web_controls_join_{i}() -> bool:\n\treturn web_control_reader_join(a: {a}, b: {b})=={c}\n')
    return '\n'.join(tests)

def build():
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    version,stage['base_files']=audit.vendor(Path('vendor/base'))
    assert (Path('vendor/base')/version/'json.lsrk').is_file()
    for vendor in sorted((Path('vendor/base')/version).glob('*.lsrk')):
        assert vendor.read_bytes()==(Path('../../base/snapshot')/version/vendor.name).read_bytes()
        shutil.copyfile(vendor,work/vendor.name)
    print('vendor matches base',version,flush=True)
    stage['base']=version
    src = work/'controls.lsrk'
    src.write_text('\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk'))))
    stage['source_audit']=audit.audit(src.read_text())
    for target in ['native64','wasm32']:
        v=json.loads(run(laser,'verify',src,'--target='+target,'--lean','--json'))
        assert v['ok'] and v['lean_certify_ok'] and v['verification_mode']=='lean4'
        n=v['lean_approved_sites']
        stage[target]=dict(approved=n,residual=v['lean_total_sites']-n)
    run(laser,'build',src,'--release','--lean','--emit-abi',work,'--static-lib',work/'libcontrols.a')
    run(laser,'build',src,'--release','--lean','--target=wasm32','-o',work/'controls.wasm')
    stage['joined_sha256']=hashlib.sha256(src.read_bytes()).hexdigest()
    return src.read_text()

def replay(k, tests):
    src = work/'replay.lsrk'
    src.write_text(k+'\n'+tests)
    v=test_report.report(run(laser,*test_report.arguments(src)),src)
    assert v['ok'] and v['passed']==tests.count('pub fn test_web_')
    assert v['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(passed=v['passed'],arms=v['arms'])
    print('replay',v['passed'],v['arms'],flush=True)
    stage['refused']=[]
    for name,old,new in [('join','if x==y and a==b: return x','if x==y and a==b: return 4')]:
        assert k.count(old)==1
        src.write_text(k.replace(old,new)+'\n'+tests)
        test_report.report(run(laser,*test_report.arguments(src),reject=True),src,True)
        stage['refused'].append(name)

def record():
    Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')

def replay_all(k):
    from vectors import hooks,needs,admission,reports
    import cold
    if mode!='k':assert cold.reference(work,rust,run)==Path("oracle/cold.tsv").read_text()
    tests=cold.tests()+reader()+hooks()+needs()+admission()+reports()+Path("oracle/private.lsrk").read_text()
    replay(k,tests)
    stage['wasm']=json.loads(run('node','oracle/wasm.mjs',work/'controls.wasm'))

def regenerate():
    import reports,probes
    assert probes.reference(work,rust,run)==Path('oracle/probes.jsonl').read_text()
    assert reports.reference(work,rust,run)==Path('oracle/reports.jsonl').read_text()
    stage['generated_text']=probes.generated(work,run)
    stage['generated_json']=json.loads(reports.reference(work,rust,run,True))

def baseline():
    import integration as i
    flags=['--test='+s for s in i.suites]
    command='cargo test --offline --locked --no-fail-fast -p exact-static-web '
    stage['commands']+=['stock '+command+' '.join(flags),'capture '+command+' '.join(flags),
                        'capture '+command+'--lib control::admission::tests::']
    if i.cargo('stock','exact-static-web',flags,adapter=False):
        stage['stock']=results.analyze(work,'stock',False)
        record()
        raise RuntimeError('stock control suites failed')
    i.capture()
    oracle_counts()

def oracle_counts():
    for key in ['stock','harvest','admission']:
        info=stage[key]=results.summary((work/(key+'.log')).read_text())
        assert info['passed'] and not info['failed'],(key,info)
    assert stage['stock']==stage['harvest']
    stage['vectors']=results.verify_vectors(work)

def sample(limit,reuse,prior):
    import mutate,regress
    if set(reuse)!={p.name for p in Path('.').glob('*.lsrk')}:
        mutate.audit(work,limit,reuse)
    sample=results.mutations(work,limit,reuse,prior)
    replay=regress.regress(work,regress.load(Path('oracle/regress.tsv')))
    assert all(ok for row in replay for _,ok in row['columns'])
    return sample,mutate.directed(work),replay

def indirect(info,log):
    import fixtures
    assert info['passed']==ev['rung2']['stock']['passed'] and len(info['suites'])==3
    unobserved=sorted(name for group in info['suites'].values() for name in group['missing'])
    assert unobserved==sorted([*fixtures.native[:3],'range_sanitization_reference']),unobserved
    stage['commands'].append('oracle/runner.sh native_controls --exact '+' '.join(fixtures.native))
    stage['commands'].append('oracle/runner.sh native_control_repairs --exact range_sanitization_reference')
    fixtures.collect(work,log)
    return fixtures.compare(work,run)

def linked():
    import integration as i
    import entries,shared_entries
    i.install()
    stage['commands'].append('entries.check(group,rust)')
    stage['installation']=entries.check(i.group,rust)
    stage['shared_methods']=shared_entries.check(work,run)
    stage['premature_returns_refused']=results.bypass(work,run)
    command='cargo test --offline --locked --no-fail-fast -p '
    stage.update(runner='oracle/runner.sh')
    ok=True
    for label,package,args in [
        ('assigned','exact-static-web',['--test='+s for s in i.suites]),
        ('private','exact-static-web',['--lib','control::admission::tests::']),
        ('exact-static-web','exact-static-web',[]),
        ('exact-web-routes-check','exact-web-routes-check',[])]:
        stage['commands'].append((command+package+' '+' '.join(args)).strip())
        code=i.cargo(label,package,args)
        info=stage[label]=results.analyze(work,label)
        if label=='private' and not code:
            if stage['assigned']['exit']==0:
                stage['commands'].append('oracle/runner.sh <real adapter test binary> --exact <case> with CONTROL_OMIT for each observed entry')
                stage['omit_real']=results.real_bypasses(work)
                print('omissions',stage['omit_real']['refused'],flush=True)
            assert info['passed']==ev['rung2']['admission']['passed']
            stage['plans']=audit.plans(work)
            results.require(info['entries'],['web_control_cache','web_control_guard','web_control_origin','web_control_request','web_control_value','ce_lower','ce_drive'])
        if label=='assigned' and not code:
            stage['indirect']=indirect(info,(work/'assigned.log').read_text())
        print(label,info.get('passed'),info.get('failed'),info['calls'],flush=True)
        record()
        ok=ok and (label not in ('assigned','private') or not code) and bool(info.get('passed')) and bool(info['calls'])
        if label=='assigned' and not code:
            stage['suppressed_traces_refused']=results.verify_calls(info)
    if stage['exact-static-web'].get('failures'):
        stage['commands'].append('stock '+command+'exact-static-web <stock_comparison.flags>')
        stage['stock_comparison']=compare_stock(stage['exact-static-web']['failures'])
    if stage['exact-web-routes-check'].get('failures'):
        stage['commands'].append('stock '+command+'exact-web-routes-check <stock_dependent.flags>')
        stage['stock_dependent']=stock_dependent('exact-web-routes-check')
    stage['matches_stock']={name:results.stock_match(stage[name],stage.get(key))
        for name,key in [('exact-static-web','stock_comparison'),('exact-web-routes-check','stock_dependent')]}
    stage['all_tests_passed']=all(stage[k]['exit']==0 for k in ('assigned','private','exact-static-web','exact-web-routes-check'))
    return ok and all(stage['matches_stock'].values())

def stock_dependent(label,single=False):
    import integration as i
    original=(work/(label+'.log')).read_text()
    failed=results.failures(original)
    args=['--test=routes','--','--exact',*failed['routes']]
    i.cargo('stock-dependent','exact-web-routes-check',args,adapter=False,single=single)
    stock=(work/'stock-dependent.log').read_text()
    info=results.analyze(work,'stock-dependent',False)
    info.update(results.compare_sites(original,stock,failed),flags=args)
    return info

def compare_stock(failures,single=False):
    import integration as i
    args=['--test='+name for name in sorted(failures)]+['--','--exact']
    args+=sorted(set(name for group in failures.values() for name in group))
    assert len(args)>2
    i.cargo('stock-failures','exact-static-web',args,adapter=False,single=single)
    info=results.analyze(work,'stock-failures',False)
    info['flags']=args
    info.update(results.compare_sites((work/'exact-static-web.log').read_text(),
                                      (work/'stock-failures.log').read_text(),failures))
    info['not_reproduced']={k:sorted(set(v)-set(info.get('failures',{}).get(k,[]))) for k,v in failures.items()}
    info['not_reproduced']={k:v for k,v in info['not_reproduced'].items() if v}
    return info

if __name__=='__main__':
    assert mode in ['k','check','bench','differential']
    ev['rustc']=run('rustc','--version').strip()
    k=build()
    stage=ev['rung2']=dict(commands=[])
    if mode=='bench':reader()
    if mode!='k':
        import engine,evaluator
        stage['evaluator']=engine.build(work,run)
        stage['evaluator']['replay']=evaluator.test(work)
    if mode!='k':
        baseline()
        regenerate()
    replay_all(k)
    if mode=='k':
        print(stage['wasm'],flush=True)
        (work/'k-replay.json').write_text(json.dumps(ev,indent=2)+'\n')
        sys.exit()
    # The lead assembler changes the process working directory. Finish it
    # before any worker reads relative paths or resolves the mutation root.
    import joined
    stage['commands'].append('python3 -B oracle/joined.py')
    stage['embed_join']=joined.test(work)
    limit=40 if mode=='check' else 6
    import sweep
    # A fresh external sweep can run in parallel with Cargo. Validate its
    # raw outcomes and every input at collection, exactly as for a local run.
    external=env.get('CONTROL_SWEEP_RESULTS')
    if external:
        assert mode=='check'
        reuse,prior={},None
        stage['commands'].append('python3 -B oracle/mutate.py 40 (separate TMPDIR)')
    else:
        reuse,prior=sweep.recorded()
    if reuse:
        limit=40
        stage['commands'].append('sweep.recorded()')
    changed=sorted(p.name for p in Path('.').glob('*.lsrk') if p.name not in reuse)
    if changed and not external:
        stage['commands'].append(f'mutate.audit(work,{limit},skip={sorted(reuse)!r})')
    stage['commands'].extend(['python3 -B oracle/regress.py','mutate.directed()'])
    from concurrent.futures import ThreadPoolExecutor
    pool=ThreadPoolExecutor(max_workers=1)
    if not external:mutations=pool.submit(sample,limit,reuse,prior)
    record()
    if mode=='check':
        stage=ev['rung3']=dict(commands=[])
        stage['passed']=linked()
        record()
    if external:
        import mutate,regress
        folder=Path(external)
        assert json.loads((folder/'sweep-inputs.json').read_text())==sweep.identity()
        data=results.mutations(folder,limit)
        replay=regress.regress(work,regress.load(Path('oracle/regress.tsv')))
        assert all(ok for row in replay for _,ok in row['columns'])
        outcome=(data,mutate.directed(work),replay)
    else:outcome=mutations.result()
    ev['rung2']['mutations'],ev['rung2']['directed'],ev['rung2']['regressions']=outcome
    pool.shutdown()
    record()
    if mode=='check':sys.exit(0 if stage['passed'] else 1)
