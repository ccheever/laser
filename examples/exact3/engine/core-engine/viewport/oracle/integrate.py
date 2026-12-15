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
    bypass(tree,work,stage)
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

def bypass(tree,work,stage):
    # Compile a single disposable negative-control binary. Each run skips
    # one bridge, with all other engine methods and tests unchanged.
    import json
    from pathlib import Path
    source=tree/package/'src/viewport.rs'
    code=source.read_text()
    probes={
        'sample':('Ok(None)','root_lengths::'),
        'resize_with_sample':('Verdict::AppRefused','root_lengths::'),
        'resize_viewport':('Verdict::AppRefused','root_lengths::'),
        'resize_with_insets':('Verdict::AppRefused','fixed_window_padding_refreshes'),
        'viewport_sample':('ViewportSample::default()','preferences::'),
        'update_owner':('Verdict::AppRefused','container_units::'),
        'update_owner_with_keyboard':('Verdict::AppRefused','container_units::'),
        'report_owner':('Verdict::AppRefused','container_units::'),
    }
    negative=code
    for name,(result,_) in probes.items():
        marker='fn '+name+('(' if name!='resize_viewport' else '<')
        start=negative.index('{',negative.index(marker))+1
        skip='\n        if std::env::var("CE_VIEWPORT_SKIP").as_deref()==Ok("'+name+'"){return '+result+';}\n'
        negative=negative[:start]+skip+negative[start:]
    cmd=['cargo','test','--offline','--locked','-p','exact-core-engine','--features','development',
         '--test','layout_env_1245','--no-run','--message-format=json']
    info=stage['bypass']=dict(command=' '.join(cmd),refused=[])
    try:
        source.write_text(negative)
        p=subprocess.run(cmd,cwd=tree,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/'negative-build.log').write_text(p.stdout)
        assert not p.returncode,p.stdout[-1500:]
        artifacts=[json.loads(line) for line in p.stdout.splitlines() if line.startswith('{')]
        binary,=[Path(a['executable']) for a in artifacts if a.get('executable') and a['target']['name']=='layout_env_1245']
        for name,(_,case) in probes.items():
            p=subprocess.run([binary,case],cwd=tree/package,env=dict(os.environ,CE_VIEWPORT_SKIP=name),
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            (work/('skip-'+name+'.log')).write_text(p.stdout)
            assert p.returncode and 'test result: FAILED.' in p.stdout and case in p.stdout,(name,p.stdout[-1000:])
            info['refused'].append(dict(method=name,filter=case,exit=p.returncode))
            print('Rejected bypass',name,flush=True)
    finally:
        source.write_text(code)
