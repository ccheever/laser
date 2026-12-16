import json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR']).resolve()
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
vectors = Path('oracle/vectors.tsv')
report = dict(invocation=shlex.join(['./check.sh',*sys.argv[1:]]),host=platform.platform(), compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'])
one = report['rung1'] = dict(commands=[])
two = report['rung2'] = dict(commands=[])

def run(stage, *cmd, reject=False, **options):
    label = shlex.join(list(map(str,cmd)))
    for name in ('EXPR_HARVEST','LASER','TMPDIR','RUST_TREE','CARGO_TARGET_DIR'):
        if env.get(name): label=label.replace(env[name],'$'+name)
    if options.get('env',{}).get('EXPR_SKIP'): label='EXPR_SKIP='+options['env']['EXPR_SKIP']+' '+label
    stage['commands'].append(label)
    print(label,flush=True)
    p = subprocess.run(cmd,text=True,capture_output=True,**options)
    if bool(p.returncode)!=reject:
        raise RuntimeError(p.stdout[-2500:]+p.stderr[-3500:])
    return p.stdout

def tree_copy():
    tree = work/'reference'
    # A fresh checkout gets a full physical copy. Subsequent invocations
    # restore every input edited by either harness from the same pinned tree.
    stamp=work/'reference.pin'
    identity=env['EXACT3_PIN']+' '+str(Path(env['RUST_TREE']).resolve())
    if not stamp.exists() or stamp.read_text()!=identity or not tree.is_dir():
        if tree.exists(): shutil.rmtree(tree)
        shutil.copytree(env['RUST_TREE'],tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
        stamp.write_text(identity)
    else:
        for name in ['build.rs','src/active.rs','src/lib.rs','src/expr.rs','src/expr_script.rs',
                     'src/expr_helpers.rs','src/expr_print.rs','src/dataset.rs','src/dataset-format.rs',
                     'src/number-retain.js','src/number_rows.rs']:
            shutil.copy2(Path(env['RUST_TREE'])/'web'/name,tree/'web'/name)
        for name in ['read_harvest.rs','web_harvest.rs','script_start.txt']:
            (tree/'web/src'/name).unlink(missing_ok=True)
    return tree

def harvest():
    tree=tree_copy()
    src=tree/'web/src'
    from inject import inject
    inject(src)
    path=work/'vectors.tsv'
    paint=path.with_suffix('.paint.tsv')
    program=path.with_suffix('.program.tsv')
    if mode in ['controls','check']:
        from controls import controls
        controls(work,tree,run,two)
        assert program.read_bytes()==Path('oracle/program.tsv').read_bytes()
        assert paint.read_bytes()==Path('oracle/paint.tsv').read_bytes()
        assert path.read_bytes()==vectors.read_bytes()
        (work/'controls.json').write_text(json.dumps(two,indent=2)+'\n')
        return
    result=run(two,'cargo','test','--offline','--locked','--manifest-path',tree/'Cargo.toml','-p',
               'exact-static-web','--lib','web_expressions_harvest',env=dict(env,EXPR_VECTORS=str(path)))
    assert '1 passed' in result
    if mode=='harvest':
        shutil.copyfile(path,vectors)
        shutil.copyfile(paint,'oracle/paint.tsv')
        shutil.copyfile(program,'oracle/program.tsv')
    assert program.read_bytes()==Path('oracle/program.tsv').read_bytes()
    assert paint.read_bytes()==Path('oracle/paint.tsv').read_bytes()
    assert path.read_bytes()==vectors.read_bytes()

from vectors import tests
from join import join

def check_assemblies(stage):
    # A merge during integration must not silently pair the original
    # release binaries with a mutation run built from different K.
    from audit import digest
    import hashlib
    def assembly(paths):
        files={name:digest(path) for name,path in paths.items()}
        return hashlib.sha256(json.dumps(files,sort_keys=True).encode()).hexdigest()
    unit={'unit.lsrk':work/'expressions.lsrk'}
    for name in [*one['base']['files'],'plan_view.lsrk','types.lsrk']:
        unit[name]=work/name
    combined={p.name:p for p in (work/'webjoin').glob('*.lsrk') if p.name!='paint_tests.lsrk'}
    one['assembly']=assembly(unit)
    report['joined']['assembly']=assembly(combined)
    for name,stamp in stage['pins'].items():
        built=report['joined'] if name=='paint.lsrk' else one
        if stamp['assembly']!=built['assembly']:
            raise RuntimeError(f'Assembly changed during check for {name}')

def replay_wasm():
    import hashlib
    from audit import bundle
    built=json.loads((work/'checked.json').read_text())
    assert built['compiler_pin']==report['compiler_pin'] and built['rust_pin']==report['rust_pin']
    result=dict(compiler_pin=report['compiler_pin'],rust_pin=report['rust_pin'],commands=[])
    for name,path,record in [('standalone',work/'expressions.wasm',built['rung2']['wasm']),
                             ('joined',work/'webjoin/webjoined.wasm',built['joined']['wasm_replay'])]:
        measured=json.loads(run(result,'node','oracle/wasm.mjs',path))
        assert measured['bytes']==record['bytes'] and measured['calls']>=record['calls']
        result[name]=dict(measured,sha256=hashlib.sha256(path.read_bytes()).hexdigest())
    result['probe_sha256']=hashlib.sha256(Path('oracle/wasm.mjs').read_bytes()).hexdigest()
    result['extra_sha256']=bundle(Path('oracle/extra').glob('*.mjs'))
    Path('oracle/wasm-replay.json').write_text(json.dumps(result,indent=2)+'\n')
    if mode=='check':
        # File-specific probes may have been added during the Rust suites.
        for name,key,metric in [('standalone','rung2','wasm'),('joined','joined','wasm_replay')]:
            original=report[key][metric]
            measured={field:result[name][field] for field in original}
            if original!=measured:
                report.setdefault('wasm_followup',dict(source='oracle/wasm-replay.json',original={}))['original'][name]=original
                report[key][metric]=measured

def main():
    report['rustc']=run(two,'rustc','--version').strip()
    if mode in ['combined','check']:
        from combined import combined
        combined(work,report.setdefault('joined',dict(commands=['./check.sh combined'])))
        if mode=='combined': return
    if mode=='wasm': return replay_wasm()
    if mode=='compare-turns':
        from turn import turns,compare_turns
        turns(work,run,two,False)
        two['generated']={'counts':{}}
        compare_turns(work,run,two)
        (work/'turn_comparison.json').write_text(json.dumps(two,indent=2)+'\n')
        return
    if mode=='controls-linked':
        from controls import controls
        controls(work,work/'quick',run,two,quick=True)
        for name in ['vectors','vectors.paint','vectors.program']:
            assert (work/(name+'.tsv')).read_bytes()==Path('oracle',name.split('.')[-1]+'.tsv').read_bytes()
        (work/'linked.json').write_text(json.dumps(two,indent=2)+'\n')
        return
    if mode=='controls': return harvest()
    if mode=='focused':
        return run(two,'python3','-B','oracle/quick.py','focused')
    if mode in ['turn','check','harvest','vectors','replay']:
        from turn import turns
        turns(work,run,two,mode in ['turn','harvest'])
    if mode=='turn': return
    if mode=='collect-mutations':
        from audit import summarize
        from join import files
        folders=[work/sub for sub in sys.argv[2:]]
        assert all(d.resolve().parent==work for d in folders)
        if summarize(work,files,{},folders): raise RuntimeError('unreviewed mutation survivors')
        return
    if mode=='mutate':
        from audit import sweep, summarize
        from join import files
        requested=sys.argv[2:]
        assert set(requested)<=set(files)
        sweep(work,files,force=requested)
        if summarize(work,files,{}): raise RuntimeError("unreviewed mutation survivors")
        return
    if mode=='relink':
        from integration import integrate
        return integrate(work,run,json.loads((work/'integrated.json').read_text()),relink=True)
    if mode=='batches':
        from integration import integrate
        return integrate(work,run,json.loads((work/'integrated.json').read_text()),True)
    if mode=='replay':
        path=work/'verified.tsv'
        output=run(two,env['EXPR_HARVEST'],'web_expressions_harvest',env=dict(env,EXPR_VECTORS=str(path)))
        assert '1 passed' in output and path.read_bytes()==vectors.read_bytes()
        two['oracle']='Rust test binary from oracle/quick.py using Cargo --offline --locked test dependencies'
    if mode=='integrate':
        tree_copy()
        from integration import integrate
        return integrate(work,run,report.setdefault('rung3',dict(commands=[])))
    if mode in ['harvest','vectors']: harvest()
    if mode=='harvest': return
    assert mode in ['check','k','fast','bench','vectors','replay']
    source=join(work,one)
    path=work/'expressions.lsrk'
    path.write_text(source)
    for target in ['native64','wasm32']:
        log=json.loads(run(one,laser,'verify',path,'--target='+target,'--lean','--json'))
        assert log['ok'] and log['lean_certify_ok']
        n=log['lean_approved_sites']
        one[target]=dict(approved=n,residual=log['lean_total_sites']-n)
    run(one,laser,'build',path,'--release','--lean','--emit-abi',work,'--static-lib',work/'libexpressions.a')
    run(one,laser,'build',path,'--release','--lean','--target=wasm32','-o',work/'expressions.wasm')
    if mode=='check':
        harvest()
        from turn import compare_turns
        compare_turns(work,run,two)
        from bench import benchmark
        benchmark(run,report.setdefault('benchmark',dict(commands=[])),work)
        report['benchmark']['results']='baseline.json'
    if mode=='bench':
        from bench import benchmark
        return benchmark(run,two,work)
    body='\n'.join([Path('oracle/replay.lsrk').read_text(),*tests(two)])
    replay=work/'replay.lsrk'
    replay.write_text(source+'\n'+body)
    log=json.loads(run(two,laser,'test',replay,'--native-timeout-ms','3600000','--json'))
    assert log['ok'] and log['passed']==body.count('pub fn test_web_')
    entry,=log['entries']
    assert entry['path']==str(replay) and entry['status']=='complete' and log['failed']==0
    assert log['arms']==['native-o3','native-asan-ubsan','pilot']
    two.update(passed=log['passed'],arms=log['arms'])
    print('K replay',log['passed'],log['arms'],flush=True)
    two["wasm"]=json.loads(run(two,"node","oracle/wasm.mjs",work/"expressions.wasm"))
    if mode=='k': (work/'k.json').write_text(json.dumps(report,indent=2)+'\n')
    if mode in ['fast','k','replay']: return
    from audit import sweep, summarize
    from join import files
    if mode=='check':
        (work/'checked.json').write_text(json.dumps(report,indent=2)+'\n')
    stage=report.setdefault('mutations',dict(results='mutation-results.tsv',review='mutation-survivors.tsv'))
    if mode=='check':
        from integration import integrate
        from repository import repository
        # Preserve the observed failures even if another stage fails.
        try:
            integrate(work,run,report.setdefault('rung3',dict(commands=[])))
        finally:
            sweep(work,files)
            count=summarize(work,files,stage)
            check_assemblies(stage)
            replay_wasm()
            report['repository']=repository(work)
        if any(report['repository']['exits'].values()): raise RuntimeError('Repository checks failed')
    else:
        sweep(work,files)
        count=summarize(work,files,stage)
    if count: raise RuntimeError(f'{count} unreviewed mutation survivors')

try:
    main()
except Exception as e:
    report['failure']=str(e)
    raise
finally:
    if mode=='replay': (work/'replay.json').write_text(json.dumps(report,indent=2)+'\n')
    if mode in ['vectors','check']: Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
