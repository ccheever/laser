import os, re
from pathlib import Path
import adapter, observe, reach

def suite(run,stage,name,extra=None):
    work=Path(os.environ['TMPDIR'])
    cmd=['cargo','test','--offline','--locked','-p','exact-engine-origin','-p',
         'exact-engine-origin-development','--all-features','--','--test-threads=1']
    overrides={'CARGO_TARGET_DIR':str(work/'integration'),'EO_OUT':str(work),'EO_TRACE':str(work/'observations')}
    overrides.update(extra or {})
    log=run(*cmd,cwd=stage,overrides=overrides)
    (work/(name+'.log')).write_text(log)
    counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',log)
    assert counts and 'FAILED' not in log
    passed=sum(int(a) for a,b in counts)
    dependent=int(re.search(r'Running tests/compiled.rs.*?test result: ok\. (\d+) passed',log,re.S)[1])
    assert dependent>0 and passed>dependent
    print(name,passed-dependent,dependent)
    return dict(origin=passed-dependent,dependent=dependent,ignored=sum(int(b) for a,b in counts))

def harvest(run):
    observe.observe()
    path=Path(os.environ['TMPDIR'])/'observations'
    path.write_text('')
    import refusals,shutil,json
    folder=refusals.observe(path.parent,observe.tree,observe.stage)
    try:
        result=suite(run,observe.stage,'observer',{'EO_CANDIDATES':str(folder)})
    finally:
        shutil.copyfile(observe.tree/'plan/src/collection.rs',observe.stage/'plan/src/collection.rs')
    candidates=refusals.snapshots(folder)
    assert candidates==json.loads(Path('oracle/plan-inputs.json').read_text())
    for name in refusals.names:
        assert f'test {name} ... ok' in (path.parent/'observer.log').read_text()
    expected=fixtures(run)
    rows=[line.rstrip() for line in path.read_text().splitlines()]
    data=''.join(line+'\n' for line in sorted(set(rows)))
    actual=path.with_suffix('.txt')
    actual.write_text(data)
    assert data==Path('oracle/observed.txt').read_text(),f'trace changed: {actual}'
    return result,len(rows),expected

def integrate(run):
    adapter.install()
    reach.wrap(Path(os.environ["TMPDIR"]))
    run('rustc','--edition=2021','--crate-name','eo_k','--crate-type','rlib','-O',
        '-L','native=.','-l','static=origin','calls.rs','-o','libeo_k.rlib')
    return suite(run,observe.stage,'integrated')

def ignored(run,original=False):
    work=Path(os.environ['TMPDIR'])
    overrides={'ORIGIN_MODEL_SEED':'7'}
    if not original:overrides.update(CARGO_TARGET_DIR=str(work/'integration'),EO_OUT=str(work))
    log=run('cargo','test','--offline','--locked','-p','exact-engine-origin','-p',
            'exact-engine-origin-development','--all-features','--test','origin_model',
            '--','--ignored','--test-threads=1',cwd=observe.tree if original else observe.stage,
            overrides=overrides)
    (work/('reference-ignored.log' if original else 'ignored.log')).write_text(log)
    passed=sorted(re.findall(r'^test (.+?) \.\.\. ok$',log,re.M))
    assert passed and ' ... FAILED' not in log
    return {'passed':len(passed),'cases':passed,'ORIGIN_MODEL_SEED':int(overrides['ORIGIN_MODEL_SEED'])}

def fixtures(run):
    work=Path(os.environ['TMPDIR'])
    inputs={'notebook-origin-host':'notebook','notebook-projected-host':'projected',
        'notebook-origin-styled-host':'notebook','notebook-origin-styled-seed':'notebook',
        'notebook-origin-session':'notebook','notebook-origin-session-seed':'notebook',
        'flat-served-host':'flat','mapped-served-host':'mapped','paged-served-host':'paged'}
    results={}
    for name,path in inputs.items():
        example=work/'integration/debug/examples'/name
        args=[example,work/path]
        if '-session' in name: args.append(work/'reply-body')
        results[name]=run(*args,cwd=observe.stage,overrides={'EO_TRACE':str(work/'observations'),'EO_OUT':str(work)})
    return results

def endpoints(run,name,native=False):
    work=Path(os.environ['TMPDIR'])
    overrides={'CARGO_TARGET_DIR':str(work/'integration'),'EO_OUT':str(work),
               'EO_TRACE':str(work/'supplement-trace')}
    args=[]
    if native:
        name+='-native'
        args=['origin_native']
        overrides.update(CARGO_TARGET_DIR=str(work/'native'),
                         RUSTFLAGS='--cfg exact_native --cfg exact_typography --cfg exact_canvas_images')
    extra=observe.crate/'tests/eo_endpoints.rs'
    extra.write_text(Path('oracle/adapter/endpoints.rs').read_text())
    try:
        log=run('cargo','test','--offline','--locked','-p','exact-engine-origin','--all-features',
                '--test','eo_endpoints','--','--test-threads=1','--show-output',*args,cwd=observe.stage,overrides=overrides)
    finally:
        extra.unlink()
    (work/(name+'-endpoints.log')).write_text(log)
    lines=[line for line in log.splitlines() if line.startswith('ORACLE ')]
    assert lines
    return lines
