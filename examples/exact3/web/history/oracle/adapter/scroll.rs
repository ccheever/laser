pub(crate) fn history_scroll_input(plan:&Plan,kinds:&[usize],retained:bool,task:bool,carry:bool,private:bool,
    (keep_rows,document_window):(bool,bool))->crate::history_input::Input {
    let svg = history_svg(plan);
    let mut input=crate::history_input::Input::new(&[retained as u32,task as u32,carry as u32,private as u32,
        keep_rows as u32,document_window as u32,crate::routes::split::selected(plan) as u32,
        (!plan.route_splits.is_empty()) as u32,svg as u32,crate::routes::expanded(plan) as u32,
        plan.facts.tx_split as u32,shared_paths(plan,kinds) as u32]);
    input.data=private_pattern(plan).unwrap_or_default().into_bytes();
    input.m.extend(crate::history_input::Input::selector(plan,kinds,false).m);
    input
}

pub(crate) fn history_frame_input(plan:&Plan,mode:u32)->crate::history_input::Input {
    let mut a=crate::history_input::Input::new(&[mode,plan.router.map_or(u32::MAX,|id|id.0),(mode!=0 && crate::list_window::enabled(plan)) as u32]);
    for region in &plan.regions {
        let p=a.m.len();
        a.m.extend([(region.kind==RegionKind::Each) as u32,u32::MAX]);
        for code in [region.key,region.subject] {
            let mut ops=instructions(plan.code(code));
            match (ops.next(),ops.next(),ops.next(),ops.next()) {
                (Some(Ok(x)),Some(Ok(y)),Some(Ok(z)),None)=>a.m.extend([x.op as u32,x.args[0] as u32,y.op as u32,y.args[0] as u32,z.op as u32,0]),
                _=>a.m.extend([255;6]),
            }
        }
        if let Some(arm)=region.arm.filter(|_|a.m[p+8]==Opcode::LoadItem as u32) {
            a.m[p+1]=Scope::at_arm(plan,arm).frame_region(a.m[p+9].into()).map_or(u32::MAX,|r|r.0);
        }
    }
    a
}

pub(crate) fn history_client_input(plan:&Plan,scalar:bool)->crate::history_input::Input {
    let mut a=crate::history_input::Input::new(&[
        plan.routes.iter().any(|r|r.tab) as u32,(!plan.route_guards.is_empty()) as u32,
        (!plan.redirects.is_empty()) as u32,plan.router.is_some() as u32,
        (scalar && crate::routes::expanded(plan)) as u32,(!plan.handlers.is_empty()) as u32,
        (!plan.mutations.is_empty()) as u32,(scalar && crate::admission::clock::enabled(plan)) as u32,
        (scalar && !crate::resource::slots(plan).is_empty()) as u32,plan.resources.len() as u32]);
    for r in &plan.resources {
        a.m.extend([(plan.type_(r.ty).kind==exact_plan::TypeKind::Record) as u32,r.each.len]);
    }
    for action in &plan.actions {
        for i in instructions(plan.code(action.body)).flatten() {
            a.m.extend([i.op as u32,i.args[0] as u32]);
        }
    }
    a
}


fn history_kinds(plan:&Plan)->crate::history_input::Input {
    use exact_kernel_style::{NodeType,StyleId};
    let mut a=crate::history_input::Input::new(&[NodeType::ScrollView as u32,NodeType::List as u32,
        exact_plan::BindingKind::Style as u32,StyleId::OverflowX as u32,StyleId::OverflowY as u32]);
    for node in plan.nodes.iter(){
        a.m.extend([node.node_type as u32,node.bindings.len]);
        for id in node.bindings.iter(){
            let b=plan.binding(id);a.m.extend([b.kind as u32,b.id as u32]);
        }
    }
    a
}
fn history_parent(plan:&Plan,p:Option<NodesId>,arm:Option<exact_plan::ArmsId>)->u32{
    p.map(|i|i.0+1).or_else(||arm.map(|a|a.0+1+plan.nodes.len() as u32)).unwrap_or(0)
}
fn history_tree(plan:&Plan)->crate::history_input::Input{
    let mut a=crate::history_input::Input::new(&[plan.nodes.len() as u32,plan.arms.len() as u32,0]);
    for node in plan.nodes.iter(){a.m.push(history_parent(plan,node.parent,node.arm));}
    for arm in &plan.arms {
        let r=plan.region(arm.region);
        a.m.push(history_parent(plan,r.parent,r.arm));
    }
    a
}
fn history_shared(plan:&Plan,kinds:&[usize],frames:&[u32],tags:&[u8])->crate::history_input::Input{
    let mut a=history_tree(plan);
    a.m[2]=plan.regions.len() as u32;
    for (i,r) in plan.regions.iter().enumerate(){
        a.m.extend([(r.kind==RegionKind::Each) as u32,history_parent(plan,r.parent,r.arm),
            tags[i] as u32,frames[4+14*i]]);
    }
    a.m.extend(kinds.iter().map(|&s|s as u32));
    a
}
fn history_enabled(plan:&Plan,tab:bool,count:usize)->crate::history_input::Input{
    let mut a=crate::history_input::Input::new(&[plan.facts.cold_region.is_some() as u32,
        crate::routes::joined(plan) as u32,crate::routes::split::selected(plan) as u32,
        crate::regions::eligible(plan) as u32,count as u32,tab as u32]);
    for r in &plan.routes{a.m.extend([r.notfound as u32,r.parent.is_some() as u32]);}
    a
}
fn history_depth(plan:&Plan,code:Code)->crate::history_input::Input{
    let mut a=crate::history_input::Input::new(&[1,Stdlib::ToString as u32]);
    for op in instructions(plan.code(code)).take(5){
        if let Ok(i)=op {a.m.extend([i.op as u32,i.args[0] as u32,(i.args[0]>>32) as u32]);}
        else {a.m.push(255);break}
    }
    a
}

fn history_svg_input(plan:&Plan)->crate::history_input::Input {
    let mut a=crate::history_input::Input::new(&[0,0,0,0]);
    for (site,node) in plan.nodes.iter().enumerate(){
        let svg=exact_kernel_style::NodeType::from_wire(node.node_type)
            .is_some_and(|kind|matches!(crate::projection::nodes::disposition(kind),
                crate::projection::nodes::Disposition::Element(_,crate::projection::nodes::SVG)));
        a.m.extend([crate::routes::split::pane(plan,site) as u32,svg as u32]);
    }
    a
}
