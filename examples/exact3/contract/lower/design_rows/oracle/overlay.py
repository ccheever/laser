from pathlib import Path
import shutil, os
here = Path(__file__).resolve().parent
def overlay(target, tree):
    if target.exists():
        shutil.rmtree(target)
    shutil.copytree(tree, target, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
    return target/'contract/lower/src'

def provider_test(src,reply):
    os.environ['DR_REPLY']=str(reply)
    reply.unlink(missing_ok=True)
    shutil.copyfile(here/'probe.rs',src/'dr_provider_test.rs')
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod dr_provider_test;\n')

def harvest(target,tree):
    src=overlay(target,tree)
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod design_harvest;\n')
    shutil.copyfile(here/'harvest.rs',src/'design_harvest.rs')
    shutil.copyfile(here/"adapter/view.rs",src/"dr_view.rs")
    with (src/"lib.rs").open("a") as f:
        f.write("\n#[cfg(test)] mod dr_view;\n")
    shutil.copyfile(here/"controls.rs",src/"dr_controls.rs")
    with (src/"lib.rs").open("a") as f:
        f.write("\n#[cfg(test)] mod dr_controls;\n")
    theme=src/'theme.rs'
    theme.write_text(theme.read_text().replace('mod inherit;', 'pub(crate) mod inherit;'))
    with (src/'theme/inherit.rs').open('a') as f:
        f.write('\n#[cfg(test)] pub(crate) mod harvester {\n'+(here/'inherit.rs').read_text()+'\n}\n')

    with (src/"theme/rows.rs").open("a") as f:
        f.write("\n#[cfg(test)] pub(crate) mod harvester {\n"+(here/"rows.rs").read_text()+"\n}\n")

    observe(src)
    provider_test(src,target/'reply')

def integrated(run,work,target,tree):
    from adapter.install import install
    folder=target/'dr_integrated'
    src=overlay(folder,tree)
    install(src,'dr_ffi')
    import runpy
    observe=runpy.run_path(str(here.parents[1]/'oracle/adapter/observed.py'))['observed']
    import dr_bypass as bypass
    witness=work/'witness'
    if witness.exists():shutil.rmtree(witness)
    witness.mkdir()
    os.environ['DR_WITNESS']=str(witness)
    (work/'observed.rs').write_text(bypass.instrument(observe((work/'abi/rows.rs').read_text())))
    run("rustc","--edition=2024","--crate-type=rlib","--crate-name","dr_ffi","observed.rs","-O","-L",".","-l","static=rows")
    flags=f"-L dependency={work} --extern dr_ffi={work}/libdr_ffi.rlib"
    os.environ["RUSTFLAGS"]=flags
    os.environ["RUSTDOCFLAGS"]=flags
    counts={'observed':{}}
    for package in ['contract-lower','exact-core-eval']:
        if package!='contract-lower': os.environ.pop('DR_WITNESS',None)
        trace=work/('trace-'+package)
        if trace.exists():shutil.rmtree(trace)
        trace.mkdir()
        os.environ['CL_JOIN_TRACE']=str(trace)
        log=run('cargo','test','--offline','--locked','-p',package,cwd=folder)
        import re
        counts[package]=sum(map(int,re.findall(r'test result: ok. (\d+) passed',log)))
        print(package,counts[package],flush=True)
        assert counts[package]=={'contract-lower':205,'exact-core-eval':25}[package]
        counts['observed'][package]=sorted(f.name for f in trace.iterdir())
        assert counts['observed'][package],package
    os.environ['DR_WITNESS']=str(witness)
    provider_test(src,folder/'reply')
    trace=work/'trace-extra'
    if trace.exists():shutil.rmtree(trace)
    trace.mkdir()
    os.environ['CL_JOIN_TRACE']=str(trace)
    log=run('cargo','test','--offline','--locked','-p','contract-lower','--lib',
            '--','dr_provider_test::retained_query','--exact',cwd=folder)
    assert '1 passed' in log
    assert (folder/'reply').read_bytes()==(target/'dr_ref/reply').read_bytes()
    counts['observed']['supplemental']=sorted(f.name for f in trace.iterdir())
    required={'cl_rows_component','cl_rows_calls','cl_rows_capture','cl_rows_first_failing','cl_control_roles_all'}
    assert required.issubset(counts['observed']['supplemental'])
    counts['supplemental']=1
    print('Supplemental retained output matched Rust',flush=True)
    counts['bypasses']=bypass.check(work,folder,counts['observed'])
    print(len(counts['bypasses']),'binding bypasses rejected',flush=True)
    return counts

def observe(src):
    # Rename the reference functions in scratch and insert forwarding probes.
    # No statements in their bodies or in the tests change.
    shutil.copyfile(here/'live.rs',src/'dr_live.rs')
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod dr_live;\n')
    p=src/'theme/inherit.rs'
    raw=p.read_text()
    head=raw[raw.index('pub(super) fn unsaid('):raw.index('    #[cfg(test)]\n    if tests::seeded')]
    p.write_text(raw.replace(head,head+'''
    let answer=dr_original_unsaid(dials,attr,#[cfg(test)] entries);
    #[cfg(test)]
    crate::dr_live::read(dials,attr,answer);
    answer
}
'''+head.replace('fn unsaid(','fn dr_original_unsaid(')))
    p=src/'theme/rows.rs'
    raw=p.read_text()
    head='    fn stale(&self) -> bool {'
    raw=raw.replace(head,head+'''
        let answer=self.dr_original_stale();
        #[cfg(test)]
        for (path,resolved,len,time) in &self.files {
            let m=std::fs::metadata(resolved).ok();
            let id=match (path.canonicalize(),m.as_ref()) {
                (Ok(p),Some(_))=>u64::from(p!=*resolved),_=>u64::MAX
            };
            let new=m.as_ref().filter(|v|v.len()==*len).and_then(|v|v.modified().ok());
            crate::dr_live::emit(serde_json::json!(["rows_stale",
                [0,id,len,m.as_ref().map_or(0,|v|v.len()),0,u64::from(m.as_ref().is_some_and(|v| v.len()==*len) && new!=*time)],answer]));
        }
        answer
    }
    fn dr_original_stale(&self) -> bool {''')
    head='fn literal_ty(e: &Expr) -> contract_types::Ty {'
    raw=raw.replace(head,head+'''
    let answer=dr_original_literal_ty(e);
    #[cfg(test)] {
        use contract_types::Ty;
        let mut todo=vec![e];
        let mut kinds=vec![];
        while let Some(node)=todo.pop(){
            kinds.push(match node{
                Expr::Ternary(_,a,b,_)=>{todo.push(b);todo.push(a);4},
                Expr::Match{some,none,..}=>{todo.push(none);todo.push(some);5},
                Expr::Let{body,..}=>{todo.push(body);6},
                Expr::Number(..)=>3,Expr::Str(..)=>2,Expr::None(..)=>1,_=>0
            });
        }
        let result=match &answer{Ty::Number=>3,Ty::String=>2,Ty::Option(_)=>1,_=>0};
        crate::dr_live::emit(serde_json::json!(["rows_literal_ty",[kinds],result]));
    }
    answer
}
fn dr_original_literal_ty(e: &Expr) -> contract_types::Ty {''')
    p.write_text(raw)
