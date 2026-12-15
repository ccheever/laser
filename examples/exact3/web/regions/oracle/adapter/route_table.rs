    let mut route_names=vec![];
    let mut route_offsets=vec![0u32];
    for route in plan.routes.iter() {
        route_names.extend_from_slice(plan.str(route.name).as_bytes());
        route_offsets.push(route_names.len().try_into().unwrap());
    }
    let mut route_table=vec![0u32;2*route_offsets.len()];
    let written=regions_k::web_regions_route_table(&route_names,&route_offsets,&mut route_table).unwrap();
    assert_eq!(written,route_table.len() as i64);
