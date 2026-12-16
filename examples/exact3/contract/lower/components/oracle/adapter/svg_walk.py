"""Borrow the graphics tree and materializer. Publication owns arm selection."""
from pathlib import Path


def install(code):
    here=Path(__file__).resolve().parent
    graphics=here.parents[2]/'graphics/oracle/adapter'
    tree=(graphics/'tree.rs').read_text().replace('use std::collections::BTreeSet;', '')
    wire=(graphics/'hoist.rs').read_text().replace('include!("graphics_tree.rs");',tree)
    wire=wire.replace('owners: &BTreeSet<u32>', 'owners: &super::SvgOwners')
    a=wire.index('    let owners: Vec<_>')
    b=wire.index('        match status {',a)
    wire=wire[:a]+'''
    let (def,instance)=owners.body.unwrap_or((u32::MAX,u32::MAX));
    let mut order=vec![0;owners.rows.len()/3];
    let mut registry=vec![0;1+order.len()];
    loop {
        let status=cl_ffi::ffi::cl_components_svg(def,instance,tree.text.as_bytes(),
            &tree.rows,&owners.rows,&owners.table,&replies,hoist,
            &mut order,&mut registry,&mut stack,&mut folded,&mut dst).unwrap();
'''+wire[b:]
    code=code.replace('svg_arm_owners: BTreeSet<u32>', 'svg_arm_owners: SvgOwners')
    code=code.replace('owners: &BTreeSet<u32>', 'owners: &SvgOwners')
    for name in ('constant_children','hoist_conditional_svg'):
        code=code.replace('crate::svg::'+name+'(', 'component_graphics::'+name+'(')
    return code+'''
pub(super) struct SvgOwners {
    rows: Vec<u32>,
    table: Vec<u32>,
    pub(super) body: Option<(u32,u32)>,
}
mod component_graphics {
'''+wire+'\n}\n'
