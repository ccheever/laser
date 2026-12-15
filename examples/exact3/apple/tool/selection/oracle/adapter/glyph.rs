fn style_scope(plan:&exact_plan::Plan,tier:bool)->Vec<u8>{
    let v=at_views::project(plan);
    let sites=at_views::sites(plan);
    let (parents,boundaries)=at_views::vector_edges(plan);
    let (mut rows,pool)=at_views::display(plan);
    let mut flags=vec![0;plan.nodes.len()];
    let mut marked=vec![0;flags.len()];
    let mut ids=vec![0;flags.len()];
    let mut stack=vec![0;sites.len()*2];
    let mut promotions=vec![0;rows.len()];
    loop {
        let status=crate::at_bridge::at_selection_style_scope(&sites,&parents,&boundaries,&pool,&v.bindings,
            tier,&mut rows,&mut ids,&mut stack,&mut promotions,&mut marked,&mut flags).unwrap();
        match status {
            0=>return flags,
            2=>stack.resize(stack.len().checked_mul(2).unwrap(),0),
            _=>panic!("inconsistent glyph projection"),
        }
    }
}
