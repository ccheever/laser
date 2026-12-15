    let mut surface_store=vec![];
    let mut surface_rows=vec![];
    let mut span=|s:&str| {
        surface_rows.extend([u32::try_from(surface_store.len()).unwrap(),u32::try_from(s.len()).unwrap()]);
        surface_store.extend_from_slice(s.as_bytes());
    };
    let mut header_count=0;
    for fetch in plan.fetches.iter() {
        for (key,value) in plan.fetch_parts(fetch.headers) {
            span(key);
            span(value);
            header_count+=1;
        }
    }
    for site in 0..plan.nodes.len() {
        let tag=crate::projection::props::literal(plan,site,exact_kernel_style::PropId::SemanticTag);
        span(tag.as_deref().unwrap_or_default());
    }
