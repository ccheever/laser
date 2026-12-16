pub fn delivered_regions(p: &Plan) -> Vec<(u32,u32)> {
    let panels = if crate::needs_columns(p) { crate::tabs::panel_sites(p) } else { Vec::new() };
    let window = crate::lists::uses_window(p);
    let mut rows = Vec::new();
    for (i,r) in p.regions.iter().enumerate() {
        rows.extend([
            r.arm.map_or(u32::MAX, |a| p.arm(a).region.0),
            r.parent.map_or(u32::MAX, |p| p.0),
            u32::from(r.kind==RegionKind::Each),
            u32::from(p.is_component_region(exact_plan::RegionsId(i as u32))),
            u32::from(r.parent.is_some_and(|at|panels.contains(&at.0))),
            u32::from(window && r.parent.is_some_and(|at|crate::lists::enabled(p,at))),
            delivered::resource(p.code(r.subject)).unwrap_or(u32::MAX),
            u32::from(delivered::own(p.code(r.key))),
        ]);
    }
    let mut resources = Vec::new();
    for (i,r) in p.resources.iter().enumerate() {
        resources.extend([u32::from(r.each.len!=0),
            u32::from(p.pagination(exact_plan::ResourcesId(i as u32)).is_some()),
            u32::from(p.type_(r.ty).kind==TypeKind::List),
            u32::from(p.fetch_named(p.str(r.source)).is_some())]);
    }
    let parents:Vec<_> = p.nodes.iter().map(|r| r.parent.map_or(u32::MAX, |p| p.0)).collect();
    let mut pairs=vec![0;p.regions.len()*2];
    let count=ffi::cp_data_delivered_regions(&rows,&parents,&resources,
        p.component_uses.iter().any(|u|u.arm.is_none()),window,&mut pairs).unwrap();
    assert_ne!(count,u32::MAX);
    pairs[..2*count as usize].chunks_exact(2).map(|r|(r[0],r[1])).collect()
}

pub fn delivers(p:&Plan) -> bool {
    ffi::cp_data_delivers(delivered_regions(p).len() as u32).unwrap()
}
