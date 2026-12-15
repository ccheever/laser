    let blocked=[
        census.development,census.edit_only,census.paint.is_some(),!census.pointer.css.is_empty(),
        !plan.facts.viewport_bake.is_empty(),census.scheme_cookie.is_some(),tabs.enabled,!tabs.authored.is_empty(),
        !plan.query_params.is_empty(),!crate::route_scroll::scroll_kinds(plan).is_empty(),
        !plan.resources.is_empty(),!plan.mutations.is_empty(),!plan.fetches.is_empty(),!plan.module_events.is_empty(),
        !plan.timers.is_empty(),!plan.sequences.is_empty(),!plan.surface_args.is_empty(),!plan.activity_slots.is_empty(),
        !plan.axes.is_empty(),!plan.list_maxima.is_empty(),!plan.locales.is_empty(),plan.format.is_some(),
        crate::grouped::selected(plan),crate::window_mode::enabled(plan),!super::stack_views(plan).is_empty()
    ].map(u8::from);
    let routes=plan.routes.iter().map(|r|r.notfound as u8).collect::<Vec<_>>();
    let slots=plan.slots.iter().map(|s|s.owner.is_some() as u8 | (s.persist as u8)<<1 |
        (s.late as u8)<<2 | (literal(s.init) as u8)<<3 | (plan.type_(s.ty).kind as u8)<<4).collect::<Vec<_>>();
    let rows = [
        ("publication",regions_k::web_regions_literal_plan(router.0,documents.len().try_into().unwrap(),&routes,&slots,&blocked).unwrap()),
        ("routes",plan.routes.iter().all(route)),
