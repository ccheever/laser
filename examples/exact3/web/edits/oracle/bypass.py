"""Individually bypass each Rust-facing entry in a scratch build.

Run the real consumer test or compare the private capture to the reference
harvest. One compilation with runtime switches keeps all controls identical.
"""
import json, os, re, shutil, subprocess
from integration import runner, cargo, web
from join import root

fast='paint_preparation_visits_only_changed_style_records'
restore='inherited_paint_dial_lowers_only_its_readers_in_candidate_order'
capture='web_edits_capture'
faults={
    'paint_ranges':{'literal':('None',fast),'serialize':('s.serialize_unit()',fast)},
    'paint_parts':{'part_rule':('Ok(())',capture),'surface_paint':('Ok(())',capture)},
    'paint_edit':{
        'direct_omitted_color':('None',capture),'literal_color':('false',capture),
        'eligible':('false',capture),'changed_paint':('Err("disabled")',capture),
        'apply':('()',fast),'record':('()',fast),'finish':('Update::Replace(None)',fast),
        'delta':('Err("disabled")',fast),'author_color':('Err("disabled")',restore),
    },
}

def controls(work,dest,lib):
    src=dest/'web/src'
    originals={}
    module=src/'paint_edit/capture.rs'
    module.parent.mkdir(exist_ok=True)
    # Only the private changed-binding return representation differs.
    code=(root/'oracle/capture.rs').read_text()
    code=code.replace('m.into_keys().collect::<Vec<_>>()',
        'm.0.iter().enumerate().filter_map(|(i,&v)| (v!=0).then_some(i)).collect::<Vec<_>>()')
    assert 'm.into_keys()' not in code
    module.write_text("use exact_plan::BindingKind;\n"+code)
    shutil.copyfile(root/'oracle/adapter/paint_loan.rs',module.with_name('paint_loan.rs'))
    env=dict(os.environ,TMPDIR=str(work),RUST_TEST_THREADS='1',
             RUSTC_WRAPPER=str(root/'oracle/adapter/wrapper.py'),WEB_RLIB=str(lib),
             WEB_CAPTURE=str(work/'bypass.json'),
             NODE_OPTIONS='--require="'+str(root.parent/'oracle/tempdir.cjs')+'"')
    def probe(test, skip=''):
        args=['--test','paint_edits'] if test==fast else ['--lib']
        cmd=runner()+cargo+[web,*args,'--',test]
        path=work/('bypass-'+(skip or test)+'.log')
        data=work/'bypass.json'
        data.unlink(missing_ok=True)
        with path.open('w') as f:
            p=subprocess.run(cmd,cwd=dest,env=dict(env,WEB_EDITS_SKIP=skip),stdout=f,stderr=subprocess.STDOUT)
        log=path.read_text(errors='replace')
        if 'running 1 test' not in log or 'test result:' not in log:
            raise RuntimeError(log[-1900:])
        if p.returncode:
            assert '1 failed' in log and test in log
            return 'test failed'
        if test==capture and data.read_bytes()!=(root/'oracle/paint.json').read_bytes():
            return 'harvest differed'
        return 'matched'
    results={}
    try:
        for name,items in faults.items():
            path=src/(name+'.rs')
            originals[path]=path.read_text()
            s=originals[path]
            for fn,(ret,_) in items.items():
                pattern=r'(\bfn '+fn+r'\b[^{]+\{)'
                s,n=re.subn(pattern,lambda m:m[0]+'\nif std::env::var("WEB_EDITS_SKIP").as_deref()==Ok("'+fn+'"){return '+ret+';}\n',s)
                assert n==1,fn
            if name=='paint_edit':
                s+='\n#[cfg(test)] mod capture;\n'
            path.write_text(s)
        for test in (capture,fast,restore):
            assert probe(test)=='matched',test
        for items in faults.values():
            for fn,(_,test) in items.items():
                result=probe(test,fn)
                print('skip',fn,result,flush=True)
                results[fn]=dict(test=test,outcome=result)
        return dict(command='cargo test --offline --locked --no-fail-fast -p exact-static-web (--lib or --test paint_edits) -- <test>',
                    controls=[capture,fast,restore],skips=results)
    finally:
        for path,s in originals.items():
            path.write_text(s)
        module.unlink()
        module.with_name('paint_loan.rs').unlink()
