fn pitch_column(plan:&Plan)->Vec<u8>{
    (0..plan.nodes.len()).map(|i|crate::list_window::pitch(plan,exact_plan::NodesId(i as u32)).is_some() as u8).collect()
}

fn list_selection(plan:&Plan,mode:u32)->bool{
    use exact_kernel_style::{NodeType,PropId};
    let tags=[NodeType::List as u32,NodeType::ScrollView as u32,PropId::Virtualized as u32,RegionKind::Each as u32];
    let v=crate::vp::plan_view::view(plan);
    let mut rows=vec![0;plan.regions.len()];
    let rc=k::web_viewport_lists(&v.nodes,&v.regions,&v.arms,&tags,&pitch_column(plan),
        crate::resource::sources::platforms(plan),mode,&mut vec![0;plan.nodes.len()],&mut rows).unwrap();
    assert!(rc>=0);
    // CHECK_REGION
    rc!=0
}

fn containment(plan:&Plan)->bool {
    let v=crate::vp::plan_view::view(plan);
    let rc=k::web_viewport_containment(&v.nodes,&v.bindings,exact_kernel_style::PropId::Virtualized as u32,
        &pitch_column(plan),&mut vec![0;plan.nodes.len()]).unwrap();
    assert!(rc>=0);
    let answer=rc!=0;
    // CHECK_CONTAINMENT
    answer
}
