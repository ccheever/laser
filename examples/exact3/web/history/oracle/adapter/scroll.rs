pub(crate) fn history_scroll_input(plan:&Plan,kinds:&[usize],retained:bool,task:bool,carry:bool,private:bool,
    (keep_rows,document_window):(bool,bool))->crate::history_input::Input {
    let svg = plan.nodes.iter().enumerate().any(|(site,node)| {
        crate::routes::split::pane(plan,site) && exact_kernel_style::NodeType::from_wire(node.node_type)
            .is_some_and(|kind|matches!(crate::projection::nodes::disposition(kind),
                crate::projection::nodes::Disposition::Element(_,crate::projection::nodes::SVG)))
    });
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

