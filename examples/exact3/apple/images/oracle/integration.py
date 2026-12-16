"""Cargo resolves the unmodified graph. Re-link only this crate and its caller."""
from pathlib import Path
import json, os, re, shutil, subprocess
from call_trace import observe

images='exact-apple-images'
dependent='exact-apple-development'
deps='exact_image_api exact_apple_session exact_apple_inputs exact_engine_api exact_scene=exact_scene_images exact_core_scene=exact_scene serde_json'
devdeps='contract exact_core_engine'
development='exact_style exact_apple_session exact_apple_images exact_engine_api exact_scene exact_session_host exact_loader serde_json exact_core_engine exact_plan exact_schema sha2'

def extern(libs,names):
    flags=[]
    for pair in names.split():
        name,_,lib=pair.partition('=')
        flags.extend(['--extern',name+'='+str(libs[lib or name])])
    return flags

def artifacts(run,tree,native):
    cmd=['cargo','test','--offline','--locked','-p',images]
    if native:
        cmd.extend(['-p',dependent,'--features',images+'/reports'])
        os.environ['RUSTFLAGS']='--cfg exact_native'
    else:
        os.environ.pop('RUSTFLAGS',None)
    result=run(*cmd,'--no-run','--message-format=json',cwd=tree)
    paths=set()
    libs={}
    for line in result.splitlines():
        item=json.loads(line)
        if item['reason']!='compiler-artifact': continue
        for path in item['filenames']:
            if path.endswith(('.rlib','.so','.dylib')):
                paths.add(Path(path).parent)
                libs[item['target']['name']]=path
    flags=['rustc','--edition=2021','-Awarnings',*[f'-Ldependency={p}' for p in sorted(paths)]]
    if native: flags+=['--cfg','exact_native']
    return cmd,flags,libs

def results(log):
    tests=sorted(re.findall(r'^test ([^ ]+) \.\.\. (ok|ignored)',log,re.M))
    assert tests and 'FAILED' not in log,log[-500:]
    return tests

def stage(tree,work):
    site=work/'apple/images'
    shutil.copytree(tree/'apple/images',site)
    for folder in ['src','tool']:
        (site.parent/folder).symlink_to(tree/'apple'/folder,target_is_directory=True)
    return site

def integrated(run,work,tree,site,native):
    cmd,flags,libs=artifacts(run,tree,native)
    stock=results(run(*cmd,'--','--test-threads=1',cwd=tree))
    folder=work/('native' if native else 'default')
    folder.mkdir()
    os.environ['CARGO_MANIFEST_DIR']=str(tree/'apple/images')
    os.environ['OUT_DIR']=str(work/'adapter_out')
    args=[*flags,'--crate-name','exact_apple_images','-L',work,'-lstatic=images','-lstatic=store',
          *extern(libs,deps),site/'src/lib.rs']
    if native: args+=['--cfg','feature="reports"']
    run(*args,'--test',*extern(libs,devdeps),'-o',folder/'suite')
    actual,trace=observe(run,folder,folder/'suite',tree/'apple/images',results)
    counts={'calls':{'images':trace},'images':sum(t=='ok' for _,t in actual),'ignored':sum(t=='ignored' for _,t in actual)}
    if native:
        case,=[case for case,ops in trace.items() if 'store.pair_rows' in ops]
        p=subprocess.run([folder/'suite','--exact',case],capture_output=True,text=True,
                         cwd=tree/'apple/images',env={**os.environ,'AIM_REPLY':'store.pair_rows'})
        assert p.returncode and case+' ... FAILED' in p.stdout,(p.stdout,p.stderr)
        counts['altered_pair_nodes_refused']=case
        lib=folder/'libexact_apple_images.rlib'
        run(*args,'--crate-type=rlib','-o',lib)
        libs['exact_apple_images']=lib
        for name,source,uses,manifest in [
            ('gestures',site/'tests/gesture_reorder_abi.rs',deps+' exact_apple_images',tree/'apple/images'),
            ('development',tree/'apple/development/src/lib.rs',development,tree/'apple/development')]:
            os.environ['CARGO_MANIFEST_DIR']=str(manifest)
            run(*flags,'--test',source,*extern(libs,uses),'-L',work,'-o',folder/name)
            other,counts['calls'][name]=observe(run,folder,folder/name,manifest,results)
            counts[name]=sum(t=='ok' for _,t in other)
            assert counts[name]>0
            actual.extend(other)
    assert sorted(actual)==stock,(set(stock)-set(actual),set(actual)-set(stock))
    return counts

