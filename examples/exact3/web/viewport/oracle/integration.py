"""Run stock, differential, and bypass builds with unmodified Cargo tests."""
import collections, json, os, re, shutil, subprocess
from pathlib import Path
from link import link
from harvest import select

def record(log,work):
    text=log.read_text(errors='replace')
    # Nested test binaries can print additional test results.
    counts=[0,0,0]
    failed=[]
    outputs=[]
    for part in re.split(r'(?m)(?=^ +(?:Running .+\.rs \(|Doc-tests ))',text):
        results=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',part)
        if not results: continue
        counts=[n+int(s) for n,s in zip(counts,results[-1])]
        if int(results[-1][1]):
            failed+=re.findall(r'(?m)^test ([^\n]+?) \.\.\. FAILED$',part)
            outputs.append(part.splitlines()[0]+'\n'+part[part.find('failures:\n'):])
    data=dict(zip(['passed','failed','ignored'],counts))
    data['failed_tests']=failed
    if outputs or not sum(counts):
        msg='\n'.join(outputs) if outputs else text[-5000:]
        for var in ['CARGO_TARGET_DIR','RUST_TREE','LANE_ROOT','HOME']:
            if os.environ.get(var): msg=msg.replace(os.environ[var],'$'+var)
        out=Path('oracle/failures')/(log.stem+'.txt')
        lines=[x.rstrip() for x in msg.splitlines()]
        # Keep every diagnostic in the repository with bounded file lengths.
        import gzip
        raw='\n'.join(lines)+'\n'
        if len(lines)>1400 or len(raw)>250000:
            out=out.with_suffix('.txt.gz')
            out.write_bytes(gzip.compress(raw.encode(),mtime=0))
        else:
            out.write_text(raw)
        data['output']=str(out)
    return data

def run_suite(tree,work,name,args,**overrides):
    env=dict(os.environ,VP_DIR=str(work),RUST_TEST_THREADS='2',
             NODE_OPTIONS='--require='+str(Path('../oracle/tempdir.cjs').resolve()))
    env.update(overrides)
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p']+args
    print(name,cmd,flush=True)
    log=work/(name+'.log')
    with log.open('w') as stream:
        proc=subprocess.run(cmd,cwd=tree,env=env,stdout=stream,stderr=subprocess.STDOUT)
    results=record(log,work)
    # Cargo can also exit 101 for a build error after some tests ran.
    raw=log.read_text(errors='replace')
    results['errors']=re.findall(r'(?m)^error(?:\[.*?\])?: ((?:could not compile|failed to (?:run custom build|load|build)|linking with ).*)$',raw)
    results['targets_failed']=len(re.findall(r'(?m)^error: (?:test|doctest) failed, to rerun pass',raw))
    results.update(command=' '.join(cmd),exit=proc.returncode)
    print(name,results,flush=True)
    return results

def stock(work):
    # Separate Cargo fingerprints for the pinned and ABI-linked packages.
    target=Path(os.environ['CARGO_TARGET_DIR'])
    stock_target=Path(os.environ.get('VP_STOCK_TARGET',work/'stock'))
    assert stock_target.resolve()!=target.resolve()
    stock_target.mkdir(parents=True,exist_ok=True)
    os.environ['CARGO_TARGET_DIR']=str(stock_target)
    try:
        return control(work,stock_target/'viewport'/'control')
    finally:
        os.environ['CARGO_TARGET_DIR']=str(target)

