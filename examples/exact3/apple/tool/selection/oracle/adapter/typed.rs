pub(crate) fn classify_account(plan:&exact_plan::Plan)->bool{
    let t=at_views::bytecode::Tables::new(plan);
    let headers:Vec<_>=plan.fetches.iter().flat_map(|r|[r.headers.start,r.headers.len]).collect();
    let parts:Vec<_>=plan.fetch_parts.iter().flat_map(|r|[r.name.0,r.value.0]).collect();
    crate::at_bridge::at_selection_classify_account(&t.p,&t.text,&plan.code,&headers,&parts).unwrap()
}

pub(crate) fn clock_entries(opened:&exact_plan::collection::CollectionPlan)->u32{
    let plan=opened.plan();
    let t=at_views::bytecode::Tables::new(plan);
    let sites:Vec<_>=opened.declaration().sites.iter().flat_map(|s|[s.argument.offset,s.argument.len]).collect();
    crate::at_bridge::at_selection_clock_entries(&t.p,&t.text,&plan.code,&sites).unwrap()
}

pub(crate) fn typed_links(plan:&exact_plan::Plan,opened:Option<&exact_plan::collection::CollectionPlan>)->RequiredLinks{
    let v=at_views::project(plan);
    let l=at_views::links(plan,|_|{});
    let t=at_views::bytecode::Tables::new(plan);
    let headers:Vec<_>=plan.fetches.iter().flat_map(|r|[r.headers.start,r.headers.len]).collect();
    let parts:Vec<_>=plan.fetch_parts.iter().flat_map(|r|[r.name.0,r.value.0]).collect();
    let sites:Vec<_>=opened.into_iter().flat_map(|o|o.declaration().sites.iter())
        .flat_map(|s|[s.argument.offset,s.argument.len]).collect();
    let mut answer=[0;11];
    let status=crate::at_bridge::at_selection_typed_links(&v.nodes,&v.bindings,&l.meta,&l.sources,
        &l.resources,&l.slots,&v.derives,&plan.code,&v.spans,&v.text,&t.p,&t.text,&headers,&parts,
        &sites,opened.is_some(),&mut answer).expect("K admitted links");
    assert_eq!(status,0);
    RequiredLinks::from(answer)
}
