"""Present the safe generated Rust bindings to an isolated test build."""
import os, re, shutil
from pathlib import Path
here=Path(__file__).resolve().parent

def replace(src,start,end,body):
    lo=src.index(start)
    return src[:lo]+body+src[src.index(end,lo):]

def install(lower):
    p=lower/'components.rs'
    code=replace(p.read_text(),'    pub(crate) fn def_name','\n}',(here/'name.rs').read_text())
    code=replace(code,"fn expanded_style_refusals<'a>", "\n#[cfg(test)]", "")
    code=replace(code,'    let mut use_counts =','    if keep.is_empty()', (here/'admit.rs').read_text())
    code=replace(code,'        let mut contexts = use_contexts(', '        }\n        if allow_frames', (here/'group.rs').read_text()+(here/'select.rs').read_text())
    code=replace(code,'fn display_only(', 'fn expr_reads', (here/'display.rs').read_text())
    code=code.replace('fn component_reads(component: &Component) -> (BTreeSet<&str>, Vec<usize>)','fn initial_reads(component:&Component)->BTreeSet<&str>')
    code=replace(code,'    let order = derive_order(', '\n}', '    names')
    code=replace(code,"    fn view<'a>(nodes:", "    crate::components_frames::extra_framed_reads", "    let (_,mut names)=view_projection(component,true);\n")
    code=replace(code,'fn derive_depth(', '/// Whether an element', '')
    code=replace(code,'/// Whether an element', 'pub(crate) struct Prepared', (here.parent/'contexts.rs').read_text()+(here/'contexts.rs').read_text())
    code=replace(code,"fn derive_order<","impl<'a> Lowerer", (here/'occurrences.rs').read_text()+(here/'raw_derives.rs').read_text()+(here/'derives.rs').read_text())
    from .calls import install_calls, transforms, install_regions, install_policy
    code=transforms(install_calls(install_policy(code,replace),replace))
    from .preparation import admission
    from .directory import install_directory
    code=install_directory(code,replace)
    code=code.replace('Node::walk(&root.view)','view_projection(root,false).0')
    code=code.replace('Node::walk(&c.view).any','view_projection(c,false).0.into_iter().any')
    view=(here.parent/'view.rs').read_text().replace('Node::walk(&c.view)','crate::components::view_projection(c,false).0')
    view=replace(view,'                    let ident=', '                    rows.extend([6,',"""
                    let flags=crate::components::document_value(&a.value,Some(a)).map_or_else(
                        ||u32::from(a.value.walk().any(|e|matches!(e,Expr::Ident(id,_) if id==contract_syntax::EXACT_RM_RESOURCE))),
                        |(flags,_)|flags);
                    let handler=contract_analyze::is_handler(&a.name,&a.value);
""").replace('u32::from(ident)+2*u32::from(handler)+4*u32::from(auto)','flags+2*u32::from(handler)')
    p.write_text(code+'\n'+view+admission(replace)+(here/'forest.rs').read_text()+(here/'checked.rs').read_text()+(here/'component_scope.rs').read_text())
    p=lower/'components_frames.rs'
    code=replace(p.read_text(),'pub(crate) fn reachable_component_use_counts','/// Link each selectively','')
    code=replace(code,'pub(crate) fn prune_nested_dag','/// Resolve an action',(here/'graph.rs').read_text())
    code=replace(code,'fn checked_instances(', '/// Whether `value` on a', (here/'type_rows.rs').read_text()+(here/'project.rs').read_text())
    code=replace(code,'pub(crate) fn framed_candidate(', 'fn stmts_pure_local', (here/'frames.rs').read_text())
    code=replace(code,'pub(crate) fn has_children_slot(', '/// Filter', (here/'targets.rs').read_text())
    code=replace(code,'pub(crate) fn split_action_arg(', '/// Collect identifiers', (here/'split.rs').read_text())
    code=replace(code,'fn stmts_pure_local(', '/// Whether `c` has any', (here/'reads.rs').read_text())
    code=replace(code,'/// Collect identifiers', '/// Link each selectively','')
    code=code[:code.index('/// Whether `value` on a')]+(here/'style.rs').read_text()
    p.write_text(code+'\n'+view)
    (lower/'components_frames').mkdir(exist_ok=True)
    shutil.copy(here/'graph_input.rs',lower/'components_frames/graph.rs')

    p=lower/'sharing.rs'
    code=replace(p.read_text(),'    by_inst_span:', '    pub root_scope:', '''
    keys:Vec<u32>,
    links:Vec<u32>,
    cache:Vec<u32>,
    types:Vec<Ty>,
    receipts:Vec<u32>,
    published:Vec<u32>,
    arm_regions:Vec<u32>,
    region_parents:Vec<u32>,
    stack:Vec<u32>,
''').replace('parents: Vec<Option<u32>>','parents: Vec<u32>')
    code=replace(code,'    pub fn new(ex:', '            root_scope:',(here/'share_new.rs').read_text())
    code=code.replace("pub regions: BTreeMap<u32, u32>","pub regions: Vec<u32>")
    code=replace(code,'            regions: ex.region_instances', '            #[cfg(test)]\n            meter:', """
            regions:ex.region_instances.iter().flat_map(|(&tag,&instance)|[tag,instance]).collect(),
            svg_arm_owners:SvgOwners{rows:owners,table,body:None},
""")
    code=replace(code,'            if self.cx.stops_at_refusal()', '            if let Err(e) = self.node(', (here/'nodes.rs').read_text())
    code=replace(code,'        if self.sharing.active.len()', '#[derive(Default)]\npub(super) struct SvgFold', (here/'share.rs').read_text()+(here/'scopes.rs').read_text())
    code=install_regions(code,replace)
    from .svg_walk import install as svg_walk
    code=svg_walk(code)
    services=here.parents[2]/'styles/oracle/adapter'
    link=(services/'fold_link.rs').read_text().replace('cl_ffi::','cl_ffi::ffi::')
    link='\n'.join(line for line in link.splitlines() if 'crate::tags::record(' not in line)
    graph=(services/'fold_graph.rs').read_text().replace('cl_ffi::','cl_ffi::ffi::')
    graph='\n'.join(line for line in graph.splitlines() if 'crate::tags::record(' not in line)
    code=code.replace('crate::keyframes::condition(', 'component_condition(')
    p.write_text(code+'\nmod component_graph {\n'+link+'\n'+graph+'\n}\n'+(here/'svg.rs').read_text())

