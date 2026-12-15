    use crate::route_scroll::{private_paths,private_pattern,scroll_kinds,scroll_selector};
    use crate::routes::{expanded,scope_key};
    let (key,_)=scope_key(plan)?;
    let tabs=expanded(plan);
    let mut roots=String::new();
    if tabs {
        let rows=plan.routes.iter().filter(|r|!r.notfound && r.parent.is_none())
            .map(|r|(plan.str(r.name),exact_location::url::canonical(plan.str(r.pattern)))).collect::<Vec<_>>();
        let (store,rows)=super::string_pairs(rows);
        roots=super::write_k(|dst|regions_k::web_regions_pairs(&store,&rows,true,dst))?;
    }
    let kinds=scroll_kinds(plan);
    let selector=if kinds.is_empty(){String::new()}else{scroll_selector(plan,&kinds,true)};
    let private=private_paths(plan).then(||private_pattern(plan)).flatten();
    super::write_k(|dst|regions_k::web_regions_capture(key.as_bytes(),roots.as_bytes(),selector.as_bytes(),
        private.as_deref().unwrap_or_default().as_bytes(),tabs,!kinds.is_empty(),private.is_some(),dst))
