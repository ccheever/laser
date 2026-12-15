fn invalid_handles(p:&exact_plan::Plan)->Vec<(u32,&'static str)> {
    let v=at_views::project(p);
    let n=p.nodes.len();
    let mut rows=vec![0;n*7];
    let mut grouped=vec![0;p.nodes.iter().map(|r|r.handlers.len as usize).sum()];
    let mut pairs=vec![0;2*n];
    let count=crate::at_bridge::at_selection_invalid_handles(&at_views::sites(p),&v.nodes,&v.bindings,
        &p.code,&v.events,&mut rows,&mut grouped,&mut pairs).unwrap();
    pairs[..count as usize].chunks_exact(2).map(|r|(r[0],match r[1] {
        75=>"heightDragFor",76=>"transformDragFor",_=>unreachable!()
    })).collect()
}
