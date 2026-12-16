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

def integrated(rust,work,stage):
    tree=work/'tree'
    engine=['exact-core-engine','--features','development']
    suite(tree,work,stage,'engine',engine)
    if stage['engine']['exit']:
        args=engine+['--lib']
        for target in sorted((rust/pkg/'tests').glob('*.rs')):
            if target.stem!='contract': args+=['--test',target.stem]
        suite(tree,work,stage,'other_targets',args)
    suite(tree,work,stage,'dependent',['exact-engine-origin-development'])
    suite(tree,work,stage,'exact_state',['exact-session-verify','--test','exact_state'])

    stage['passed']=all(not r['exit'] and r['passed'] for r in stage.values())
