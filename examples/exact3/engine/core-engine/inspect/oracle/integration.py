from pathlib import Path as P
import os, re, subprocess
from workspace import pkg, capture, reset, write
from adapter.install import install
from parser import parser

def compare(name,values,record):
    p=P('oracle',name+'.tsv')
    if record: p.write_text(values)
    assert values and p.read_text()==values, name+' differs'
    return len(values.splitlines())

def suite(tree,work,stage,name,args):
    cmd=['cargo','test','--offline','--locked','-p']+args
    print(name,*cmd,flush=True)
    file=work/(name+'.log')
    with file.open('w') as stream:
        p=subprocess.run(cmd,cwd=tree,stdout=stream,stderr=subprocess.STDOUT)
    log=file.read_text()
    totals=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
    summary=stage[name]=dict(command=' '.join(cmd),exit=p.returncode)
    for i,k in enumerate(['passed','failed','ignored']):
        summary[k]=sum(int(row[i]) for row in totals)
    if p.returncode:
        start=log.find("error[")
        failure=log[start:start+800] if start>=0 else log[-1500:]
        for path,short in [(tree,'$TREE'),(work.parent,'$TARGET')]:
            failure=failure.replace(str(path.resolve()),short).replace(str(path),short)
        summary['failure']=failure
    print(summary,flush=True)
    return log

def harvest(rust,work,run,stage,record):
    import fcntl
    global checkout
    checkout=(work/"checkout.lock").open("a")
    fcntl.flock(checkout,fcntl.LOCK_EX)
    tree=reset(rust,work)
    suite(tree,work,stage,'stock_contract',['exact-core-engine','--features','development','--test','contract'])
    stock=capture(tree,work,run)
    extra=(work/'ownership.tsv').read_text()
    stage['stock_ownership']=compare('ownership',extra,record)
    if record:
        previous=P('oracle/capture.tsv').read_text().splitlines()
        assert [x for x in stock.splitlines() if not x.startswith('schema\t')]==[x for x in previous if not x.startswith('schema\t')]
    stage['stock_observations']=compare('capture',stock,record)
    stage['cases']=[s.split('\t')[1] for s in stock.splitlines() if s.startswith('detail\t')]
    stage['parser_vectors']=compare('parser',parser(rust,work,run),record)
    count=int(run(work/'parser','sweep'))
    assert count>=1000000
    stage['generated_per_entry']=count
    stage['generated_subjects']=int(run(work/'parser','subjects'))
    assert stage['generated_subjects']>=1000000
    from owners import owners
    stage['history_and_paths']=owners(rust,work,run)
    install(rust,tree,work/'abi')
    path=tree/pkg/'src/canonical.rs'
    code=path.read_text()
    inputs=work/'inputs.tsv'
    inputs.unlink(missing_ok=True)
    os.environ['INSPECT_INPUTS']=str(inputs)
    write(path,code.replace('        let mut bytes=',P('oracle/adapter/observe.rs').read_text()+'        let mut bytes='))
    try:
        actual=capture(tree,work,run)
        assert extra==(work/'ownership.tsv').read_text()
        stage['adapted_ownership']=len(extra.splitlines())
        assert actual==stock, 'adapted engine observations differ'
        stage['adapted_observations']=len(actual.splitlines())
        stage['images']=compare('inputs',inputs.read_text(),record)
    finally:
        del os.environ['INSPECT_INPUTS']
        write(path,code)

    from bypass import controls
    controls(tree,work,run,stage)

def outcomes(log,tree,work):
    """Each test's result by binary and name, and each compile error by place."""
    rows=[]
    binary='?'
    located=True
    for line in log.splitlines():
        if line.startswith('warning') or line.startswith('error'): located=True
        m=re.match(r'\s+Running (\S+)',line) or re.match(r'\s+Doc-tests (\S+)',line)
        if m: binary=m[1].split('(')[0]
        m=re.match(r'test (\S+) \.\.\. (ok|FAILED|ignored)',line)
        if m: rows.append(f'{binary} {m[1]} {m[2]}')
        m=re.match(r'(error(\[E\d+\])?): (.*)',line)
        if m and not line.startswith('error: could not compile') and not line.startswith('error: test failed'):
            rows.append(f'compile {m[1]} {m[3]}')
            located=False
        m=re.match(r'\s+--> (\S+)',line)
        # Only the first location of an error block names the error.
        if m and not located:
            located=True
            place=m[1]
            for path,short in [(tree,'$TREE'),(work.parent,'$TARGET')]:
                place=place.replace(str(path.resolve()),short).replace(str(path),short)
            rows[-1]+=' at '+place
    return sorted(rows)

def integrated(rust,work,stage):
    tree=work/'tree'
    engine=['exact-core-engine','--features','development']
    logs={}
    logs['engine']=suite(tree,work,stage,'engine',engine)
    if stage['engine']['exit']:
        args=engine+['--lib']
        for target in sorted((rust/pkg/'tests').glob('*.rs')):
            if target.stem!='contract': args+=['--test',target.stem]
        logs['other_targets']=suite(tree,work,stage,'other_targets',args)
    logs['dependent']=suite(tree,work,stage,'dependent',['exact-engine-origin-development'])
    logs['exact_state']=suite(tree,work,stage,'exact_state',['exact-session-verify','--test','exact_state'])
    names=list(logs)
    stage['clean']=all(not stage[n]['exit'] and stage[n]['passed'] for n in names)
    # A suite that fails is run again on the stock tree. It is accepted only
    # when the stock crate gives the same outcome for every test and every
    # compile error; a test K makes fail, or one only K makes pass, refuses.
    failed=[n for n in names if stage[n]['exit']]
    if failed:
        reset(rust,work)
        stage['stock_compared']={}
        for n in failed:
            stock=suite(tree,work,stage,'stock_'+n,stage[n]['command'].split()[5:])
            mine,theirs=outcomes(logs[n],tree,work),outcomes(stock,tree,work)
            assert mine and theirs,(n,'no outcomes parsed')
            stage['stock_compared'][n]=dict(outcomes=len(mine),equal=mine==theirs,
                only_adapted=sorted(set(mine)-set(theirs))[:20],only_stock=sorted(set(theirs)-set(mine))[:20],
                stock_failures=[r for r in theirs if not r.endswith(' ok') and not r.endswith(' ignored')])
    compared=stage.get('stock_compared',{})
    stage['passed']=all(compared[n]['equal'] if stage[n]['exit'] else stage[n]['passed']>0 for n in names)
