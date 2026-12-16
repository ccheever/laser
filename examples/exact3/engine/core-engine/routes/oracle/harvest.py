import observe as extra_probes
import os, re, shutil, subprocess
from pathlib import Path as P

pkg=P('engine/core-engine')
native='--cfg exact_native --cfg exact_typography --cfg exact_scene_admission --cfg exact_dialogs'

def write(path,body):
    if not path.exists() or path.read_text()!=body:
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_text(body)

def reset(rust,tree):
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target','.lake'))
    for file in [P('Cargo.lock'),pkg/'Cargo.toml',*(pkg/'src'/name for name in ['routing.rs','covered.rs','dialogs.rs','publication.rs','publication/structure.rs','native.rs','publish.rs'])]:
        write(tree/file,(rust/file).read_text())

def observe(rust,tree):
    reset(rust,tree)
    src=tree/pkg/'src'
    path=src/'covered.rs'
    code=path.read_text().replace('let nodes = covered(tables.sides.entries.values(), self.seated().as_ref());','''let nodes = {
            let selected=self.seated();
            let nodes=covered(tables.sides.entries.values(),selected.as_ref());
            let rows: Vec<_>=tables.sides.entries.values().flat_map(|(e,_)|
                [e.node,e.outlet,e.order,e.modal_group,e.column]).collect();
            let present=selected.is_some() as u32;
            let s=selected.unwrap_or_default();
            routing::routes_trace(format!("coverage [{present},{},{},{rows:?},{nodes:?}]",s.start,s.end));
            nodes
        };''')
    write(path,extra_probes.navigation(code))
    path=src/'routing.rs'
    code=path.read_text()+P('oracle/trace.rs').read_text()+extra_probes.probes(src)
    code=code.replace('entries.rows.insert(item.visit_id,', '''{
            #[cfg(exact_native)]
            let (tab,pushed,stack)=(selected.is_some(),entries.pushed.contains(&item.visit_id),row.presented_stack);
            #[cfg(not(exact_native))]
            let (tab,pushed,stack)=(false,false,0);
            routes_trace(format!("entry [{:?},{},{},{},{},{},{},{},{},{},{},{},{},{},{}]",
                entries.rows.values().map(|(e,_)|e.modal_group).collect::<Vec<_>>(),cfg!(exact_native) as u32,tab as u32,order,item.presentation as u32,
                item.modal_group.is_some() as u32,item.modal_group.unwrap_or_default(),
                item.order,item.presented_stack,item.visit_id,
                row.order,row.presentation,row.modal_group,stack,pushed as u32));
        }
        entries.rows.insert(item.visit_id,''')
    code=code.replace('let ok = spelling.is_some_and(|spelling| spelling.is_some());','''let state=match &spelling {None=>0,Some(None)=>1,_=>2};
            let ok = spelling.is_some_and(|spelling| spelling.is_some());
            routes_trace(format!("admit [{state},{}]",ok as u32));''')
    write(path,extra_probes.projection(code))
    path=src/'dialogs.rs'
    write(path,extra_probes.dialog(path.read_text()))

def cargo(tree,label,args,stage,flags='',allow=False):
    cmd=['cargo','test','--offline','--locked','-p',*args]
    print(label,*cmd,flags,flush=True)
    file=P(os.environ['TMPDIR'])/(label+'.log')
    env=dict(os.environ,RUSTFLAGS=flags,RUST_TEST_THREADS='1')
    with file.open('w') as stream:
        result=subprocess.run(cmd,cwd=tree,env=env,stdout=stream,stderr=subprocess.STDOUT)
    log=file.read_text()
    counts=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
    row=stage[label]=dict(command=' '.join(cmd),flags=flags,exit=result.returncode,
        **{name:sum(int(c[i]) for c in counts) for i,name in enumerate(['passed','failed','ignored'])})
    if result.returncode:
        error=log.find('error[E')
        failure=log[error:error+1800] if error>=0 else log[-1800:]
        row['failure']=failure.replace(str(tree.resolve()),'$TREE')
    print(row,flush=True)
    if not allow: assert row['passed'] and not result.returncode
    return log

def harvest(rust,tree,stage):
    observe(rust,tree)
    for name,flags in [('portable',''),('native',native)]:
        path=tree.parent/(name+'.tsv')
        path.unlink(missing_ok=True)
        os.environ['CE_ROUTES_TRACE']=str(path)
        for label,args in [('unit',['--lib','routing_tests::']),('scene',['--test','declarative_scene_1209'])]:
            cargo(tree,name+'_'+label,['exact-core-engine',*args],stage,flags)
        extra=['routes_probes::']
        if flags: extra+=['dialog_commands_follow_action_order']
        cargo(tree,name+'_extra',['exact-core-engine','--lib','--',*extra],stage,flags)
        print(name,len(path.read_text().splitlines()),flush=True)
if __name__=='__main__':
    harvest(P(os.environ['RUST_TREE']),P(os.environ['TMPDIR']).resolve()/'tree',{})

def captured(tree):
    import collections,json
    result={}
    for name in ['portable','native']:
        path=tree.parent/(name+'.tsv')
        cases=collections.defaultdict(collections.Counter)
        for line in path.read_text().splitlines():
            case,record=line.split('\t',1)
            cases[case][record]+=1
        result[name]=cases
    return json.dumps(result,sort_keys=True,indent=2)+'\n'
