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
    # Also change answers below the adapter. A bridge that substitutes
    # the original Rust answer would mask this fault and fail the gate.
    bindings=tree/package/'viewport-k/lib.rs'
    original=bindings.read_text()
    controls={
        'ce_sample':('Ok(1)','root_lengths::'),
        'ce_resize_with_sample':('Ok(16)','root_lengths::'),
        'ce_resize_viewport':('Ok(16)','root_lengths::'),
        'ce_resize_with_insets':('Ok(16)','fixed_window_padding_refreshes'),
        'ce_viewport_sample':('Ok(true)','preferences::'),
        'ce_update_controller_regions':('Ok(16)','container_units::'),
        'ce_viewport_turn':('Ok(0)','root_lengths::'),
        'ce_viewport_finish':('Ok(16)','root_lengths::'),
    }
    def inject(text,entries):
        for name,(result,_) in entries.items():
            marker='fn '+name+('(' if name!='resize_viewport' else '<')
            start=text.index('{',text.index(marker))+1
            skip='\n        if std::env::var("CE_VIEWPORT_SKIP").as_deref()==Ok("'+name+'"){return '+result+';}\n'
            text=text[:start]+skip+text[start:]
        return text
    cmd=['cargo','test','--offline','--locked','-p','exact-core-engine','--features','development',
         '--test','layout_env_1245','--no-run','--message-format=json']
    info=stage['bypass']=dict(command=' '.join(cmd),refused=[])
    try:
        source.write_text(inject(code,probes))
        bindings.write_text(inject(original,controls))
        p=subprocess.run(cmd,cwd=tree,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/'negative-build.log').write_text(p.stdout)
        assert not p.returncode,p.stdout[-1500:]
        artifacts=[json.loads(line) for line in p.stdout.splitlines() if line.startswith('{')]
        binary,=[Path(a['executable']) for a in artifacts if a.get('executable') and a['target']['name']=='layout_env_1245']
        # Prove the same binary passes with the fault disabled.
        p=subprocess.run([binary],cwd=tree/package,env=dict(os.environ,CE_VIEWPORT_SKIP=''),
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/'negative-baseline.log').write_text(p.stdout)
        info['baseline']=counts(p.stdout)
        assert not p.returncode and info['baseline']['passed']==stage['layout']['passed'],p.stdout[-1500:]
        for name,(_,case) in {**probes,**controls}.items():
            p=subprocess.run([binary,case],cwd=tree/package,env=dict(os.environ,CE_VIEWPORT_SKIP=name),
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            (work/('skip-'+name+'.log')).write_text(p.stdout)
            assert p.returncode and 'test result: FAILED.' in p.stdout and case in p.stdout,(name,p.stdout[-1000:])
            info['refused'].append(dict(method=name,filter=case,exit=p.returncode,
                                        layer='binding' if name in controls else 'adapter'))
            print('Rejected bypass',name,flush=True)
    finally:
        source.write_text(code)
        bindings.write_text(original)
    info['restored']=source.read_text()==code and bindings.read_text()==original
    assert info['restored']