def control(work,tree):
    if not tree.exists():
        shutil.copytree(os.environ['RUST_TREE'],tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (tree/"target").mkdir(exist_ok=True)
    (tree/'web/build.rs').touch()
    examples=tree/'web/examples'
    examples.mkdir(exist_ok=True)
    shutil.copy('oracle/control.rs',examples/'vp_control.rs')
    cmd=['cargo','build','--offline','--locked','-p','exact-static-web','--example','vp_control','--message-format=json']
    output=subprocess.check_output(cmd,cwd=tree,text=True)
    for row in map(json.loads,output.splitlines()):
        if row.get('executable') and row['target']['name']=='vp_control':
            shutil.copy(row['executable'],work/'vp_control')
    assert (work/'vp_control').exists()
    result={'publisher':' '.join(cmd)}
    import tempfile
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        app=Path(tmp)/'app'
        app.mkdir()
        shutil.copy(tree/'web/tests/fixtures/viewport/app.json',app)
        shutil.copy('oracle/color.contract',app/'app.contract')
        out=Path(tmp)/'site'
        subprocess.run([work/'vp_control',app,out],check=True)
        html=(out/'index.html').read_text()
        guards=[s for s in re.findall('<script>.*?</script>',html,re.S) if 'exactViewportPending' in s]
        assert guards==[json.loads(Path('oracle/color.jsonl').read_text())[-1]['Ok']]
        result['whole_color_guards']=len(guards)
    from guards import check
    result['audit_vectors']=check(work,tree,output)
    print(result['audit_vectors'],flush=True)
    for pkg,args in [('routes',['exact-web-routes-check']),('viewport',['exact-static-web','--lib','--test','viewport','--test','viewport_copies','--','viewport_'])]:
        result[pkg]=run_suite(tree,work,'stock-'+pkg,args)
    return result

def integrated(work):
    tree=link(work,False)
    calls=work/'full.calls'
    calls.write_text('')
    stage={}
    for pkg in ['exact-web-routes-check','exact-static-web']:
        stage[pkg]=run_suite(tree,work,pkg,[pkg],VP_CALLS=str(calls))
    stage['observed']=observed(calls)
    return stage

def observed(calls):
    return dict(collections.Counter(s.split('\t')[-1] for s in calls.read_text().splitlines()))

def capture(work):
    tree=link(work,True)
    trace=work/'capture.jsonl'
    trace.write_text('')
    args=['exact-static-web','--lib','--test','viewport','--test','viewport_copies','--','viewport_']
    stage=run_suite(tree,work,'capture',args,VP_TRACE=str(trace))
    stage['observed']=dict(collections.Counter(json.loads(row)[0] for row in trace.open()))
    saved=Path('oracle/vectors.jsonl').read_text()
    stage['identical']=saved==select(trace)
    if not stage['identical']: (work/'discrepancy.jsonl').write_text(select(trace))
    return stage

def ignored(work):
    calls=work/'control.calls'
    calls.write_text('')
    result=run_suite(work/'linked',work,'ignored',
        ['exact-static-web','--test','viewport','--','--ignored','viewport_free_publication_matches_control_in_both_modes'],
        EXACT_VIEWPORT_CONTROL=str(work/'vp_control'),VP_CALLS=str(calls))
    result['observed']=observed(calls)
    return result

if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR'])/'viewport'
    (work/'stock.json').write_text(json.dumps(stock(work),indent=2))

def repeated(work,trace=False):
    tree=work/'linked'
    examples=tree/'web/examples'
    examples.mkdir(exist_ok=True)
    shutil.copy('oracle/repeated.rs',examples/'vp_repeated.rs')
    calls=work/'repeated.calls'
    calls.write_text('')
    env=dict(os.environ,VP_DIR=str(work),VP_CALLS=str(calls),EXACT_VIEWPORT_CONTROL=str(work/'vp_control'))
    if trace:
        inputs=work/'repeated-inputs.jsonl'
        inputs.write_text('')
        env['VP_TRACE']=str(inputs)
    cmd=['cargo','run','--locked','--offline','-p','exact-static-web','--example','vp_repeated']
    proc=subprocess.run(cmd,cwd=tree,env=env,capture_output=True,text=True)
    log=work/('repeated-inputs.log' if trace else 'repeated.log')
    log.write_text(proc.stderr+proc.stdout)
    result=dict(command=' '.join(cmd),exit=proc.returncode,observed=observed(calls))
    if proc.returncode:
        result.update(record(log,work))
    else:
        result.update(json.loads(proc.stdout.splitlines()[-1]))
        result['passed']=int(bool(result['observed']) and len(result['frames'])==5)
    return result
