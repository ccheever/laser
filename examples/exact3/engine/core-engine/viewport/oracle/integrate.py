import os,re,subprocess
from adapter.install import install
from workspace import package

def counts(out):
    totals=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',out)
    return dict(passed=sum(int(a) for a,b in totals),ignored=sum(int(b) for a,b in totals))

def integration(rust,work,abi,stage):
    tree=work/'tree'
    install(rust,tree,abi)
    def test(name,args,cwd=tree,blocked=False):
        cmd=['cargo','test','--offline','--locked','-p',*args]
        print(name,*cmd,flush=True)
        log=work/(name+'.log')
        with log.open('w') as stream:
            p=subprocess.run(cmd,cwd=cwd,stdout=stream,stderr=subprocess.STDOUT)
        output=log.read_text()
        result=stage[name]=dict(command=' '.join(cmd),exit=p.returncode,**counts(output))
        if p.returncode:
            marker='error[E0063]: missing field `clipboard` in initializer of `Links`'
            if blocked and marker in output and 'core-link/tests/fixtures/body.expr:1:1' in output and re.findall(r'error\[E[0-9]+\]',output)==['error[E0063]']:
                result['blocker']=output[output.index(marker):].split('For more information')[0].strip()
            else:
                result['failure']=output[-2500:]
        print(result,flush=True)
        return output
    engine='exact-core-engine'
    out=test('layout',[engine,'--features','development','--test','layout_env_1245'])
    cases=[x.split('\t')[0] for x in (work/'capture.tsv').read_text().splitlines()]
    stage['assigned_passes']=sum('test '+x+' ... ok' in out for x in set(cases))
    test('worker',['exact-engine-worker'])
    test('engine',[engine],blocked=True)
    if stage['engine']['exit']:
        args=[engine,'--lib']
        for target in sorted((rust/package/'tests').glob('*.rs')):
            if target.stem!='contract': args+=['--test',target.stem]
        test('other_targets',args)
        test('stock_contract',[engine,'--test','contract'],rust,True)
    stage['passed']=not stage['engine']['exit'] and not stage['worker']['exit'] and not stage['layout']['exit']
    if any('failure' in row for row in stage.values() if isinstance(row,dict)):
        raise ValueError('unexpected integrated test failure')
    assert stage['assigned_passes']==len(set(cases)) and stage['worker']['passed']
    # Make the actual adapter skip K and require a failed Rust assertion.
    source=tree/package/'src/viewport.rs'
    code=source.read_text()
    start=code.index('    let mut dst=[0;3];',code.index('pub(super) fn sample('))
    end=code.index('\n}',start)
    try:
        source.write_text(code[:start]+'    Ok(None)'+code[end:])
        cmd=['cargo','test','--offline','--locked','-p',engine,'--features','development','--test','layout_env_1245','root_lengths::']
        p=subprocess.run(cmd,cwd=tree,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/'bypass.log').write_text(p.stdout)
        refused=p.returncode!=0 and 'test result: FAILED.' in p.stdout and 'root_lengths::' in p.stdout
        stage['skipped_sample']=dict(command=' '.join(cmd),exit=p.returncode,refused=refused)
        assert refused,p.stdout[-1200:]
    finally:
        source.write_text(code)
