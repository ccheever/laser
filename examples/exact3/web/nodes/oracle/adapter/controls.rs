use crate::webnodes_k::ffi as node_k;

fn changing_inputs(plan:&crate::plan::Plan,codes:Vec<exact_plan::Code>)->bool {
    use exact_plan::Opcode;
    let ops=crate::active::walk(plan,codes);
    let loads=ops.iter().filter(|i|i.op==Opcode::LoadSlot).map(|i|i.args[0] as u32).collect::<Vec<_>>();
    let stores=plan.actions.iter().flat_map(|a|crate::active::access(plan,a.body,Opcode::StoreSlot)).collect::<Vec<_>>();
    node_k::web_nodes_changing(ops.iter().any(|i|i.op==Opcode::LoadResource),
        plan.router.map_or(0,|s|s.0+1),&loads,&stores).unwrap()
}

fn site_flags(plan:&crate::plan::Plan,node:&NodesRow,tag:&str,changes:bool,descendants:bool,
    turning:bool,controlled:bool)->u32 {
    let mut bindings=vec![];
    for b in node.bindings.iter().map(|id|plan.binding(id)) {
        if b.kind==exact_plan::BindingKind::Prop {
            bindings.extend([u32::from(b.id),u32::from(exact_plan::bytecode::is_literal(plan,plan.code(b.expr)))]);
        }
    }
    let events=event_mask(plan,node);
    let flags=node_k::web_nodes_control_flags(node.node_type.into(),tag.as_bytes(),&bindings,events,
        changes,descendants,turning,!plan.resources.is_empty(),controlled).unwrap();
    crate::nodes_adapter::detail("control facts");
    assert_ne!(flags,u32::MAX);
    flags
}

fn element_flags(plan:&crate::plan::Plan,site:usize,node:&NodesRow,turning:bool)->u32 {
    let tag=plan_element(plan,node).map(|p|p.0).unwrap_or_default();
    let mut flags=site_flags(plan,node,&tag,false,false,turning,false);
    if (tag=="select" && flags&8==0) || (tag=="textarea" && flags&128==0) {
        let changes=changing_control_membership(plan,node.parent,node.arm);
        let children=tag=="select" && !changes && changing_inputs(plan,
            crate::bindings::codes(plan,Some(exact_plan::NodesId(site.try_into().unwrap())),node.arm).0);
        flags=site_flags(plan,node,&tag,changes,children,turning,false);
    }
    flags
}
fn page_flags(plan:&crate::plan::Plan,rows:&[u32])->u32 {
    let flags=node_k::web_nodes_page_flags(rows,plan.facts.tx_split,!plan.handlers.is_empty(),
        !plan.resources.is_empty(),!plan.timers.is_empty(),!plan.mutations.is_empty(),
        crate::routes::enabled(plan),crate::routes::stateful(plan)).unwrap();
    assert_ne!(flags,u32::MAX);
    flags
}
pub(crate) fn turns(plan:&crate::plan::Plan)->bool {page_flags(plan,&[])&1!=0}
fn page_controls(plan:&crate::plan::Plan)->u32 {
    let mut rows=Vec::new();
    let turning=turns(plan);
    for (site,n) in plan.view_nodes(){
        let included=crate::regions::included(plan,n.parent,n.arm);
        rows.extend([element_flags(plan,site,&n,turning),u32::from(included),0,0]);
    }
    page_flags(plan,&rows)
}
pub(crate) fn discrete_control(plan:&crate::plan::Plan)->bool {page_controls(plan)&2!=0}
pub(crate) fn controlled(plan:&crate::plan::Plan)->bool {
    *plan.facts.controlled.get_or_init(||page_controls(plan)&4!=0)
}
pub(crate) fn supplies_value(plan:&crate::plan::Plan,n:&NodesRow)->bool {
    site_flags(plan,n,"",false,false,false,false)&1!=0
}
pub(crate) fn bound_value(plan:&crate::plan::Plan,n:&NodesRow)->bool {
    site_flags(plan,n,"",false,false,false,false)&2!=0
}
pub(crate) fn reads_control(plan:&crate::plan::Plan,n:&NodesRow)->bool {
    site_flags(plan,n,"",false,false,false,false)&4!=0
}
pub(crate) fn needs_control(plan:&crate::plan::Plan,site:usize,n:&NodesRow)->bool {
    element_flags(plan,site,n,false)&8!=0
}
pub(crate) fn unread_control(plan:&crate::plan::Plan,site:usize,n:&NodesRow)->bool {
    element_flags(plan,site,n,false)&16!=0
}
pub(crate) fn textarea(plan:&crate::plan::Plan,n:&NodesRow)->bool {
    let tag=plan_element(plan,n).map(|p|p.0).unwrap_or_default();
    site_flags(plan,n,&tag,false,false,false,false)&32!=0
}
pub(crate) fn written_text(plan:&crate::plan::Plan,n:&NodesRow)->bool {
    site_flags(plan,n,"",false,false,turns(plan),false)&64!=0
}
pub(crate) fn managed_text(plan:&crate::plan::Plan,n:&NodesRow)->bool {
    let candidate=site_flags(plan,n,"",false,false,false,true);
    candidate&256!=0 && controlled(plan)
}
pub(crate) fn scoped_ids(plan:&crate::plan::Plan)->bool {
    for (site,n) in plan.view_nodes(){
        let repeated=crate::admission::repeated(plan,n.parent,n.arm);
        let bindings=n.bindings.iter().map(|id|plan.binding(id))
            .filter(|b|b.kind==exact_plan::BindingKind::Prop)
            .flat_map(|b|[u32::from(b.id),0]).collect::<Vec<_>>();
        let scoped=repeated && super::props::idref::repeated_id(plan,site).is_some();
        let flags=node_k::web_nodes_live(&bindings,false,false,repeated,scoped).unwrap();
        assert_ne!(flags,u32::MAX);
        if flags&64!=0{return true}
    }
    false
}
pub(crate) fn input_attributes(plan:&crate::plan::Plan,id:exact_plan::NodesId,tag:&str,
    mut emit:impl FnMut(&str,&str)) {
    let mut drag=String::new();
    crate::height_drag::attributes(plan,id,|name,target|{
        drag.push_str(name); drag.push('\0');
        drag.push_str(&target.to_string()); drag.push('\0');
    });
    let marker=crate::press_haptic::marker(plan,id,tag).unwrap_or_default();
    let result=crate::nodes_adapter::bytes(64+drag.len()+marker.len(),|out|
        node_k::web_nodes_input(plan.node(id).node_type.into(),tag.as_bytes(),drag.as_bytes(),marker.as_bytes(),out));
    let mut pairs=result.split_terminator('\0');
    while let Some(k)=pairs.next(){emit(k,pairs.next().unwrap())}
}
pub(crate) fn extra_attributes(node:SsrNode<'_>,runner:&DevStyleSnapshot)->String {
    let choice=node.parent.and_then(|id|runner.select_chosen(id));
    crate::nodes_adapter::bytes(10,|out|node_k::web_nodes_extra(node.parent.is_some(),
        choice.is_some(),choice.map_or(0,|c|u64::from(c.view)),node.id.into(),out))
}

fn event_mask(plan:&crate::plan::Plan,node:&NodesRow)->u32 {
    let view=crate::plan_view::view(plan);
    let inputs=plan.facts.route_inputs.iter().map(|&h|u32::try_from(h).unwrap()).collect::<Vec<_>>();
    crate::webnodes_k::ffi::web_nodes_events(&view.handlers,&inputs,node.handlers.start,node.handlers.len).unwrap()
}
