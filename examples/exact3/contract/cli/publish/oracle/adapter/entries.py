"""Run independent observations before injecting one early return per entry."""
import os,re,subprocess,shlex,tempfile
def entries(root,work,tree,run,results,adapted):
    src=tree/'contract/cli/src'
    files={name:src/(name+'.rs') for name in ('lib','publication','surface','reach')}
    original={name:p.read_text() for name,p in files.items()}
    faults={'publication':{'publish_plan':'Ok(())','publish_plan_output':'Ok(())'},
        'surface':{'arguments':'Ok(None)','keys':'Keys::new()','newer_rust':'None','newer_rust_than':'None','shape':'Ok(())'},
        'reach':{'from_manifest':'Ok(())'}}
    args=['cargo','test','--offline','--locked','-p','contract','--lib','--','--exact','publish_entry_observations']
    try:
        files['lib'].write_text(original['lib']+'\n'+(root/'oracle/adapter/entry.rs').read_text())
        if adapted:
            for module,guards in faults.items():
                code=original[module]
                for name,value in guards.items():
                    start=code.index('{',code.index('fn '+name+'(') if 'fn '+name+'(' in code else code.index('fn '+name+'<'))+1
                    code=code[:start]+'\nif std::env::var("SKIP_ENTRY").as_deref()==Ok("'+name+'"){return '+value+';}\n'+code[start:]
                files[module].write_text(code)
        label='adapter' if adapted else 'reference'
        output=run(2,label+'_observations',args,tree)
        assert 'test publish_entry_observations ... ok' in output
        if not adapted:return
        binary=tree/re.search(r'Running unittests src/lib.rs \((.*?)\)',output)[1]
        entry=dict(name='skip_each_adapter',cwd='$WORK/tree/contract/cli',command='SKIP_ENTRY=$entry <lib test> --exact publish_entry_observations',refused=[])
        results['rungs']['2'].append(entry)
        for guards in faults.values():
            for name in guards:
                with tempfile.TemporaryDirectory(dir=work) as tmp:
                    p=subprocess.run([binary,'--exact','publish_entry_observations'],cwd=tree/'contract/cli',
                        env=dict(os.environ,SKIP_ENTRY=name,TMPDIR=tmp),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
                (work/('skip_'+name+'.log')).write_text(p.stdout)
                if not p.returncode or 'assertion' not in p.stdout or 'test publish_entry_observations ... FAILED' not in p.stdout:
                    raise RuntimeError(name+' early return escaped observation: '+p.stdout[-500:])
                entry['refused'].append(name)
        entry['tested']=len(entry['refused'])
        print('adapter bypasses refused',entry['tested'],flush=True)
    finally:
        for name,path in files.items():
            if path.read_text()!=original[name]:path.write_text(original[name])