def native_reference(tree,commands):
    """Record the upstream compile failure separately from passing configurations."""
    cmd=['cargo','test','--offline','--locked','--no-run','-p',images]
    commands.append('RUSTFLAGS="--cfg exact_native" (in $RUST_TREE) '+' '.join(cmd))
    p=subprocess.run(cmd,cwd=tree,capture_output=True,text=True,
                     env=dict(os.environ,RUSTFLAGS='--cfg exact_native'))
    codes=re.findall(r'^error\[(E\d+)\]',p.stderr,re.M)
    if not p.returncode:
        raise RuntimeError('Native reference now builds. Add it to the integration matrix.')
    if set(codes)!={'E0308','E0502'} or 'input_order_tests.rs' not in p.stderr or 'navigation_tests.rs' not in p.stderr:
        raise RuntimeError(p.stderr[-3000:])
    print('Upstream native without reports failed:',codes,flush=True)
    return dict(status='failed',exit=p.returncode,diagnostics=codes,output='oracle/native-errors.txt')

def bypass(run,work,site,tree,commands):
    """Build one negative binary. Disable only the selected operation per invocation."""
    _,flags,libs=artifacts(run,tree,False)
    folder=work/'negative_tree'
    path=stage(tree,folder)
    shutil.copytree(site,path,dirs_exist_ok=True)
    checks=[
        ('export','export.rs','let mut dst =','Err("skipped".into())',
         'export::tests::seeded_missing_and_duplicate_native_export_anchors_are_refused'),
        ('constructor','src/entry_host.rs','let registry = links','ptr::null_mut()',
         'report_identity_tests::replacement_refuses_image_reports_from_a_different_session_number'),
        ('publication','src/entry_host.rs','match k::aim_publication','ptr::null_mut()',
         'report_identity_tests::replacement_refuses_image_reports_from_a_different_session_number'),
        ('finish_take','src/lib.rs','match k::aim_finish_take','ptr::null_mut()',
         'report_identity_tests::replacement_refuses_image_reports_from_a_different_session_number'),
        ('projection','src/scene_bridge.rs','assert!(k::aim_images','Err("skipped".into())',
         'report_identity_tests::replacement_refuses_image_reports_from_a_different_session_number'),
        ('ack','src/entry_host.rs','match k::aim_finish_entry(tag','false',
         'report_identity_tests::replacement_refuses_image_reports_from_a_different_session_number'),
        ('input','src/input.rs','last = k::aim_input_step','false',
         'scroll_tests::companion_edit_refuses_a_full_engine_queue_at_post'),
        ('read','src/admission.rs','let mut diagnostic =','Err("skipped".into())',
         'scroll_tests::companion_edit_refuses_a_full_engine_queue_at_post'),
        ('shown','src/lib.rs','if !k::aim_post(admission::same(self.pending.shown(),shown),SKIP_TARGET','false',
         'scroll_tests::companion_press_precedes_later_engine_inputs_even_at_capacity'),
        ('scroll','src/lib.rs','let action=k::aim_scroll_step(','false',
         'scroll_tests::image_scrollend_batch_keeps_surviving_targets_only'),
        ('size','src/scene_bridge.rs','let op = k::aim_batch(','Verdict::Idle',
         'report_identity_tests::replacement_refuses_image_reports_from_a_different_session_number')]
    for key,file,anchor,answer,_ in checks:
        src=path/file
        text=src.read_text()
        assert text.count(anchor)==1,anchor
        stop='if std::env::var_os("SKIP_'+key+'").is_some(){return '+answer+';}\n'
        src.write_text(text.replace(anchor,stop+anchor))
    os.environ['CARGO_MANIFEST_DIR']=str(tree/'apple/images')
    exe=work/'negative'
    run(*flags,'--test','--crate-name','exact_apple_images','-L',work,'-lstatic=images','-lstatic=store',
        *extern(libs,deps+' '+devdeps),path/'src/lib.rs','-o',exe)
    refused={}
    for key,_,_,_,test in checks:
        flag='SKIP_'+key
        commands.append(flag+'=1 $BUILD/negative --exact '+test)
        p=subprocess.run([exe,'--exact',test],capture_output=True,text=True,cwd=tree/'apple/images',
                         env={**os.environ,flag:'1'})
        assert p.returncode and test+' ... FAILED' in p.stdout,(p.stdout,p.stderr)
        refused[key]=test
    from call_trace import stock
    dependent={}
    for op,(key,_) in stock.items():
        test=refused[key]
        commands.append('AIM_REPLY='+op+' $BUILD/negative --exact '+test)
        p=subprocess.run([exe,'--exact',test],capture_output=True,text=True,cwd=tree/'apple/images',
                         env={**os.environ,'AIM_REPLY':op})
        assert p.returncode==101 and test+' ... FAILED' in p.stdout,(op,p.stdout,p.stderr)
        dependent[op]=test
    return refused,dependent

