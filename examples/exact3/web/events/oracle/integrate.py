import os, shutil, subprocess, re, json
from pathlib import Path as P

adapter=P('oracle/adapter')
def install(work,root,run):
    tree=work/'linked'
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    (tree/"target").mkdir(exist_ok=True)
    src=tree/'web/src'
    base=root/'web/src'
    os.environ['BINDINGS']=str(work/'webevents.rs')
    os.environ['EVENT_LIB_DIR']=str(work)
    run('rustc','--edition=2021','--crate-type=rlib','--crate-name','event_bindings','-O',
        adapter/'lib.rs','-L',work,'-lstatic=webevents','-o',work/'libevent_bindings.rlib')
    build=(root/'web/build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("EVENT_LIB_DIR"));
    println!("cargo:rerun-if-changed={}/libevent_bindings.rlib",env!("EVENT_LIB_DIR"));''')
    (tree/'web/build.rs').write_text(build)
    original=(base/'events.rs').read_text().split('#[rustfmt::skip]')[0]
    for name,const in [('Attachment','ATTACHMENTS'),('Carried','CARRIED')]:
        variants=re.findall(r'    (\w+),',original.split('enum '+name+' {')[1].split('}')[0])
        original+='\nconst '+const+': &['+name+']=&['+','.join(name+'::'+x for x in variants)+'];\n'
    (src/'events.rs').write_text(original+(adapter/'events.rs').read_text())
    for path in adapter.glob('*.rs'):
        if path.stem in ['lib','events']:continue
        code=path.read_text()
        if path.stem=='commands':
            code+='\n#[cfg(test)]\n#[path = "dialog_popover_tests.rs"]'+(base/path.name).read_text().split('#[path = "dialog_popover_tests.rs"]')[1]
        (src/path.name).write_text(code)
    return tree

def integration(work,root,run,report,clean,mode):
    tree=install(work,root,run)
    env=os.environ.copy()
    env['EXACT_ROOT_PUBLICATIONS']=str(tree/'web/tests/control-differential/published-release.json')
    env['NODE_OPTIONS']='--require="'+str(P('../oracle/tempdir.cjs').resolve())+'"'
    failures=[]
    def cargo(label,package,args):
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package]+args
        print(label,cmd,flush=True)
        report['commands'].append(' '.join(cmd))
        log=work/(label+'.log')
        with log.open('w') as f:
            result=subprocess.run(cmd,cwd=tree,stdout=f,stderr=subprocess.STDOUT,env=env)
        text=log.read_text()
        counts=[0,0,0]
        for block in re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',text):
            matches=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',block)
            if matches:counts=[x+int(y) for x,y in zip(counts,matches[-1])]
        row=dict(zip(['passed','failed','ignored'],counts))
        row['exit']=result.returncode
        report['rung3'][label]=row
        print(label,row,flush=True)
        if result.returncode or not counts[0]:
            failures.append(label)
            path=P('oracle/failures')/(label+'.txt')
            detail=re.sub(r'(?m)^test .* \.\.\. (?:ok|ignored.*)\n','',clean(text))
            path.write_text(detail.strip()+'\n')
            row['output']=str(path)
    web='exact-static-web'
    selected=['--test','events','--test','draft','--test','dialog_commands','--test','dynamic_controls']
    if mode=='quick':
        cargo('assigned',web,selected+['--','--include-ignored'])
        cargo('dialogs',web,['--lib','commands::'])
    else:
        cargo('dependent','exact-web-routes-check',[])
        cargo('web',web,[])
        cargo('hourly',web,selected+['--','--ignored'])
    P('integration.json').write_text(json.dumps(report,indent=2)+'\n')
    if failures:raise RuntimeError('Integration failed '+str(failures))
