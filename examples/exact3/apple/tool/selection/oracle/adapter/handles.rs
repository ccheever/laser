fn invalid_handle_codes(p:&exact_plan::Plan)->Vec<u32> {
    let v=at_views::project(p);
    let n=p.nodes.len();
    let mut rows=vec![0;n*7];
    let mut grouped=vec![0;p.nodes.iter().map(|r|r.handlers.len as usize).sum()];
    let mut pairs=vec![0;2*n];
    let count=crate::at_bridge::at_selection_invalid_handles(&at_views::sites(p),&v.nodes,&v.bindings,
        &p.code,&v.events,&mut rows,&mut grouped,&mut pairs).unwrap();
    pairs.truncate(count as usize);
    assert_eq!(pairs.len(),count as usize);
    pairs
}
