"""Replace private entry points only in a disposable Cargo workspace."""
import os, re, shutil, subprocess
from pathlib import Path

adapter=Path('oracle/adapter')
def read(file):
    return (adapter/file).read_text()

def swapped(text,name,capture,indent=''):
    at=text.index('fn '+name+'(')
    start=text.rfind('\n',0,at)+1
    end=text.index('\n'+indent+'}',at)+len(indent)+2
    if capture:
        return text[:at]+'fn reference_'+text[at+3:]
    return text[:start]+text[end:]

def install(work,root,capture):
    tree=work/'linked'
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (tree/"target").mkdir(exist_ok=True)
    original=root/'web'
    target=tree/'web'
    def write(path,code):
        out=target/path
        out.parent.mkdir(parents=True,exist_ok=True)
        if not out.exists() or out.read_text()!=code: out.write_text(code)
    def src(name): return (original/'src'/name).read_text()
    bridge=read('bridge.rs')+read('parts.rs')+read('facts.rs')
    if capture: bridge=bridge.replace('    // TRACE',read('trace.rs'))
    else: bridge=bridge.replace(', oracle:impl FnOnce()->Result<String,String>','').replace('&[],oracle)','&[])')
    if not capture:
        from dependencies import analysis_module
        analysis_module(write)
        bridge=bridge.replace('viewport_reads::{Reads,Constant}', 'viewport_reads::Constant')
        bridge+='\npub mod analysis;\npub use analysis::viewport_reads::Reads;\n'
    shape=Path('../shapes/oracle/adapter/bridge.rs').read_text()
    write('src/vp/shape.rs','use super::k::producers as k;\n'+shape[shape.index('fn indirect('):])
    bridge+='\npub mod shape;\n'
    if not capture:
        timers=Path('../timers/oracle/adapter')
        common=(timers/'common.rs').read_text().replace('crate::timer_k','super::k::producers')
        inputs=(timers/'inputs.rs').read_text().replace('crate::wall_time::','super::time::')
        wall=(timers/'wall_time.rs').read_text().replace('use crate::{timer_k as k,timer_inputs as inputs,timer_common::output,plan::Plan};','use super::{k::producers as k,inputs,common::output}; use crate::plan::Plan;')
        for name,module in [('common',common),('inputs',inputs),('time',wall)]:
            write('src/vp/'+name+'.rs',module)
        bridge+='\nmod inputs; mod common; pub mod time;\n'
    shared=Path('../shared/adapter/plan_view.rs').resolve()
    bridge+=f'\n#[path = r"{shared}"] pub mod plan_view;\n'
    write('src/vp.rs',bridge)
    write('src/lib.rs',src('lib.rs')+'\nmod vp;\n')
    build=(original/'build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("VP_DIR"));
    println!("cargo:rerun-if-changed={}/libviewport_abi.rlib", env!("VP_DIR"));''')
    write('build.rs',build)
    # Rebuild the search path even if the staged script was already present.
    (target/'build.rs').touch()

    def glue(name):
        data=read(name+'.rs')
        if capture: return data
        data=re.sub(r', \|\| match reference_viewport_admit.*?\n        }','',data,flags=re.S)
        return re.sub(r',\s*\|\| (?:Ok\(reference_|reference_)[^\n]*?\)(?=\)(?:\.unwrap\(\)\))?;?\n)', '',data)

    code=src('viewport_list.rs')
    for name in ['enabled','retained','adopt_rows','dom','preserve','finish']:
        code=swapped(code,name,capture)
    deps=read('dependencies.rs')
    if capture:
        reference=code[code.index('    let mut codes ='):code.index('    let deps =')]
        reference=reference.replace('let mut codes =','let mut expected =').replace('codes.extend','expected.extend').replace('navigation','pane_expected')
        deps=deps.replace('// CHECK_INPUTS',reference+"""
    assert_eq!(codes,expected);
    assert_eq!(navigation,pane_expected);
    assert_eq!(deps,crate::bindings::subtree_inputs(plan,expected,scope,pane_expected));""")
    code=code[:code.index('    let mut codes =')]+deps+code[code.index('    let inputs = crate::shapes::inputs'):]
    if not capture:
        code=code.replace('if !retained(plan, id) {','let action=k::web_viewport_region_action(retained(plan,id),scope.flat).unwrap();\n    if action==0 {')
        code=code.replace('let inputs = crate::shapes::inputs(plan, scope, deps);','''let env=crate::shapes::environment(plan,scope);
    let fields=deps.iter().chain(&env).map(String::as_str).collect::<Vec<_>>();
    let inputs=crate::vp::shape::emit(54,&[scope.flat as u32,deps.len() as u32],&fields);''')
        a=code.index('    let rows = value')
        b=code.index('\n}',a)
        code=code[:a]+'''    let f=flags(&[plan.facts.development,crate::routes::split::active(plan,census),scope.flat]);
    let id=u32::try_from(id).unwrap();
    let mut compute=emit(1,f,id,&value,"",&[])?;
    if action==2 { compute=census.view_functions.compute(plan,scope,&compute).into(); }
    emit(2,f,id,&compute,&inputs,&[])'''+code[b:]
    windows=read('windows.rs')
    if capture:
        windows=windows.replace('// CHECK_REGION','for (id,row) in rows.into_iter().enumerate(){if mode==u32::MAX || mode==id as u32 {assert_eq!(row&2!=0,crate::list_window::contains_region(plan,id));}}')
        windows=windows.replace('// CHECK_CONTAINMENT','assert_eq!(answer,crate::list_window::containment(plan));')
    listing=glue('list')
    for name,args in [('enabled','plan'),('retained','plan,id')]:
        marker='    list_selection('
        if capture:
            start=listing.index(marker,listing.index("fn "+name+"("))
            end=listing.index('\n}',start)
            listing=listing[:start]+'    let result='+listing[start:end].strip()+';\n    assert_eq!(result,reference_'+name+'('+args+'));\n    result'+listing[end:]
    write('src/viewport_list.rs',code+'\n'+listing+windows)
    code=src('viewport_topology.rs')
    for name in ['paint_guard','viewport_comparison']:
        code=swapped(code,name,capture)
    if not capture:
        code=code[:code.index('    pub(super) fn named')]+'''
    pub(super) fn named(name:&str)->Option<Self>{
        Self::ALL.get(usize::try_from(vp::field(name)).ok()?).copied()
    }
}
'''
    topo=glue('topology')
    if not capture:
        a=topo.index('    let all=')
        b=topo.index('    let mut text=')
        topo=topo[:a]+"""
    let selected=match vp::k::web_viewport_paint_source(document,painted.is_some()).unwrap(){
        0=>return vp::emit(14,0,0,"","",&[]),
        1=>vp::Reads::of(plan),
        2=>vp::Reads::painted(painted.unwrap()),
        _=>unreachable!(),
    };
    let reads=&selected;
"""+topo[b:]
    write('src/viewport_topology.rs',code+'\n'+topo)
    code=src('viewport_rows.rs')
    for name in ['viewport_admit','platform_row','platform_wire','platform_helpers']:
        code=swapped(code,name,capture)
    if not capture:
        code=code.replace('use exact_plan_analysis::viewport_reads::Reads;', 'use crate::vp::Reads;')
        a=code.index('pub(crate) fn preserve_viewport_rows')
        code=code[:a]+read('restore.rs')+read('platforms.rs')+code[code.index('const PLATFORM_RUNTIME:',a):]
    else:
        code=swapped(code,'gated_viewport',True)
        shared=read('platforms.rs')
        code+=shared[:shared.index('fn shared_viewport')]+shared[shared.index('fn gated_viewport'):shared.index('fn declaration_reads')].replace('// CHECK_GATES','assert_eq!(result!=0,reference_gated_viewport(plan));')
    rows=glue('rows')
    if not capture: rows=rows.replace('crate::wall_time::','crate::vp::time::')
    write('src/viewport_rows.rs',code+'\n'+rows)
    from pointer import pointer
    write("src/viewport_pointer.rs",pointer(src("viewport_pointer.rs"),read,swapped,capture))
    return tree

def link(work,capture):
    root=Path(os.environ['RUST_TREE'])
    abi=work/'viewport_api.rs'
    abi.write_text('include!("viewport.rs");\npub mod window {include!("window.rs");}\npub mod producers {include!("producers.rs");}\npub mod eval {include!("eval.rs");}\npub mod analysis {include!("analysis.rs");}\n')
    subprocess.run(['rustc' ,'--edition=2021','-O','--crate-type=rlib','--crate-name','viewport_abi',
        '-L','native='+str(work),'-lstatic=viewport','-lstatic=analysis','-lstatic=eval','-lstatic=window','-lstatic=producers',abi,'-o',work/'libviewport_abi.rlib'],check=True)
    tree=install(work,root,capture)
    return tree

if __name__=='__main__':
    import sys
    link(Path(os.environ['CARGO_TARGET_DIR'])/'viewport',sys.argv[1]=='capture')