def failed_names(log):
    return sorted(re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M))

def ignored(tree,work,commands):
    """Compare both opt-in failures verbatim after dropping variable paths and thread IDs."""
    runs=[['cargo','test','--offline','--locked','-p',images,'--lib','--'],[str(work/'default/suite')]]
    saved=Path('oracle/ignored-errors.txt').read_text()
    failures={}
    for arm,cmd in zip(('rust','mixed'),runs):
        cmd+=['--ignored','--test-threads=1']
        commands.append(' '.join(cmd).replace(str(work),'$BUILD'))
        p=subprocess.run(cmd,cwd=tree/'apple/images',capture_output=True,text=True)
        report=p.stdout[p.stdout.index('running '):].split('test result:')[0].strip()
        report=re.sub(r' \(\d+\) panicked',' panicked',report.replace(str(work)+'/',''))
        names=failed_names(report)
        assert names and p.returncode==101,p.stdout[-2000:]
        if arm=='rust': stock=names
        assert names==stock,(names,stock)
        assert report==saved.strip(),p.stdout[-2000:]
        failures[arm]=len(names)
    return dict(status='failed',stock_failures=stock,**failures,output='oracle/ignored-errors.txt')

def entry_probe(run,tree,work,site,output,commands,*,harvest=False):
    """Differential extension alongside the stock suite, on fresh copies."""
    _,flags,libs=artifacts(run,tree,True)
    manifest=tree/'apple/images'
    os.environ['CARGO_MANIFEST_DIR']=str(manifest)
    answers=[]
    queries=[]
    skips=[
        ('native','input.rs','last = k::aim_native_step(', 'return true;'),
        ('field','entry_host.rs','last = k::aim_field_step(', 'return true;'),
        ('field_search','lib.rs','let mut iter=self.pending.iter();', 'return false;'),
        ('dialog','entry_host.rs','let len = k::aim_dialog_list(', 'return Ok(());'),
        ('source','lib.rs','let value=match k::aim_source_slot(', '*count=0;return b"".as_ptr();'),
    ]
    for name,out in [('reference','stock_out'),('mixed','adapter_out')]:
        folder=work/('entry_'+name)
        root=stage(tree,folder)
        if name=='mixed':
            shutil.copytree(site,root,dirs_exist_ok=True)
            for key,file,anchor,answer in skips:
                path=root/'src'/file
                data=path.read_text()
                assert data.count(anchor)==1,anchor
                early='if std::env::var_os("OMIT_'+key+'").is_some(){'+answer+'}\n'
                path.write_text(data.replace(anchor,early+anchor))
        entry=root/'src/entries.rs'
        text=entry.read_text().rstrip()
        assert text.endswith('}')
        live=('crate::admission::live(g,wanted)' if name=='mixed' else 'g==Some(wanted)')
        helper='fn audit_live(g:Option<u32>,wanted:u32)->bool{'+live+'}\n'
        deliver='crate::entry_host::deliver' if name=='mixed' else 'crate::captured::deliver_dialog_commands'
        helper+='use '+deliver+' as audit_deliver;\n'
        # Count the read-only privacy lookup in each of the five field
        # fixtures. Only these disposable probes carry instrumentation.
        field=root/'src'/('input.rs' if name=='mixed' else 'lib.rs')
        body=field.read_text()
        assert body.count('fn shown_field_secure(')==1
        at=body.index('{',body.index('fn shown_field_secure('))+1
        field.write_text(body[:at]+'println!("QUERY field");'+body[at:])
        probe=Path('oracle/entry_probe.rs').read_text()
        start='let ok = if tag == 0 {'
        end='if tag == 3 {\n                println!'
        assert probe.count(start)==probe.count(end)==1
        probe=probe.replace(start,'println!("QUERY start {tag}");'+start)
        probe=probe.replace(end,'println!("QUERY end");'+end)
        entry.write_text(text[:-1]+helper+probe+'}\n')
        os.environ['OUT_DIR']=str(work/out)
        link=['-L',work,'-lstatic=images','-lstatic=store'] if name=='mixed' else []
        exe=folder/'entries'
        run(*flags,'--test','--cfg','feature="reports"','--crate-name','exact_apple_images',*link,
            *extern(libs,deps+' '+devdeps),root/'src/lib.rs','-o',exe)
        log=folder/'entry.calls'
        if name=='mixed': os.environ['AIM_OBSERVED']=str(log)
        try:
            data=run(exe,'audit_image_entries','--nocapture','--test-threads=1',cwd=manifest)
        finally:
            os.environ.pop('AIM_OBSERVED',None)
        rows=[line.split('OBS ',1)[1] for line in data.splitlines() if 'OBS ' in line]
        assert rows,data
        answers.append(rows)
        trace=re.findall(r'QUERY start (\d+)\n(.*?)QUERY end',data,re.S)
        assert [int(i) for i,_ in trace]==list(range(5)),trace
        queries.append([calls.count('QUERY field') for _,calls in trace])
        (output/(name+'-entries.txt')).write_text('\n'.join(rows)+'\n')
    assert answers[0]==answers[1],(answers[0],answers[1])
    rev,=[r.split() for r in answers[0] if r.startswith('revision ')]
    assert rev[1]=='true' and rev[2]==rev[3] and int(rev[3])>2,rev
    assert queries[0]==queries[1]==[0,1,0,0,0],queries
    if not harvest:
        assert answers[0]==Path('oracle/entries.txt').read_text().splitlines()
    calls=sorted({line.split('\t')[1] for line in log.read_text().splitlines()})
    required={'store.header','store.load','store.enqueue','store.release','store.identity','store.remember','aim_field_step','aim_presented','aim_field_search','aim_dialog_list','aim_native_step','aim_source_slot'}
    assert required.issubset(calls),required-set(calls)
    tiny=folder/'tiny.calls'
    os.environ.update(AIM_TINY_PARTS='1',AIM_OBSERVED=str(tiny))
    try:
        data=run(exe,'audit_image_entries','--nocapture','--test-threads=1',cwd=manifest)
    finally:
        del os.environ['AIM_TINY_PARTS'],os.environ['AIM_OBSERVED']
    parts=[line.split('OBS ',1)[1] for line in data.splitlines() if 'OBS ' in line]
    assert parts==answers[0]
    assert '\tstore.part\n' in tiny.read_text()
    assert 'store.inline_payload' in calls
    refused=[]
    for key,*_ in skips:
        flag='OMIT_'+key
        args=[exe,'audit_image_entries','--nocapture','--test-threads=1']
        commands.append(flag+'=1 '+' '.join(map(str,args)).replace(str(work),'$BUILD'))
        p=subprocess.run(args,cwd=manifest,capture_output=True,text=True,env={**os.environ,flag:'1'})
        rows=[line.split('OBS ',1)[1] for line in p.stdout.splitlines() if 'OBS ' in line]
        assert rows and rows!=answers[0],(key,p.stdout,p.stderr)
        if p.returncode:
            assert p.returncode==101 and 'audit_image_entries' in p.stderr and 'assertion' in p.stderr,p.stderr
        refused.append(key)
    from call_trace import replies
    changes={}
    for op in replies:
        commands.append('AIM_REPLY='+op+' '+' '.join(map(str,args)).replace(str(work),'$BUILD'))
        p=subprocess.run(args,cwd=manifest,capture_output=True,text=True,
                         env={**os.environ,'AIM_REPLY':op})
        if op=='aim_dialog_list':
            assert p.returncode==101 and 'audit_image_entries' in p.stderr,p.stderr
            assert 'left: [(6, false)]' in p.stderr and 'right: [(6, true)]' in p.stderr,p.stderr
            changes[op]=1
            continue
        assert not p.returncode,(op,p.stderr[-500:],p.stdout[-250:])
        rows=[line.split('OBS ',1)[1] for line in p.stdout.splitlines() if 'OBS ' in line]
        assert len(rows)==len(answers[0]) and rows!=answers[0],('ignored K reply',op)
        delta=[(a,b) for a,b in zip(answers[0],rows) if a!=b]
        if op=='apple_revision_loan':
            assert len(delta)==1,delta
            a,b=delta[0]
            assert a.startswith('revision true '),a
            matched,total=map(int,a.split()[-2:])
            assert matched==total and b==f'revision true {total-1} {total}',delta
        if op=='store.load':
            parked=[(a,b) for a,b in delta if a.startswith('parked ')]
            assert len(parked)==1 and 'needle-parked' in parked[0][0],delta
            assert parked[0][0].replace('needle-parked','Xeedle-parked')==parked[0][1],parked
        if op=='aim_read':
            assert delta==[('read [255] Err("invalid utf-8 sequence of 1 bytes from index 0")',
                            'read [255] Err("changed")'),
                           ('read [97, 240, 159, 152, 128] Ok("a😀")',
                            'read [97, 240, 159, 152, 128] Err("changed")'),
                           ('field-error "invalid utf-8 sequence of 1 bytes from index 0"',
                            'field-error "changed"')],delta
        if op=='aim_live':
            assert delta==[('live Some(5) false','live Some(5) true')],delta
        changes[op]=len(delta)
    return dict(records=len(answers[0]),windowed=len(parts),part_width=3,privacy_lookups=queries[0],revision_rows=int(rev[3]),calls=calls,bypass_refused=refused,changed_results=changes)
