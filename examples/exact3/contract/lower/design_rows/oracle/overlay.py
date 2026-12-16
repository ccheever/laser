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
    import re
    def cases(log):
        names=sorted(re.findall(r'^test (.+?) \.\.\. ok$',log,re.M))
        total=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log)))
        assert len(names)==total and total>0,(len(names),total)
        return names
    # Compare every successful test name with the original packages
    # on this host. Keep duplicates when different targets reuse a name.
    control=target/'dr_stock'
    overlay(control,tree)
    packages=['contract-lower','exact-core-eval']
    stock={p:cases(run('cargo','test','--offline','--locked','-p',p,cwd=control)) for p in packages}
    print('Rust stock', {p:len(v) for p,v in stock.items()},flush=True)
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
    flags=['-L',f'dependency={work}','--extern',f'dr_ffi={work}/libdr_ffi.rlib']
    os.environ['CARGO_ENCODED_RUSTFLAGS']='\x1f'.join(flags)
    os.environ['CARGO_ENCODED_RUSTDOCFLAGS']='\x1f'.join(flags)
    counts={'observed':{}}
    for package in packages:
        if package!='contract-lower': os.environ.pop('DR_WITNESS',None)
        trace=work/('trace-'+package)
        if trace.exists():shutil.rmtree(trace)
        trace.mkdir()
        os.environ['CL_JOIN_TRACE']=str(trace)
        log=run('cargo','test','--offline','--locked','-p',package,cwd=folder)
        actual=cases(log)
        assert actual==stock[package],(package,sorted(set(actual)^set(stock[package])))
        counts[package]=len(actual)
        print(package,len(actual),flush=True)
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
    required={'cl_rows_preview','cl_rows_unify','cl_rows_component','cl_rows_calls','cl_rows_capture','cl_rows_first_failing','cl_control_roles_all'}
    assert required.issubset(counts['observed']['supplemental'])
    counts['supplemental']=len(cases(log))
    print('Supplemental retained output matched Rust',flush=True)
    controls=bypass.check(work,folder,counts['observed'])
    counts.update(zip(('bypasses','replacements','replays','errors'),controls))
    print(len(counts['replays']),'answer-preserving bypasses rejected',flush=True)
    print(len(counts['errors']),'post-call errors rejected',flush=True)
    print(len(counts['bypasses']),'binding bypasses rejected',flush=True)
    print(len(counts['replacements']),'answer replacements rejected',flush=True)
    for key in ('DR_WITNESS','CL_JOIN_TRACE','DR_REPLY'):
        os.environ.pop(key,None)
    counts['generated']=generated(run,work,target,tree)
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

def generated(run,work,target,tree):
    """Run the same-process differential against untouched Rust functions."""
    import re
    folder=target/'dr_generated'
    src=overlay(folder,tree)
    shutil.copyfile(here/'adapter/view.rs',src/'dr_view.rs')
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod dr_view;\n#[cfg(test)] extern crate dr_ffi;\n')
    with (src/'theme/rows.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod dr_generated {\n'+(here/'adapter/preview.rs').read_text()+'\n'+(here/'generated.rs').read_text()+'\n}\n')
    log=run('cargo','test','--offline','--locked','-p','contract-lower','--lib',
            '--config','profile.dev.package.contract-lower.opt-level=1',
            '--','theme::rows::dr_generated::text_inputs','--exact','--nocapture',cwd=folder)
    match=re.search(r'design_rows generated (\d+) seed (\d+) invalid (\d+) tags (\d+)',log)
    assert match and '1 passed' in log and int(match[1])>=1_000_000
    print(match[0],flush=True)
    timings=[]
    for row in re.finditer(r'design_rows packing (\d+) rust_us (\d+) pack_us (\d+) k_us (\d+)',log):
        print(row[0],flush=True)
        timings.append(dict(zip(('nodes','rust_us','pack_us','k_us'),map(int,row.groups()))))
    assert [r['nodes'] for r in timings]==[5000,10000,20000]
    checks=re.search(r'design_rows previews (\d+) admitted (\d+) refused (\d+) dropped',log)
    assert checks and int(checks[1])+int(checks[2])==2048
    print(checks[0],flush=True)
    previews=dict(zip(('admitted','refused','dropped'),map(int,checks.groups())))
    import json
    edges=json.loads(re.search(r'design_rows control boundaries (\[.*\])',log)[1])
    assert len(edges)==16 and min(edges)>0
    return dict(control_boundaries=edges,previews=previews,packing=timings,inputs=int(match[1]),seed=int(match[2]),invalid_utf8=int(match[3]),tags=int(match[4]))
