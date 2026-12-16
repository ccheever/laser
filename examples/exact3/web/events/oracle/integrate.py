import os, shutil, subprocess, re, json
from pathlib import Path as P

adapter=P('oracle/adapter')
def build_bindings(work,run):
    bindings=(work/'webevents.rs').read_text()
    observed,n=re.subn(r'(pub fn (web_\w+)\(.*?\) -> Result<\w+, LaserError> \{)',
        lambda m:m[1]+'crate::record_event_call("'+m[2]+'");',bindings)
    assert n
    from answers import instrument
    observed=instrument(observed)
    (work/'observed.rs').write_text(observed+'\n'+P('oracle/observe.rs').read_text())
    os.environ['BINDINGS']=str(work/'observed.rs')
    os.environ['EVENT_LIB_DIR']=str(work)
    run('rustc','--edition=2021','--crate-type=rlib','--crate-name','event_bindings','-O',
        adapter/'lib.rs','-L',work,'-lstatic=webevents','-o',work/'libevent_bindings.rlib')

def install(work,root,run):
    tree=work/'linked'
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    (tree/"target").mkdir(exist_ok=True)
    src=tree/'web/src'
    base=root/'web/src'
    shutil.copyfile('../shared/adapter/plan_view.rs',src/'event_view.rs')
    (src/'lib.rs').write_text((base/'lib.rs').read_text()+'\npub(crate) use events::event_view;\n')
    build_bindings(work,run)
    build=(root/'web/build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("EVENT_LIB_DIR"));
    println!("cargo:rerun-if-changed={}/libevent_bindings.rlib",env!("EVENT_LIB_DIR"));''')
    # A prebuilt stock publisher can share the linked target directory.
    # Distinct build-script paths force Cargo to resolve the K search path.
    manifest=(root/'web/Cargo.toml').read_text().replace('[package]', '[package]\nbuild = "events_linked_build.rs"')
    (tree/'web/Cargo.toml').write_text(manifest)
    (tree/'web/build.rs').write_bytes((root/'web/build.rs').read_bytes())
    (tree/'web/events_linked_build.rs').write_text(build)
    original=(base/'events.rs').read_text().split('#[rustfmt::skip]')[0]
    for name,const in [('Attachment','ATTACHMENTS'),('Carried','CARRIED')]:
        variants=re.findall(r'    (\w+),',original.split('enum '+name+' {')[1].split('}')[0])
        original+='\nconst '+const+': &['+name+']=&['+','.join(name+'::'+x for x in variants)+'];\n'
    (src/'events.rs').write_text(original+(adapter/'events.rs').read_text())
    for path in adapter.glob('*.rs'):
        if path.stem in ['lib','events','value']:continue
        code=path.read_text()
        if path.stem=='tooltip':code+='\n'+(adapter/'value.rs').read_text()
        if path.stem=='commands':
            code+='\n#[cfg(test)]\n#[path = "dialog_popover_tests.rs"]'+(base/path.name).read_text().split('#[path = "dialog_popover_tests.rs"]')[1]
        (src/path.name).write_text(code)
    return tree

def integration(work,root,run,report,clean,mode,checkpoint=None):
    from status import totals
    tree=install(work,root,run)
    if mode=='check':
        from direct import direct
        first=len(report['commands'])
        report['rung2']['direct']=direct(root,work,run)
        checkpoint('direct',['direct'],first)
    for name in ('tests/events','tests/draft','tests/dynamic_controls','tests/dialog_commands','src/dialog_popover_tests'):
        path='web/'+name+'.rs'
        assert (tree/path).read_bytes()==(root/path).read_bytes()
    assert (root/'web/src/commands.rs').read_text().split('#[path = "dialog_popover_tests.rs"]')[1] in (tree/'web/src/commands.rs').read_text()
    env=os.environ.copy()
    env["CARGO_TARGET_DIR"]=str(work/"linked-build")
    env['EXACT_ROOT_PUBLICATIONS']=str(tree/'web/tests/control-differential/published-release.json')
    env['NODE_OPTIONS']='--require="'+str(P('../oracle/tempdir.cjs').resolve())+'"'
    failures=[]
    def cargo(label,package,args):
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package]+args
        print(label,cmd,flush=True)
        report['commands'].append(' '.join(cmd))
        log=work/(label+'.log')
        trace=work/('calls-'+label)
        if label in ('assigned','dialogs','press'):
            if trace.exists():shutil.rmtree(trace)
            trace.mkdir()
            env['EVENT_CALLS']=str(trace)
        with log.open('w') as f:
            result=subprocess.run(cmd,cwd=tree,stdout=f,stderr=subprocess.STDOUT,env=env)
        text=log.read_text()
        row=totals(text)
        if env.pop('EVENT_CALLS',None):
            calls={}
            for path in sorted(trace.iterdir()):
                for line in path.read_text().splitlines():
                    case,fn=line.split('\t')
                    calls.setdefault(case,set()).add(fn)
            report.setdefault('calls',{})[label]={k:sorted(calls[k]) for k in sorted(calls)}
        row['exit']=result.returncode
        report['rung3'][label]=row
        print(label,row,flush=True)
        if result.returncode or not row['passed']:
            failures.append(label)
            path=P('oracle/failures')/(label+'.txt')
            detail=re.sub(r'(?m)^test .* \.\.\. (?:ok|ignored.*)\n','',clean(text))
            path.write_text('\n'.join(s.rstrip() for s in detail.strip().splitlines())+'\n')
            row['output']=str(path)
    web='exact-static-web'
    selected=['--test','events','--test','draft','--test','dialog_commands','--test','dynamic_controls']
    if mode!='quick':
        cargo('dependent','exact-web-routes-check',[])
    if mode not in ('quick','linked'):
        cargo('web',web,[])
        cargo('hourly',web,selected+['--','--ignored'])
    cargo('assigned',web,selected+['--','--include-ignored'])
    cargo('dialogs',web,['--lib','commands::','--','--include-ignored'])
    if mode=='check':
        from repro import examples
        first=len(report['commands'])
        report['rung2']['provider_examples']=examples(work,(work/'webevents.lsrk').read_text(),run)
        checkpoint('repro',['provider_examples'],first)
    if mode in ('check','linked','integration'):
        cargo('press',web,['--test','native_controls'])
    if mode=='linked':
        cargo('hourly',web,selected+['--','--ignored'])
        P('linked.json').write_text(json.dumps(report,indent=2)+chr(10))
        if failures:raise RuntimeError('Linked tests failed '+str(failures))
        return
    P('integration.json').write_text(json.dumps(report,indent=2)+'\n')
    if mode!='quick':
        from controls import controls
        controls(root,work,report,clean)
        P('integration.json').write_text(json.dumps(report,indent=2)+'\n')
    if mode!='check' and failures:raise RuntimeError('Integration failed '+str(failures))

def compare_runs(work,root,report,clean):
    """Repeat stock controls for the latest complete linked run only."""
    from status import totals
    from controls import controls
    linked=json.loads(P('integration.json').read_text())
    for name in ('rust_pin','compiler_pin','rustc','host','source_sha256'):
        assert linked[name]==report[name],name
    assert set(linked['rung3'])=={'web','dependent','assigned','dialogs','press','hourly'}
    for label,row in linked['rung3'].items():
        text=(work/(label+'.log')).read_text()
        assert all(row[k]==v for k,v in totals(text).items())
    controls(root,work,linked,clean)
    P('integration.json').write_text(json.dumps(linked,indent=2)+'\n')
    if any(row['exit'] for row in linked['rung3'].values()):
        raise RuntimeError('Integration remains red')
