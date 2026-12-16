    let mut route_names=vec![];
    let mut route_offsets=vec![0u32];
    for route in plan.routes.iter() {
        route_names.extend_from_slice(plan.str(route.name).as_bytes());
        route_offsets.push(route_names.len().try_into().unwrap());
    }
    let mut route_table=vec![0u32;2*route_offsets.len()];
    let written=regions_k::web_regions_route_table(&route_names,&route_offsets,&mut route_table).unwrap();
    assert_eq!(written,route_table.len() as i64);

    let mut href_bytes=vec![];
    let mut href_offsets=vec![0u32];
    let hrefs=links.values().flatten().collect::<Vec<_>>();
    for url in &hrefs {
        href_bytes.extend_from_slice(url.as_bytes());
        href_offsets.push(href_bytes.len().try_into().unwrap());
    }
    let mut href_table=vec![0u32;2*href_offsets.len()];
    let n=regions_k::web_regions_route_table(&href_bytes,&href_offsets,&mut href_table).unwrap();
    assert_eq!(n,href_table.len() as i64);
    let mut targets=vec![u32::MAX;hrefs.len()+1];
    for &id in &href_table {
        if id!=0 {
            targets[id as usize]=patterns.lookup(plan,hrefs[id as usize-1]).unwrap_or(u32::MAX);
        }
    }
