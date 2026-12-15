    let bits=|values:&[bool]| values.iter().rev().fold(0u32,|n,b| n*2+*b as u32);
    let viewport = crate::resource::sources::platforms(plan);
    let guards=!plan.route_guards.is_empty();
    let split=split::selected(plan);
    let expanded=expanded(plan);
    let dev=plan.facts.development;
    let embed=plan.facts.embed_non_doc.get();
    let flags=bits(&[
        embed, crate::regions::eligible(plan),has_continuation,startup,
        repeat_page_gates(plan),viewport,!plan.resource_pages.is_empty(),plan.facts.worlds.enabled(),
        viewport || !plan.resources.is_empty(),!deferred_local,table&4!=0,
        parameterized,parameterized||has_continuation,table&16!=0,fallback,
        back||(!split && split::has_route_modal(plan)),
        plan.route_params.iter().any(|p|p.is_query && p.identity),guards,guards,
        table&8!=0,
        table&64!=0,
        replace,reset,select,expanded,table&32!=0,
        plan.nodes.iter().any(|node|entry_frame(plan,&node)),!frames.is_empty(),
        !dev && place_scroll_in_task && !kinds.is_empty()
    ]);
    let before=k::write("session",source.len()+512,|dst| k::web_routing_session(source.as_bytes(),flags,index,dst))
        .map_err(|_|"route session hooks".to_owned())?;
    let slots=crate::resource::slots(plan);
    let kept=kept::session(plan,&before,dev)?;
    let after=bits(&[!plan.route_splits.is_empty(),redo,saved_router,!slots.is_empty(),authored_shorten,
        dev,expanded,split,overlay,embed]);
    k::write("routes",kept.len()+1024,|dst| k::web_routes_emit(kept.as_bytes(),after,root as u32,&frames,blur.as_bytes(),dst))
        .map_err(|_|"route arrival hooks".to_owned())
}
