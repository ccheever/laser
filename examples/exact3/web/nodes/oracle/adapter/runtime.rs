// Extract immutable plan and lowering facts for the byte-oriented K API.
// The K selector decides which anchors are active and owns every edit.
pub(crate) fn runtime(
    plan: &crate::plan::Plan,
    html: &mut String,
    development: bool,
) -> Result<usize, String> {
    use crate::webnodes_k::ffi;
    use exact_plan::{BindingKind, Opcode};
    let plan_view=crate::plan_view::view(plan);
    let mut nodes=Vec::new();
    for (site,n) in plan.view_nodes() {
        let subtype=match NodeType::from_wire(n.node_type) {
            Some(NodeType::Control)=>u32::from(plan_element(plan,&n).is_ok_and(|(tag,_)|tag=="input")),
            Some(NodeType::TextInput)=>{
                let kind=ffi::web_nodes_type_at(&plan_view.nodes,&plan_view.bindings,&plan_view.strs,
                    &plan.code,&plan_view.text,site.try_into().unwrap()).unwrap();
                if kind==4 {
                    let value=super::props::literal(plan,site,PropId::Type);
                    ffi::web_nodes_subtype(value.is_some(),value.as_deref().unwrap_or("").as_bytes()).unwrap()
                } else {kind}
            },
            _=>0,
        };
        nodes.extend([u32::from(n.node_type),u32::from(crate::regions::included(plan,n.parent,n.arm)),subtype]);
    }
    let mut view=Vec::new();
    let mut all=Vec::new();
    let constant=|expr| crate::expr::lower(plan,expr,&Default::default())
        .is_ok_and(|v|ffi::web_nodes_literal(v.as_bytes(),&mut vec![0;v.len()]).unwrap()>=0);
    for b in plan.view_bindings() {
        if b.kind!=BindingKind::Prop {continue}
        let boolean=exact_plan::bytecode::instructions(plan.code(b.expr))
            .all(|op|op.is_ok_and(|i|matches!(i.op,Opcode::Bool | Opcode::Return)));
        let literal=matches!(PropId::from_wire(b.id),Some(PropId::ImageSource|PropId::Poster|PropId::Src)) && constant(b.expr);
        view.extend([u32::from(b.id),4*u32::from(boolean)+8*u32::from(literal)]);
    }
    for b in plan.bindings.iter() {
        if b.kind==BindingKind::Prop && b.id==PropId::Href as u16 {
            all.extend([u32::from(b.id),8*u32::from(constant(b.expr))]);
        }
    }
    let flags=ffi::web_nodes_runtime_flags(&nodes,&view,&all,
        plan.facts.cold_region.is_some(),crate::control::admission::outside(plan),
        development,crate::resource::transactional(plan),crate::routes::enabled(plan),
        crate::routes::stateful(plan),crate::routes::joined(plan),
        crate::routes::split::has_route_modal(plan)).unwrap();
    assert_ne!(flags,u32::MAX);
    let image=super::props::image_runtime(plan);
    let media=super::props::media_runtime(plan);
    let href=super::props::href_runtime();
    let motion=crate::motion::DYNAMIC_STYLE_HELPER_JS;
    let mut detail=[0];
    let mut dst=vec![0;html.len()+image.len()+media.len()+href.len()+motion.len()+1024];
    crate::nodes_adapter::called("runtime");
    let n=ffi::web_nodes_runtime(html.as_bytes(),flags,image.as_bytes(),media.as_bytes(),
        href.as_bytes(),motion.as_bytes(),&mut detail,&mut dst).unwrap();
    if n==-3 {
        return Err(crate::nodes_adapter::bytes(256,|b|ffi::web_nodes_hook_error(detail[0],b)));
    }
    dst.truncate(usize::try_from(n).unwrap());
    *html=String::from_utf8(dst).unwrap();
    Ok(detail[0] as usize)
}
