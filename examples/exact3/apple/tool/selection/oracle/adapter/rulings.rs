fn style_jobs(plan:&exact_plan::Plan,v:&at_views::Views,scope:&[u8],pan:&[u8])->Vec<u32> {
    let mut jobs=vec![0;plan.nodes.iter().map(|n|n.bindings.len as usize*3).sum()];
    let used=crate::at_bridge::at_selection_style_requests(&v.nodes,&v.bindings,scope,pan,&mut jobs).unwrap();
    jobs.truncate(used as usize);
    assert_eq!(jobs.len(),used as usize);
    jobs
}

pub(crate) fn style_refusals_for_product(plan:&exact_plan::Plan,tier:bool,canvas:bool)->Vec<(u32,&'static str)> {
    let v=at_views::project(plan);
    let scope=style_scope(plan,tier);
    let fields:Vec<_>=plan.types.iter().map(|t|t.fields.len).collect();
    let mut wire=vec![0;plan.code.len()*4];
    let mut stack=vec![0;plan.code.len()];
    let pan:Vec<_>=(0..plan.nodes.len()).map(|i|
        pan_conflict(plan,&v,&fields,i,canvas,&mut wire,&mut stack) as u8).collect();
    let jobs=style_jobs(plan,&v,&scope,&pan);
    let answers:Vec<_>=jobs.chunks_exact(3).map(|j|{
        let b=plan.bindings.get(j[1] as usize).unwrap();
        u8::from(exact_apple_stamp::classify::uikit_node_style(plan,exact_plan::NodesId(j[0]),
            &b,j[2]&1!=0,j[2]&2!=0).1)
    }).collect();
    let handles=invalid_handle_codes(plan);
    let mut out=vec![0;(answers.len()+plan.nodes.len())*2+handles.len()];
    let used=crate::at_bridge::at_selection_style_rows(&v.nodes,&v.bindings,&plan.code,&v.spans,&v.text,
        &scope,&pan,&answers,&jobs,&handles,tier,canvas,&mut out).unwrap();
    out[..used as usize].chunks_exact(2).map(|q|(q[0],match q[1] {
        65536=>"pan",65611=>"heightDragFor",65612=>"transformDragFor",
        id=>exact_scene_images::uikit_style(id).unwrap().0
    })).collect()
}
