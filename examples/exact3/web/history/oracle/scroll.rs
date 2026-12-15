#[cfg(test)]
pub(crate) fn history_scroll_probes(plan:&Plan) {
    let flags=[back_or_select(plan) as u8,client(plan) as u8,scalar_session(plan) as u8];
    history_client_input(plan,true).record("scroll_client",&flags);
    let mut a=history_frame_input(plan,0);
    let mut tags=vec![];
    for i in 0..plan.regions.len() {
        let id=RegionsId(i as u32);
        tags.push(match entry_frame(plan,id) {
            Some(None)=>1, Some(Some(_))=>2, None if router_tabs(plan,id)=>3, None=>0,
        });
    }
    a.record("scroll_frames",&tags);
    history_svg_input(plan).record("scroll_scope",&[0,0,history_svg(plan) as u8]);
    for (i,&tag) in tags.iter().enumerate() {
        let id=RegionsId(i as u32);
        let mut bytes=vec![entries(plan,id,false).is_some() as u8,entries(plan,id,true).is_some() as u8,0];
        if bytes[1]!=0{bytes.extend(0u64.to_le_bytes());}
        crate::history_input::Input::new(&[tag as u32,0,0,0]).record("scroll_scope",&bytes);
    }
    let kinds=scroll_kinds(plan);
    let mask:Vec<_>=(0..plan.nodes.len()).map(|i|kinds.contains(&i) as u8).collect();
    history_kinds(plan).record("scroll_kinds",&mask);
    history_shared(plan,&kinds,&a.m,&tags).record("scroll_tree",&[shared_paths(plan,&kinds) as u8]);
    history_enabled(plan,tags.contains(&2),kinds.len()).record("scroll_enabled",&[enabled(plan) as u8]);
    for node in plan.nodes.iter().take(4) {
        let mut parent=history_tree(plan);
        parent.m.extend([u32::MAX,history_parent(plan,node.parent,node.arm)]);
        parent.record("scroll_tree",&dom_parent(plan,node.parent,node.arm).map_or(0,|n|n.0+1).to_le_bytes());
    }
    let mut hooks=crate::control_emission::RowHooks::default();
    wire_mount(&mut hooks);
    crate::history_input::Input::new(&[0]).record("scroll_mount",format!("{}\0{}",hooks.mount,hooks.record).as_bytes());
    for row in plan.bindings.iter(){
        let depth=entry_depth(plan,row.expr);
        if depth.is_some() || row.expr.len<=4 {
            let mut bytes=vec![depth.is_some() as u8];
            if let Some(x)=depth {bytes.extend(x.to_le_bytes());}
            history_depth(plan,row.expr).record("scroll_mount",&bytes);
        }
    }
    for (mode,s) in [(1,path_rules(plan)),(2,private_pattern(plan))] {
        a.m[0]=mode;
        a.m[2]=crate::list_window::enabled(plan) as u32;
        let mut bytes=vec![s.is_some() as u8];
        bytes.extend(s.unwrap_or_default().bytes());
        a.record("scroll_frames",&bytes);
    }
}
fn history_svg(plan:&Plan)->bool{
    // SVG
    svg
}
