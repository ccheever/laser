fn route_top(router: &exact_route::Router) -> Option<&exact_route::Entry> {
    let mut pool = Names::default();
    let active = pool.name(&router.tab);
    let (names, counts): (Vec<_>, Vec<_>) = router
        .tabs
        .iter()
        .map(|t| (pool.name(&t.name), t.stack.len() as u32))
        .unzip();
    let pair = k::ce_routes_selected_stack(active, &names, &counts).unwrap();
    if pair == 0 {
        return None;
    }
    Some(&router.tabs[(pair >> 32) as usize - 1].stack[pair as u32 as usize - 1])
}
