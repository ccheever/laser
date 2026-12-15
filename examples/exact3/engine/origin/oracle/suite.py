import os, re
from pathlib import Path
import adapter, observe, reach

def suite(run,stage,name):
    work=Path(os.environ['TMPDIR'])
    cmd=['cargo','test','--offline','--locked','-p','exact-engine-origin','-p',
         'exact-engine-origin-development','--all-features','--','--test-threads=1']
    overrides={'CARGO_TARGET_DIR':str(work/'integration'),'EO_OUT':str(work),'EO_TRACE':str(work/'observations')}
    log=run(*cmd,cwd=stage,overrides=overrides)
    (work/(name+'.log')).write_text(log)
    counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',log)
    assert counts and 'FAILED' not in log
    passed=sum(int(a) for a,b in counts)
    dependent=int(re.search(r'Running tests/compiled.rs.*?test result: ok\. (\d+) passed',log,re.S)[1])
    assert dependent>0 and passed>dependent
    print(name,passed-dependent,dependent)
    return dict(origin=passed-dependent,dependent=dependent,ignored=sum(int(b) for a,b in counts))

def harvest(run,extend=False):
    observe.observe()
    path=Path(os.environ['TMPDIR'])/'observations'
    path.write_text('')
    result=suite(run,observe.stage,'observer')
    expected=fixtures(run)
    rows=[line.rstrip() for line in path.read_text().splitlines()]
    data=''.join(line+'\n' for line in sorted(set(rows)))
    actual=path.with_suffix('.txt')
    actual.write_text(data)
    if extend:
        before=set(Path('oracle/observed.txt').read_text().splitlines())
        assert before.issubset(rows)
        assert {l.split()[0] for l in set(rows)-before} <= {'bound','header','identity','column','clocks'}
        Path('oracle/observed.txt').write_text(data)
    assert data==Path('oracle/observed.txt').read_text(),f'trace changed: {actual}'
    return result,len(rows),expected

def integrate(run):
    adapter.install()
    reach.wrap(Path(os.environ["TMPDIR"]))
    run('rustc','--edition=2021','--crate-name','eo_k','--crate-type','rlib','-O',
        '-L','native=.','-l','static=origin','calls.rs','-o','libeo_k.rlib')
    return suite(run,observe.stage,'integrated')

def ignored(run):
    work=Path(os.environ['TMPDIR'])
    log=run('cargo','test','--offline','--locked','-p','exact-engine-origin','-p',
            'exact-engine-origin-development','--all-features','--test','origin_model',
            '--','--ignored','--test-threads=1',cwd=observe.stage,
            overrides={'CARGO_TARGET_DIR':str(work/'integration'),'EO_OUT':str(work),
                       'ORIGIN_MODEL_SEED':'7'})
    (work/'ignored.log').write_text(log)
    assert 'test result: ok. 2 passed; 0 failed' in log
    return {'passed':2,'ORIGIN_MODEL_SEED':7}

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
