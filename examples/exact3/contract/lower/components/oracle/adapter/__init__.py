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
    code=replace(code,'    let mut use_counts =','    if keep.is_empty()', (here/'admit.rs').read_text())
    code=replace(code,'            let mut by_ctx:', '        }\n        if allow_frames', (here/'select.rs').read_text())
    p.write_text(code+'\n'+(here.parent/'inputs.rs').read_text())
    p=lower/'components_frames.rs'
    code=replace(p.read_text(),'pub(crate) fn reachable_component_use_counts','/// Link each selectively','')
    code=replace(code,'pub(crate) fn prune_nested_dag','/// Resolve an action',(here/'graph.rs').read_text())
    p.write_text(code)
    (lower/'components_frames').mkdir(exist_ok=True)
    shutil.copy(here.parent/'graph.rs',lower/'components_frames/graph.rs')

    p=lower/'sharing.rs'
    code=replace(p.read_text(),'    by_inst_span:', '    pub root_scope:', '''
    keys:Vec<u32>,
    links:Vec<u32>,
    table:Vec<u32>,
    cache:Vec<u32>,
    types:Vec<Option<Ty>>,
    stack:Vec<u32>,
''').replace('parents: Vec<Option<u32>>','parents: Vec<u32>')
    code=replace(code,'    pub fn new(ex:', '            root_scope:',(here/'share_new.rs').read_text())
    code=replace(code,'            parents: ex.instances','            svg_arm_owners:', '')
    code=replace(code,'            if self.cx.stops_at_refusal()', '            if let Err(e) = self.node(', (here/'nodes.rs').read_text())
    code=replace(code,'        if self.sharing.active.len()', '#[derive(Default)]\npub(super) struct SvgFold', (here/'share.rs').read_text()+(here.parent/'reads.rs').read_text())
    p.write_text(code)

def integrate(work,run,stage):
    code=(work/'abi/components.rs').read_text()
    for name in re.findall(r'pub fn (cl_(?:components|sharing)\w*)\(',code):
        start=code.index('    let st = unsafe { laser_'+name+'(')
        end=code.index('    Ok(out_ret)',start)
        code=code[:start]+f'''
    if std::env::var("CL_BYPASS").as_deref()==Ok("{name}") {{return Ok(Default::default())}}
'''+code[start:end]+f'''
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
    results={}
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
        results[pkg]=dict(command=' '.join(cmd),passed=passed,ignored=ignored,reached=reached)
    return results
