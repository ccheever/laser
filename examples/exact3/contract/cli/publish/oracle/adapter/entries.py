from .trace import start as begin_trace,finish,all_entries
"""Run independent observations before injecting one early return per entry."""
import os,re,subprocess,sys,tempfile
def entries(root,work,tree,run,results,adapted):
    src=tree/'contract/cli/src'
    files={name:src/(name+'.rs') for name in ('lib','publication','surface','reach','map')}
    original={name:p.read_text() for name,p in files.items()}
    faults={'publication':{'publish_plan':'Ok(())','publish_plan_output':'Ok(())'},
        'surface':{'arguments':'Ok(None)','keys':'Keys::new()','newer_rust':'None','newer_rust_than':'None','shape':'Ok(())'},
        'reach':{'from_manifest':'Ok(())'}}
    args=['cargo','test','--offline','--locked','-p','contract','--lib','--','--exact','publish_entry_observations']
    try:
        probe=(root/'oracle/adapter/entry.rs').read_text()
        if adapted:
            files['map'].write_text(original['map']+'\n'+(root/'oracle/adapter/mapped.rs').read_text())
            probe=probe.replace('// Map probe.', """
        let actual=map.publish_observe_declarations(&mapped,local,false).unwrap();
        assert_eq!(actual.as_ref().map(|d| (&d.text,d.replay,d.widget_sources.is_some())),
                   expected.as_ref().map(|d| (&d.text,d.replay,d.widget_sources.is_some())));
            """)
            probe=probe.replace('// Source lookup probe.', '''
    let mut edited=crate::compile(include_str!("../../corpus/surface.contract")).unwrap();
    let mut stock=crate::compile(include_str!("../../corpus/surface.contract")).unwrap();
    stock.add_hatch("lookup",5);
    assert!(crate::reach::edit_plan(&mut edited,1,5,b"lookup").is_ok());
    assert_eq!(edited.encode(),stock.encode());
    let lease=crate::reach::SourceLease::new(&sources);
    let (path,origin)=lease.unit(0);
    assert_eq!(path,sources.paths()[0]);
    assert!(std::ptr::eq(origin,&sources.origins[0]));
    let mut diagnostic=errors[0].clone();
    diagnostic.file=Some(decl.as_path().into());
    diagnostic.related=vec![
        crate::RelatedLocation { span:diagnostic.span, file:None, note:"missing".into() },
        crate::RelatedLocation { span:diagnostic.span, file:Some(decl.clone()), note:"explicit".into() }
    ].into_boxed_slice();
    assert_eq!(lease.resolve(diagnostic.clone()), sources.resolve(diagnostic));
    ''')
        files['lib'].write_text(original['lib']+'\n'+probe)
        if adapted:
            for module,guards in faults.items():
                code=original[module]
                for name,value in guards.items():
                    start=code.index('{',code.index('fn '+name+'(') if 'fn '+name+'(' in code else code.index('fn '+name+'<'))+1
                    code=code[:start]+'\nif std::env::var("SKIP_ENTRY").as_deref()==Ok("'+name+'"){return '+value+';}\n'+code[start:]
                files[module].write_text(code)
            from .after import inject
            from pathlib import Path
            inject(src,files)
            code=files['surface'].read_text()
            assert code.count('v.try_reserve_exact(size)')==1
            code=code.replace('v.try_reserve_exact(size)', 'v.try_reserve_exact(if FAIL_LOAN.get(){usize::MAX}else{size})')
            files['surface'].write_text(code+'\n'+(root/'oracle/adapter/boundaries.rs').read_text())
            trace=begin_trace(work)
        label='adapter' if adapted else 'reference'
        output=run(2,label+'_observations',args,tree)
        assert 'test publish_entry_observations ... ok' in output
        if not adapted:return
        assert finish(trace,results['rungs']['2'][-1],all_entries)
        binary=tree/re.search(r'Running unittests src/lib.rs \((.*?)\)',output)[1]
        bounds=run(2,'loan_limits',[binary,'--exact','surface::publish_transport_boundaries'],tree/'contract/cli')
        assert 'test surface::publish_transport_boundaries ... ok' in bounds
        if sys.maxsize>2**32:
            # The library forbids unsafe code. Put the virtual mapping only
            # in a standalone test crate and borrow its actual decoder.
            example=tree/'contract/cli/examples/publish_wide.rs'
            example.parent.mkdir(exist_ok=True)
            decoder=original['surface']
            helpers=decoder[decoder.index('type Args ='):decoder.index('fn read(')]
            body=decoder[decoder.index('fn decode('):decoder.index('pub(super) fn arguments(')]
            try:
                diagnostic=(root/'oracle/adapter/diagnostic.rs').read_text()
                example.write_text((root/'oracle/adapter/wide.rs').read_text()+'\nmod publication { pub mod diagnostic {\n'+diagnostic+'\n}}\n'+helpers+body)
                run(2,'wide_build',['cargo','rustc','--locked','--offline','-p','contract','--example','publish_wide','--',
                    '--extern','cli_k='+str(work/'libcli_k.rlib'),'-L','native='+str(work),'-l','static=publisher','-l','static=seams','-l','static=store','-l','static=edit'],tree)
                result=run(2,'wide_mapping',[Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/publish_wide'])
                assert 'checked 4294967296 bytes' in result
                results['rungs']['2'][-1]['output']=result.strip()
            finally:
                example.unlink(missing_ok=True)
        for setting,reader in ([('RUST_ANSWER',r) for r in ('arguments','keys')]+
                               [('RUST_AFTER',r) for r in sorted(all_entries)]):
            trace=begin_trace(work)
            os.environ[setting]=reader
            try:
                output=run(2,setting.lower()+'_'+reader,[binary,'--exact','publish_entry_observations'],tree/'contract/cli')
            finally:
                del os.environ[setting]
            assert 'test publish_entry_observations ... ok' in output
            proof=results['rungs']['2'][-1]
            proof['command']=setting+'='+reader+' '+proof['command']
            proof['refused']=not finish(trace,proof,all_entries)
            assert proof['refused'] and proof['missed_entries']==['miss-'+reader] and proof['absent_entries']==[reader],proof
        seam_entry=dict(name='diagnostic_faults',command='PUBLISH_SEAM_FAULT=$fault <lib test> --exact publish_entry_observations',cwd='$WORK/tree/contract/cli',refused=[])
        results['rungs']['2'].append(seam_entry)
        seam=(work/'seam_controls.rs').read_text()+(work/'store_controls.rs').read_text()+(work/'edit_controls.rs').read_text()
        for fault in re.findall(r'Ok\("((?:omit|id)_cli_\w+)"\)',seam):
            with tempfile.TemporaryDirectory(dir=work) as tmp:
                p=subprocess.run([binary,'--exact','publish_entry_observations'],cwd=tree/'contract/cli',
                    env=dict(os.environ,PUBLISH_SEAM_FAULT=fault,TMPDIR=tmp),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            (work/(fault+'.log')).write_text(p.stdout)
            assert p.returncode and 'assertion' in p.stdout and 'test publish_entry_observations ... FAILED' in p.stdout, fault
            seam_entry['refused'].append(fault)
        assert len(set(seam_entry['refused']))==20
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
        if adapted:
            for module in faults: (src/("reference_"+module+".rs")).unlink(missing_ok=True)
        for name,path in files.items():
            if path.read_text()!=original[name]:path.write_text(original[name])