def integrate(work,run,stage):
    code=(work/'abi/components.rs').read_text()
    for name in re.findall(r'pub fn (cl_(?:components|sharing)\w*)\(',code):
        start=code.index('    let st = unsafe { laser_'+name+'(')
        end=code.index('    Ok(out_ret)',start)
        replacement={
            'cl_components_scope':'if out_ret==1 && scopes[2]>0 {bindings[2]^=1;}',
            'cl_components_params':'if out_ret>=2 && out_ret<4294967292 && !params.is_empty() {bindings[4*(scopes[2] as usize)-2]^=1;}',
            'cl_components_infer':'if out_ret==2 {dst[0]=builtins[4];}',
        }.get(name)
        fault='' if not replacement else 'if std::env::var("CL_REPLACE").as_deref()==Ok("'+name+'") {'+replacement+'}'
        code=code[:start]+f'''
    if std::env::var("CL_BYPASS").as_deref()==Ok("{name}") {{return Ok(Default::default())}}
'''+code[start:end]+f'''
    {fault}
    static ONCE:std::sync::Once=std::sync::Once::new();
    ONCE.call_once(||{{
        if let Some(dir)=std::env::var_os("CL_TRACE") {{
            std::fs::write(std::path::Path::new(&dir).join("{name}"), "ok").unwrap();
        }}
    }});
'''+code[end:]
    (work/'bindings.rs').write_text(code)
    run(['rustc','--crate-type=rlib','--crate-name=cl_ffi','--edition=2021','-O','bindings.rs','-L','.','-lstatic=components'],'bindings')
    overlay=stage()
    lower=overlay/'contract/lower/src'
    install(lower)
    os.environ.update(CL_COMPONENTS_LIB=str(work),RUSTC_WRAPPER=str(here/'wrapper.py'),
        RUST_TEST_THREADS='2',CARGO_ENCODED_RUSTDOCFLAGS='\x1f'.join(['-L','dependency='+str(work),'--extern','cl_ffi='+str(work/'libcl_ffi.rlib')]))
    from component_gen import generate
    results={'generated':generate(work,run)}
    for pkg in ('contract-lower','exact-core-eval'):
        trace=work/('trace_'+pkg)
        if trace.exists(): shutil.rmtree(trace)
        trace.mkdir()
        os.environ['CL_TRACE']=str(trace)
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',pkg]
        log=run(cmd,pkg,overlay)
        totals=re.findall(r'test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored',log)
        passed,failed,ignored=map(sum,zip(*(map(int,t) for t in totals)))
        reached=sorted(p.name for p in trace.iterdir())
        print(pkg,passed,ignored,reached,flush=True)
        assert passed>0 and not failed and reached
        required=(here/(pkg+'.trace')).read_text().split()
        assert set(required)<=set(reached),set(required)-set(reached)
        results[pkg]=dict(command=' '.join(cmd),passed=passed,ignored=ignored,reached=reached)
    trace=work/'trace_width'
    if trace.exists(): shutil.rmtree(trace)
    trace.mkdir()
    os.environ['CL_TRACE']=str(trace)
    cmd=['cargo','test','--offline','--locked','-p','contract-lower','--test' ,'operand_limits','--','--ignored','--test-threads=1']
    log=run(cmd,'width',overlay)
    count=int(re.search(r'test result: ok. (\d+) passed',log).group(1))
    assert count==results['contract-lower']['ignored']
    reached=sorted(p.name for p in trace.iterdir())
    assert 'cl_sharing_dispatch' in reached
    results['width']=dict(command=' '.join(cmd),passed=count,reached=reached)
    results['bypasses_rejected']=bypasses(work,run)
    from .family_check import compare
    results['family_comparison']=compare(work,overlay,run)
    results['shape_comparison']=compare(work,overlay,run,'shape')
    results['scope_comparison']=compare(work,overlay,run,'scope')
    return results

def bypasses(work,run):
    import subprocess
    probe=here/'probes.rs'
    run(['rustc','--edition=2021',probe,'--extern','cl_ffi=libcl_ffi.rlib','-L','.', '-o','probe'],'probe_build')
    trace=work/'trace_probe'
    if trace.exists():shutil.rmtree(trace)
    trace.mkdir()
    os.environ['CL_TRACE']=str(trace)
    run(['./probe'],'probe_control')
    names=set(re.findall(r'pub fn (cl_(?:components|sharing)\w*)\(',(work/'abi/components.rs').read_text()))
    assert names=={p.name for p in trace.iterdir()},names-{p.name for p in trace.iterdir()}
    del os.environ['CL_TRACE']
    for name in sorted(names):
        marker=trace/name
        marker.unlink()
        p=subprocess.run(['./probe'],cwd=work,env=dict(os.environ,CL_BYPASS=name),stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        assert p.returncode and b'assertion' in p.stdout and not marker.exists(),name
    return sorted(names)
